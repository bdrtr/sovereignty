//! The map generator's rules (`data/maps.ron`, design document section 9): the match sizes, the
//! templates a map is made from, and what is laid on its neutral ground. `sim::mapgen` reads them.

use std::collections::BTreeMap;

use serde::Deserialize;

/// Every map size and template (`data/maps.ron`).
///
/// Not every template has a map at every size ([`makes`](MapRules::makes)).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapRules {
    /// By name (`1v1`, `2v2`, `4`).
    pub sizes: BTreeMap<String, MapSize>,
    /// Where things may go, on every map.
    pub layout: MapLayout,
    /// What the neutral ground holds, on every map.
    pub neutral: NeutralNodes,
    /// By name (`plateau`, `steppe`, `coast`, `river`, `archipelago`).
    pub templates: BTreeMap<String, MapTemplate>,
}

impl MapRules {
    /// Whether `template` has a map at `size`: a mirrored one where the size has mirrored bases,
    /// a river where its turned bases are turned once (two sides for the river to part).
    pub fn makes(&self, template: &str, size: &str) -> bool {
        let (Some(t), Some(s)) = (self.templates.get(template), self.sizes.get(size)) else {
            return false;
        };
        let bases = if t.mirrored { &s.mirrored } else { &s.turned };
        !bases.is_empty() && (t.river.is_none() || s.players == 2 * bases.len() as u32)
    }
}

/// A match size (section 9's table).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapSize {
    /// Edge length, metres; a multiple of the 2 m cell.
    pub size: f32,
    pub players: u32,
    /// Neutral land regions; a map's sea regions come on top.
    pub neutral: u32,
    /// The bases a map turned about its centre is made from, as shares of its half extent `(x, z)`:
    /// one turned `players` times (everyone for themselves) or several turned twice (teams, each
    /// listed base's turn its opponent).
    pub turned: Vec<(f32, f32)>,
    /// The bases a map mirrored north to south is made from (a coast's), the same way: one base
    /// mirrored twice for two, or once mirrored four times (east to west too, a sea on both sides)
    /// for four; a size without them has no mirrored maps.
    #[serde(default)]
    pub mirrored: Vec<(f32, f32)>,
}

/// Where things may go on every map, metres.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapLayout {
    /// Nothing the generator lays comes nearer a base's centre than this: its own nodes are there.
    pub base_clear: f32,
    /// Flag points stand at least this far from one another and from a base.
    pub region_gap: f32,
    /// And at least this far in from the map's edge.
    pub edge: f32,
    /// Hills and forests keep this far from a flag point's centre.
    pub point_clear: f32,
}

/// What the neutral ground holds (section 9's table, "Tarafsız bölge").
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeutralNodes {
    /// The kind of game animal about a neutral flag point (id in `data/resources.ron`).
    pub game: String,
    /// How far from its flag point it grazes, metres `(nearest, farthest)`.
    pub game_distance: (f32, f32),
    /// The kind of tree a forest is made of.
    pub tree: String,
    /// A rich region's gold mine: its kind, what it holds, and how far from the flag point.
    pub rich_mine: RichMine,
}

/// A rich region's gold mine.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RichMine {
    pub kind: String,
    pub amount: u32,
    pub distance: (f32, f32),
}

/// How a template's map is made.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapTemplate {
    /// What the player reads.
    pub name: String,
    /// Mirrored north to south (a map with a sea along one side) rather than turned about its
    /// centre.
    #[serde(default)]
    pub mirrored: bool,
    /// Hills over the whole map.
    pub hills: Hills,
    /// Forests over the whole map.
    pub forests: Forests,
    /// Game animals about each neutral flag point.
    pub game: u32,
    /// A sea along the east edge, if it has one.
    #[serde(default)]
    pub sea: Option<SeaRules>,
    /// A river parting the map in two, if it has one: only on a map turned once, two sides.
    #[serde(default)]
    pub river: Option<RiverRules>,
    /// Islands in a sea over the whole map, if it is an archipelago.
    #[serde(default)]
    pub islands: Option<IslandRules>,
    /// What decorates its open ground, if anything: only looked at, the simulation never knows.
    #[serde(default)]
    pub decor: Option<Decor>,
    /// What lies past its edge, only looked at (`src/view/beyond.rs`). None: the grass goes on,
    /// flat.
    #[serde(default)]
    pub beyond: Option<Beyond>,
}

/// The land past a map's edge: it rises into hills of these heights a little way out, and what
/// grows on them stands thicker the farther out (owner, 2026-12-13: the world ending at the map's
/// edge did not feel natural). The sea and a river run on past the edge as they ran up to it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beyond {
    /// The hills' height, least and most, metres.
    pub hills: (f32, f32),
    /// What grows on them, each as likely as the next: models from `assets/models/blockout/`.
    pub models: Vec<String>,
    /// The spacing of the places tried, metres.
    pub every: f32,
    /// The share of the places that get one, where it is thickest.
    pub share: f32,
}

/// A template's decoration (`src/view/decor.rs`): models from `assets/models/blockout/` scattered
/// over the open ground, one tried every so many metres.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decor {
    /// The models, each as likely as the next.
    pub models: Vec<String>,
    /// The spacing of the places tried, metres.
    pub every: f32,
    /// The share of the places that pass that get one.
    pub share: f32,
    /// What stands at the water's edge, where the rest keeps off: on land within a few metres of
    /// a sea or a river, tried and shared the same way with numbers of its own. None without.
    #[serde(default)]
    pub shore: Option<Shore>,
}

/// A template's decoration of the water's edge (reeds on a river's bank, a wreck on a beach).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shore {
    pub models: Vec<String>,
    /// The spacing of the places tried, metres.
    pub every: f32,
    /// The share of the places on the water's edge that get one.
    pub share: f32,
}

/// A template's hills: how many over the map, and each one's radius and height, metres, ranges.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hills {
    pub count: u32,
    pub radius: (f32, f32),
    pub height: (f32, f32),
}

/// A template's forests: how many clumps over the map, the trees in each, and how far they spread,
/// metres.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Forests {
    pub count: u32,
    pub trees: (u32, u32),
    pub radius: (f32, f32),
}

/// A template's river (section 9, "Nehir Boyu"): from the north edge to the south through the
/// centre, between the two sides' bases; waded at its fords, bridged at its narrows. A place along
/// it is a share of the half extent from the centre, north (+) or south; each is laid with its half
/// turn, 0 once.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiverRules {
    /// How wide it is, metres: more than a bridge spans.
    pub width: f32,
    /// How wide it is at its narrows, metres, and how far each widens back, metres.
    pub narrow: f32,
    pub taper: f32,
    /// How far it wanders either side of the centre, and over how much river it wanders out and
    /// back, metres: ranges, the seed choosing.
    pub wander: (f32, f32),
    pub bend: (f32, f32),
    /// Where its fords are, and how long each is, metres. Each is a rich neutral region (section 9:
    /// "geçit bölgeleri zengin bölge sayılır"), its flag point on the ford.
    pub fords: Vec<f32>,
    pub ford: f32,
    /// Where its narrows are, and how long each is, metres.
    pub narrows: Vec<f32>,
    pub narrow_length: f32,
}

impl RiverRules {
    /// The places `shares` name, metres along a river on a map of half extent `half`: each with its
    /// half turn, 0 once, south to north.
    pub fn places(shares: &[f32], half: f32) -> Vec<f32> {
        let mut out: Vec<f32> = shares
            .iter()
            .flat_map(|s| {
                if *s == 0.0 {
                    vec![0.0]
                } else {
                    vec![s.abs() * half, -s.abs() * half]
                }
            })
            .collect();
        out.sort_by(f32::total_cmp);
        out
    }
}

/// A template's islands (section 9, "Takımada: her oyuncu kendi adasında başlar; Nakliye ve donanma
/// olmadan kazanılamaz"): the sea over the whole map, an island about each base and an islet
/// about each neutral flag point, so every one of them is reached by sea.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IslandRules {
    /// A base's island's radius, metres.
    pub home: f32,
    /// A neutral flag point's islet's radius, metres.
    pub islet: f32,
    /// The least water between an islet and a base's island, metres.
    pub strait: f32,
    /// Shallows round every shore, metres wide; how far a shore wanders in and out, and over how
    /// far, metres.
    pub shallows: f32,
    pub wander: f32,
    pub bay: f32,
    /// Sea regions on its deep water, rounded up to one in each part the map is copied into.
    pub regions: u32,
}

/// A template's sea along the east edge.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeaRules {
    /// Where its shore runs, as a share of the half extent east of the centre.
    pub shore: f32,
    /// Where each shore runs on a map for four, the sea along both edges (east, and west mirrored),
    /// the same way; a template without it has no coast for four.
    #[serde(default)]
    pub shore_with_two: Option<f32>,
    /// Shallows, metres wide; how far the shore wanders, and over how much coast, metres.
    pub shallows: f32,
    pub wander: f32,
    pub bay: f32,
    /// Sea regions on its deep water, rounded up to one in each part the map is copied into.
    pub regions: u32,
}
