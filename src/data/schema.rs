//! The shapes of the RON files under `data/`.
//!
//! Field names are what a designer types, so they are short and plain. Identifiers (`id`) are
//! lowercase ASCII (`light_cavalry`); `name` is the English display name until localisation lands.

use std::collections::BTreeMap;

use serde::Deserialize;

/// The five ages, in order: `Age::Kingdom > Age::Tribal`.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, serde::Serialize,
)]
pub enum Age {
    Tribal,
    Kingdom,
    Empire,
    Sovereignty,
    Industrial,
}

/// The three resources.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, serde::Serialize,
)]
pub enum Resource {
    Food,
    Wood,
    Gold,
}

/// A price in the three resources. A resource left out is zero: `(wood: 30)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Cost {
    pub food: u32,
    pub wood: u32,
    pub gold: u32,
}

/// Armour against the two kinds of attack. Left out, both are zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Armor {
    pub melee: f32,
    pub pierce: f32,
}

/// Which armour an attack is checked against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum AttackKind {
    /// Swords and spears: the target's melee armour.
    Melee,
    /// Arrows and shot: the target's pierce armour; fires a projectile.
    Pierce,
}

/// Extra damage against targets carrying a tag ("militia: +12 against cavalry").
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bonus {
    pub against: String,
    pub amount: f32,
}

/// A unit's share of the bonus damage it takes from attackers carrying a tag ("the cataphract
/// takes half the spearmen's bonus").
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BonusTaken {
    pub from: String,
    /// 0 to 1: what is left of the bonus.
    pub share: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attack {
    pub damage: f32,
    pub kind: AttackKind,
    /// Metres; zero for melee.
    #[serde(default)]
    pub range: f32,
    #[serde(default)]
    pub bonuses: Vec<Bonus>,
    /// Seconds between two blows or shots.
    pub interval: f32,
    /// Metres per second of what a pierce attack fires; needed for pierce, unused for melee.
    #[serde(default)]
    pub projectile_speed: Option<f32>,
    /// Arrows loosed together at each shot, all at the one target: a building's volley (the
    /// castle's four). One when left out.
    #[serde(default = "one")]
    pub shots: u32,
    /// What it does to a building instead of `damage` (the ram's 40, the cannon's double).
    #[serde(default)]
    pub building_damage: Option<f32>,
    /// Metres round where its shot lands within which every enemy unit is hurt as well (the
    /// mangonel's stone, the cannon's shot).
    #[serde(default)]
    pub area: Option<f32>,
    /// It cannot shoot at what is nearer than this, metres (the mangonel's 4).
    #[serde(default)]
    pub min_range: Option<f32>,
    /// Seconds to set up before it shoots, and to pack up again before it moves (the mangonel).
    #[serde(default)]
    pub setup: Option<f32>,
    /// The share of the target's armour it goes through, 0 to 1 (the janissary's half).
    #[serde(default)]
    pub armour_ignored: Option<f32>,
    /// It shoots on the move (the mangudai): sent somewhere, it looses at whatever enemy comes in
    /// range without stopping or turning aside.
    #[serde(default)]
    pub on_the_move: bool,
    /// Degrees across a cone toward its target, out to its range, in which every enemy unit takes
    /// the blow too (the Greek fire siphon's flame). Melee only.
    #[serde(default)]
    pub cone: Option<f32>,
}

/// How many of its owner's units a building takes in, and which.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shelter {
    pub capacity: u32,
    /// Unit tags it takes: a unit with any of them may enter.
    pub takes: Vec<String>,
}

/// The farthest an aura may reach, metres (what the simulation searches around a unit for one).
pub const MAX_AURA_RADIUS: f32 = 12.0;

/// What a unit does for its own side around it (the standard bearer's).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aura {
    /// Metres.
    pub radius: f32,
    /// Added to the melee and pierce armour of friendly units within it (not added up: several
    /// bearers give what one gives).
    #[serde(default)]
    pub armor: f32,
    /// The share added to the attack of friendly units within it (the royal knight's 0.1), not
    /// added up either.
    #[serde(default)]
    pub attack: f32,
}

/// A unit type.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitDef {
    pub id: String,
    pub name: String,
    /// One line for the player: what it is for (the command grid's tooltip).
    #[serde(default)]
    pub description: Option<String>,
    pub age: Age,
    pub cost: Cost,
    pub hp: f32,
    /// Left out for units that do not fight (caravans, standard bearers).
    #[serde(default)]
    pub attack: Option<Attack>,
    /// Metres per second.
    pub speed: f32,
    /// Body radius, metres: how much of it there is to reach — a melee blow lands from the two
    /// bodies' radii and an arm's reach, so a rider strikes from beside its target, not inside it.
    pub radius: f32,
    #[serde(default)]
    pub armor: Armor,
    /// Sight radius, metres.
    pub sight: f32,
    /// What bonuses look for: `infantry`, `cavalry`, `archer`, `villager`, `siege`…
    #[serde(default)]
    pub tags: Vec<String>,
    /// Population taken.
    #[serde(default = "one")]
    pub pop: u32,
    /// What a gatherer carries at most, of one resource; left out for units that do not gather.
    #[serde(default)]
    pub carry: Option<u32>,
    /// What a carrier hauls between depots at most, whole units (the ox cart's 60).
    #[serde(default)]
    pub haul: Option<u32>,
    /// How long a carrier stands loading at its source, seconds (section 2's table: 3 s).
    #[serde(default)]
    pub load_time: Option<f32>,
    /// How long it stands unloading at its end, seconds (not in the document: the owner's 3 s,
    /// 2026-12-01).
    #[serde(default)]
    pub unload_time: Option<f32>,
    /// How much more it gains from a road than a walker: on a road of speed `s` it moves
    /// `1 + (s − 1) × road_affinity` times as fast (section 2: a stone road's +50% is +75% to an
    /// ox cart or a caravan: 1.5). Left out: 1.
    #[serde(default)]
    pub road_affinity: Option<f32>,
    /// Seconds to train one; left out where the design document gives none yet (such a unit cannot
    /// be trained).
    #[serde(default)]
    pub train_time: Option<f32>,
    /// What it does for its own side around it.
    #[serde(default)]
    pub aura: Option<Aura>,
    /// It heals its own side's units (the priest).
    #[serde(default)]
    pub heal: Option<Heal>,
    /// Bonus damage it takes only in part, by the attacker's tags.
    #[serde(default)]
    pub bonus_taken: Vec<BonusTaken>,
    /// At most this many for each player, standing, sheltering or in training (a super unit).
    #[serde(default)]
    pub limit: Option<u32>,
    /// Hit points it gains for each unit it kills (the keshik's 10), up to its full health.
    #[serde(default)]
    pub heal_on_kill: Option<f32>,
    /// A ship, and the water it needs (section 7: shallows and rivers for some, deep water for
    /// others); left out for what goes on land.
    #[serde(default)]
    pub water: Option<Draught>,
    /// It runs on its owner's rails and nowhere else (section 2: the horse wagon, "yalnız rayda").
    #[serde(default)]
    pub rails: bool,
    /// It trades between two of its owner's buildings of this id (a caravan between markets, a
    /// trade ship between harbours), bringing gold home for the distance.
    #[serde(default)]
    pub trades_at: Option<String>,
    /// What it brings home from a run, times a caravan's (the trade ship's 1.3: section 7's "30%
    /// more gold than a caravan"). Left out: 1.
    #[serde(default)]
    pub trade_gold: Option<f32>,
    /// The units it carries over the water (the transport's ten); left out for what carries none.
    #[serde(default)]
    pub hold: Option<Hold>,
    /// What a carrier burns on each trip, paid from its owner's main stock as it loads; without it
    /// in the stock, it waits (the locomotive's 5 wood).
    #[serde(default)]
    pub fuel: Option<Cost>,
    /// A technology its owner must have researched before it is trained (the locomotive: Steam
    /// Engine).
    #[serde(default)]
    pub requires: Option<String>,
}

/// What a ship carries and how it puts them ashore (section 7: "10 units land in 5 seconds").
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    pub capacity: u32,
    /// Unit tags it takes: a unit with any of them may board.
    pub takes: Vec<String>,
    /// Seconds to put a full hold ashore, one unit after another.
    pub landing: f32,
}

impl UnitDef {
    /// What it can cross: land, or the water its draught allows.
    pub fn travel(&self) -> gizmo::ai::Travel {
        match self.water {
            None => gizmo::ai::Travel::Land,
            Some(Draught::Shallow) => gizmo::ai::Travel::ShallowDraught,
            Some(Draught::Deep) => gizmo::ai::Travel::DeepDraught,
        }
    }
}

/// The water a ship sails.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Draught {
    /// The shallows along a shore and rivers as well as the open sea.
    Shallow,
    /// The open sea only.
    Deep,
}

/// How a healer heals: the nearest hurt unit of its own side within `range`, while it stands.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heal {
    /// Hit points a second.
    pub rate: f32,
    /// Metres, body to body as a blow's reach is measured: centre to centre less both radii.
    pub range: f32,
    /// Unit tags it does not heal (siege engines are repaired, not healed).
    #[serde(default)]
    pub not: Vec<String>,
    /// It heals only units carrying one of these tags (the harbour mends ships alone); left out:
    /// any unit.
    #[serde(default)]
    pub only: Vec<String>,
    /// It heals only units out of combat: with nothing to fight and unhurt for this many seconds
    /// (the külliye's).
    #[serde(default)]
    pub out_of_combat: Option<f32>,
}

fn one() -> u32 {
    1
}

/// A building type.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildingDef {
    pub id: String,
    pub name: String,
    /// One line for the player: what it is for (the command grid's tooltip).
    #[serde(default)]
    pub description: Option<String>,
    pub age: Age,
    pub cost: Cost,
    pub hp: f32,
    /// Seconds for one villager.
    pub build_time: f32,
    /// Size on the ground `(x, z)` in metres, a multiple of the 2 m grid. Left out where the
    /// design document does not give one yet.
    #[serde(default)]
    pub footprint: Option<(f32, f32)>,
    /// Population provided.
    #[serde(default)]
    pub pop: u32,
    /// Unit ids trained here.
    #[serde(default)]
    pub trains: Vec<String>,
    /// Resources dropped off here.
    #[serde(default)]
    pub accepts: Vec<Resource>,
    /// Sight radius, metres; left out where the design document's sight table has none.
    #[serde(default)]
    pub sight: Option<f32>,
    /// Where villagers find it in their build menus; left out for what they do not build.
    #[serde(default)]
    pub menu: Option<MenuPlace>,
    /// Units walk over it (a farm): it takes ground from building, not from walking.
    #[serde(default)]
    pub walkable: bool,
    /// The field it grows when finished (id in `data/resources.ron`, a `field` node): a farm.
    #[serde(default)]
    pub field: Option<String>,
    /// Farms are queued for reseeding here (the mill).
    #[serde(default)]
    pub reseeds: bool,
    /// Laid as a line by a drag, a piece on every cell (a fence, a wall): its footprint is one cell.
    #[serde(default)]
    pub line: bool,
    /// It shoots (a tower): at the nearest enemy unit within `range` of its footprint.
    #[serde(default)]
    pub attack: Option<Attack>,
    /// A gate: its owner's units walk through it, everyone else's are stopped.
    #[serde(default)]
    pub gate: bool,
    /// Room for its owner's units to shelter inside (the town center's villagers, the castle's
    /// soldiers).
    #[serde(default)]
    pub shelter: Option<Shelter>,
    /// A road: units on its cells move this many times as fast (section 2: a track 1.25, a stone
    /// road 1.5); laid as a line along the shortest way round what is in it.
    #[serde(default)]
    pub ground_speed: Option<f32>,
    /// Cannot be attacked (section 2: "tracks and stone roads cannot be destroyed").
    #[serde(default)]
    pub indestructible: bool,
    /// Rails for the horse wagon (section 2: "Vagon Rayı … Yalnız Atlı Vagon gider"): laid like a
    /// road along the shortest way round what is in it, each finished piece joining its owner's
    /// rail network, the only ground the wagon runs on. Walked over like open ground.
    #[serde(default)]
    pub rail: bool,
    /// A market: it barters, and its caravans trade between markets.
    #[serde(default)]
    pub trades: bool,
    /// Taken off every blow and shot that strikes it, by the attack's kind (stone: section 4's
    /// "hard to bring down without siege"). None when left out.
    #[serde(default)]
    pub armor: Armor,
    /// What bonuses look for besides its id: `wall`, `tower`… (a nation's walls and towers
    /// stronger).
    #[serde(default)]
    pub tags: Vec<String>,
    /// How much a local store here holds, whole units of all resources together; left out: as
    /// much as is brought (the document gives the granary's and the station's only).
    #[serde(default)]
    pub capacity: Option<u32>,
    /// What it can be upgraded into where it stands (id in `buildings.ron`, the same footprint),
    /// paying that building's cost over its building time; its hit points keep their share.
    #[serde(default)]
    pub upgrades_to: Option<String>,
    /// It heals its owner's units round it (the külliye): range from its footprint's edge.
    #[serde(default)]
    pub heal: Option<Heal>,
    /// It stands on the shore, half out over the water (section 7's sea buildings: "kıyıya kurulur;
    /// yarısı suda olmalı"); every other building stands on dry land.
    #[serde(default)]
    pub shore: bool,
    /// A bridge (section 2: "Nehri geçer"): laid by a drag from one bank of the water to the other,
    /// across at most this many metres of it, as one building as long as the crossing — its
    /// footprint, square, is how wide it is. Over the water, its cells are walked; boats still pass
    /// under.
    #[serde(default)]
    pub span: Option<f32>,
    /// The most of it a player may have, foundations counted (the factory's 3).
    #[serde(default)]
    pub limit: Option<u32>,
    /// It makes this many a second of a resource its owner picks, with no worker (the factory's
    /// 1), as if brought to it: its store takes every resource.
    #[serde(default)]
    pub produces: Option<f32>,
    /// The share of a siege engine's damage it takes, 0 to 1 (the star fort's earthworks: 0.6).
    #[serde(default)]
    pub siege_taken: Option<f32>,
    /// It wires the region it stands in to its owner's minimap (the telegraph tower:
    /// `sim::telegraph`).
    #[serde(default)]
    pub telegraph: bool,
}

impl BuildingDef {
    /// The ground it needs under its footprint: across the water for a bridge, the shore for a sea
    /// building, else dry land.
    pub fn footing(&self) -> gizmo::rts::Footing {
        if let Some(span) = self.span {
            gizmo::rts::Footing::Across {
                longest: (span / crate::grid::CELL_SIZE).floor() as u32,
            }
        } else if self.shore {
            gizmo::rts::Footing::Shore
        } else {
            gizmo::rts::Footing::Land
        }
    }
}

/// A villager build menu (the command grid's pages).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum BuildMenu {
    /// Houses, drop-off camps, farms, the town center.
    Economy,
    /// Barracks and the other training buildings, towers, walls.
    Military,
    /// The empire age's and later: the castle, the university, stone defences, the wonder.
    Imperial,
    /// What carries goods and armies: roads, the bridge, rails and the station.
    Logistics,
}

/// A building's place in a build menu: its page and its slot, 0 to [`MenuPlace::SLOTS`] − 1 in
/// reading order (R T Y U, F G H J, V B N).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MenuPlace {
    pub page: BuildMenu,
    pub slot: u8,
}

impl MenuPlace {
    /// Slots on a page: the grid's twelve less the last, which goes back.
    pub const SLOTS: u8 = 11;
}

/// A kind of resource node on the map: a tree, a berry bush, a deer, a gold mine.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceDef {
    pub id: String,
    pub name: String,
    pub resource: Resource,
    /// What one node holds when the match starts.
    pub amount: u32,
    /// What one gatherer takes from it per second.
    pub rate: f32,
    /// Radius a gatherer works from, metres; the node blocks paths when `blocks`.
    pub radius: f32,
    #[serde(default)]
    pub blocks: bool,
    /// An animal, hunted rather than picked (the interface says so).
    #[serde(default)]
    pub hunted: bool,
    /// Grows on a farm when it is finished, never on the map; worked only by the farm's owner.
    #[serde(default)]
    pub field: bool,
    /// It lies on the water — the shallows, or the open sea — and only ships work it (fish).
    #[serde(default)]
    pub water: Option<Draught>,
    /// It lives: grazes, wanders, runs when struck, and is gathered only once it is struck down
    /// (`sim::animal`). `None`: a node that stands where it was put.
    #[serde(default)]
    pub animal: Option<AnimalDef>,
}

/// How a hunted animal lives until it is struck down (`sim::animal`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimalDef {
    /// What the hunters' blows take before it falls.
    pub hp: f32,
    /// How fast it walks while it grazes, metres a second.
    pub walk: f32,
    /// How fast it runs from a blow, metres a second.
    pub run: f32,
    /// How far it runs from a blow, metres.
    pub flee: f32,
    /// How far from where it was put it wanders while it grazes, metres.
    pub wander: f32,
    /// How long it grazes in one place before it moves on, seconds: `(least, most)`.
    pub graze: (f32, f32),
}

/// Resource nodes laid on a map's sea (section 9: fish).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeaNodes {
    /// Id in `data/resources.ron`: one that lies on the water.
    pub kind: String,
    /// How many before each player's base, along its stretch of coast.
    #[serde(default)]
    pub per_player: u32,
    /// How many spread along the whole coast.
    #[serde(default)]
    pub across: u32,
}

/// How many of a resource node start around a base, and how far from its centre.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartNodes {
    /// Id in `data/resources.ron`.
    pub kind: String,
    pub count: u32,
    /// Distance from the base's centre, metres: `(nearest, farthest)`.
    pub distance: (f32, f32),
    /// Where around the base they lie: `(bearing, width)` in degrees, the bearing measured
    /// clockwise from the direction toward the map's centre, so every player's start mirrors the
    /// others'. A forest is a narrow patch; berries ring the base.
    pub bearing: (f32, f32),
}

/// The rules every match starts from (`data/match.ron`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatchRules {
    /// Each player's stock at the start, before their nation's bonus.
    pub starting_stock: Cost,
    /// The population no player may pass.
    pub pop_cap: u32,
    /// Buildings every player starts with, complete, around the base's centre (the first on it).
    pub start_buildings: Vec<String>,
    /// Units every player starts with.
    pub start_units: Vec<String>,
    /// The resource nodes laid around every base.
    pub start_nodes: Vec<StartNodes>,
    /// The resource nodes laid on the sea, on a map that has one.
    #[serde(default)]
    pub sea_nodes: Vec<SeaNodes>,
    /// Ships every player starts with, afloat before their base on the water each needs, on a map
    /// that has a sea (none on one without). The repository's matches start with none; the bench
    /// gives its fleets this way (`sovereignty --bench --ships`).
    #[serde(default)]
    pub start_ships: Vec<String>,
    /// How much each more worker at a foundation helps: `n` workers build `n^build_speedup` times
    /// as fast as one. Between 0 (no help) and 1 (every worker counts in full).
    pub build_speedup: f32,
    /// A foundation's hit points when it is placed, as a share of the finished building's.
    pub foundation_hp: f32,
    /// How many units a building's production queue holds.
    pub queue_limit: u32,
    /// Phase 1's scripted opponent: waves of the second player's units that attack-move on the
    /// first player's town center.
    #[serde(default)]
    pub waves: Vec<Wave>,
    /// The market's barter and the caravans' trade (section 2).
    pub market: MarketRules,
    /// The regions (section 8).
    pub regions: RegionRules,
    /// Sovereignty points (section 8).
    pub sovereignty: SovereigntyRules,
    /// Supply (section 2, "İkmal").
    pub supply: SupplyRules,
    /// High ground (section 9).
    pub high_ground: HighGroundRules,
    /// Sight (section 9, "Görüş").
    pub sight: SightRules,
    /// Hiding in the forests (`sim::cover`); none without.
    #[serde(default)]
    pub cover: Option<CoverRules>,
    /// What every attacker but those with an `exempt` tag does to a building, by its owner's age;
    /// none without (each its own damage).
    #[serde(default)]
    pub razing: Option<RazingRules>,
    /// What every unit's walking speed is multiplied by; 1 without.
    #[serde(default = "unscaled")]
    pub speed_scale: f32,
    /// Winning and losing (section 8, "Kazanma koşulları").
    pub victory: VictoryRules,
    /// Drop-offs within this many metres of their owner's town center write to the main stock;
    /// farther ones keep what is brought as a local store (section 2, "Lojistik").
    pub main_radius: f32,
    /// How far apart wagons on rails keep, centre to centre, metres.
    pub rail_gap: f32,
    /// What the match settings offer (section 8, "Maç ayarları").
    pub settings: SettingsChoices,
}

/// What the match settings offer beyond on and off (section 8, "Maç ayarları"): the sovereignty
/// targets (and off), the population caps. Each holds the rules' own value, the default.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsChoices {
    pub targets: Vec<u32>,
    pub pop_caps: Vec<u32>,
    /// On a phone and in the browser, the most a population cap may be, and its default there:
    /// one of `pop_caps`.
    pub mobile_pop_cap: u32,
    pub industrial: IndustrialSetting,
}

/// The Industrial age as a match setting: a match without it ends in the fourth age (section 3);
/// with it the default sovereignty target is its own (section 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndustrialSetting {
    /// Whether a match has it unless its settings say otherwise.
    pub on: bool,
    /// The default target while it is on, offered among the targets then.
    pub target: u32,
}

/// How the market trades (section 2: "resources are bought and sold in lots of 100; each trade
/// moves the price 3% — what is bought dearer, what is sold cheaper — and the price drifts back
/// to balance over 60 seconds").
/// Winning and losing (section 8): a player with none of `keeps` and no soldier is conquered; a
/// finished wonder standing `wonder_hold` seconds wins.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VictoryRules {
    /// The buildings that keep a player in the match (every town center and castle).
    pub keeps: Vec<String>,
    /// Units with any of these tags are no soldiers, even with an attack.
    pub not_soldiers: Vec<String>,
    pub wonder_hold: f32,
}

/// High ground (section 9): a unit standing at least `above` metres higher than what it strikes
/// strikes `attack` times as hard; one standing `above` metres over the plain sees `sight` metres
/// further.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HighGroundRules {
    pub above: f32,
    pub attack: f32,
    pub sight: f32,
}

/// Razing by age (the owner's call, 2026-12-09): what soldiers do to buildings, times the share
/// of the building's owner's age — the wood of the first ages comes down fast, the stone of the
/// later hardly at all to anything but siege.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RazingRules {
    /// Attackers with any of these tags do their own damage whatever the age (siege, ships).
    pub exempt: Vec<String>,
    /// The share in each age; an age not given, 1.
    pub by_age: std::collections::BTreeMap<Age, f32>,
}

/// Hiding in the forests (`sim::cover`; the owner's call, 2026-12-09).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverRules {
    /// The node kind a forest is made of (an id in `resources.ron`).
    pub node: String,
    /// Trees within this of one another are one forest, metres.
    pub link: f32,
    /// A unit with at least `around` trees within `inside` metres is in their forest.
    pub inside: f32,
    pub around: u32,
    /// A forest hides one unit of each side for every this many of its trees.
    pub per_unit: u32,
    /// A side with a unit within this of a hidden one sees it, metres.
    pub reveal: f32,
}

/// Sight (section 9): worked out `updates` times a second.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SightRules {
    pub updates: u32,
    /// What every unit's and building's sight is multiplied by on the map (the fog and what is
    /// found), not in a fight: how far a soldier takes up an enemy stays its own sight. 1 without.
    #[serde(default = "unscaled")]
    pub scale: f32,
}

fn unscaled() -> f32 {
    1.0
}

/// Supply (section 2, "İkmal", to be tested): an army longer than `after` seconds where no supply
/// reaches strikes `attack` as hard, and no building heals it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupplyRules {
    pub after: f32,
    pub attack: f32,
    /// Units with any of these tags are no army, even with an attack.
    pub exempt: Vec<String>,
}

/// Sovereignty points (section 8): a held region's worth a second, times its holder's age's
/// multiplier (section 3's table), and a standing wonder's.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SovereigntyRules {
    /// The points that win.
    pub target: u32,
    /// The share of the target at which everyone is warned, and how long, seconds, the player's
    /// town center then shows on everyone's map (section 8, "Uyarı").
    pub warn_at: f32,
    pub reveal: f32,
    /// A player holding at most `resistance_regions` while another holds more trains units this
    /// much faster (section 8, "Direniş", to be tested).
    pub resistance_regions: u32,
    pub resistance_train: f32,
    /// Each age's multiplier.
    pub age: BTreeMap<Age, f32>,
    /// What each finished wonder adds, a second.
    pub wonder: f32,
}

/// The regions (section 8, "Bölge ele geçirme").
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionRules {
    /// How far from a region's centre its flag point reaches, metres.
    pub flag_radius: f32,
    /// What a region is worth while held, by its kind.
    pub value: RegionValues,
    /// Taking a flag point.
    pub capture: CaptureRules,
    /// The gold a held region pays its holder, a second (section 8: 0.5).
    pub tax: f32,
    /// The factor on it while the region is linked (section 2, "Bağlı bölge": 25% more).
    pub linked_tax: f32,
    /// The factor on the holder's fishing in a sea region of theirs (section 8: "+%25 verim").
    pub sea_fishing: f32,
}

/// Taking a flag point (section 8, "Bölge ele geçirme", 2–5).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureRules {
    /// Seconds one soldier takes to take a neutral point, and as long to neutralise a held one.
    pub time: f32,
    /// Seconds an empty point takes to fill back to its holder (or, unheld, to empty).
    pub refill: f32,
    /// The most the soldiers on a point speed it up, times.
    pub most: f32,
    /// A unit with any of these tags takes points…
    pub by: Vec<String>,
    /// …unless it has one of these.
    pub never: Vec<String>,
    /// What a unit with one of these tags counts as, in soldiers; one otherwise.
    pub counts: Vec<(String, f32)>,
    /// A unit with any of these tags takes a sea region's buoy tower, and only such a one (section
    /// 8: "yalnız savaş gemileri").
    pub sea_by: Vec<String>,
}

/// What a region is worth while held (section 8: "normal bölge 1, zengin bölge 1,5, oyuncunun
/// başlangıç bölgesi 0,5").
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionValues {
    pub start: f32,
    pub normal: f32,
    pub rich: f32,
    /// A sea region's (section 8: "Değeri 1'dir").
    pub sea: f32,
    /// Added while the region is linked to its holder's town center (section 2, "Bağlı bölge").
    pub linked: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketRules {
    /// What one lot is, units of the resource.
    pub lot: u32,
    /// The gold a lot of food or wood costs at balance.
    pub price: u32,
    /// How far one trade moves the price, a share (0.03).
    pub slip: f32,
    /// Seconds the price takes to drift back to balance after a trade.
    pub recovery: f32,
    /// The gold a caravan brings home per metre between its markets.
    pub gold_per_metre: f32,
}

/// One attack wave: at `at` seconds into the match, these units (`(id, count)`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wave {
    pub at: f32,
    pub units: Vec<(String, u32)>,
}

/// A number a technology or a nation changes. Each says what its effect's `tag` names. A tag
/// matches what carries it among its `tags`, and what has it as its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Stat {
    /// Speed of the units carrying the tag, metres a second: added (Iron Rail's 2), and a factor
    /// taken after what is added.
    Speed,
    /// What the workers carrying the tag carry in one load.
    Carry,
    /// How fast units carrying the tag are trained.
    TrainSpeed,
    /// How fast the workers carrying the tag gather from trees, gold mines, farms.
    WoodGatherRate,
    GoldGatherRate,
    FarmGatherRate,
    /// How fast the workers carrying the tag gather anything, a factor on top of the one for the
    /// kind of work (Magna Carta).
    GatherRate,
    /// What a resource node of the tag's kind (an id in `data/resources.ron`) holds: a farm's
    /// field when it grows; every gold mine on the map when the technology is done.
    Amount,
    /// The attack's damage of the units carrying the tag, whatever its kind: added, or a factor
    /// (gunpowder's 20% more), the factor taken after what is added.
    Attack,
    /// How fast the units carrying the tag strike or shoot, a factor: their attack's interval is
    /// divided by it (the thumb ring's 15% faster).
    AttackSpeed,
    /// What the units carrying the tag do to buildings, a factor on top of their attack (siege
    /// engineering's 20% more).
    BuildingAttack,
    /// The attack's range of the units carrying the tag, metres.
    Range,
    /// The melee and the pierce armour of the units carrying the tag.
    MeleeArmor,
    PierceArmor,
    /// The gold a trader carrying the tag brings home.
    TradeGold,
    /// How much a local store holds (the tag `store`: every one), a factor.
    Capacity,
    /// What a unit, building or technology carrying the tag costs, a factor (a discount: 0.75).
    Cost,
    /// The most hit points of the units and buildings carrying the tag: added (the bloodline's
    /// 20), or a factor, the factor taken after what is added.
    Hp,
    /// How fast the workers carrying the tag gather from hunted animals.
    HuntGatherRate,
    /// How far the units and buildings carrying the tag see, metres added (the watchman's
    /// lantern's 3).
    Sight,
    /// How fast the buildings carrying the tag go up, a factor (architecture's 20%).
    BuildSpeed,
    /// Arrows the shooting buildings carrying the tag loose at once, added (murder holes' one).
    Shots,
    /// The pierce attack's damage of the units and buildings carrying the tag, added (chemistry's
    /// one).
    PierceAttack,
    /// How fast the units and buildings carrying the tag heal, a factor (the healers' mastery's
    /// two).
    HealRate,
    /// What each melee blow on a building carrying the tag does back to the one who struck it,
    /// added (hot oil on the walls).
    MeleeRecoil,
    /// What siege does to the buildings carrying the tag, a factor (a strengthened castle's 0.8).
    SiegeDamageTaken,
    /// Whether the shots of the units and buildings carrying the tag aim where a moving target will
    /// be rather than where it stands, added: above 0 they do (ballistics).
    Leads,
    /// Whether the arrows of the units carrying the tag follow their target and never miss, added:
    /// above 0 they do (the archers' thumb ring).
    Homing,
    /// How fast the units carrying the tag go on any road, a factor on top of what the road gives
    /// them (the Mongols' post roads, Yam: 10% more).
    RoadSpeed,
    /// Whether the units on rails carrying the tag pass those coming the other way, added: above 0
    /// they do, and two that both do never wait for one another on a single line (the switch).
    Passes,
    /// The population the units carrying the tag take, a factor rounded to a whole number
    /// (Devşirme's 0: janissaries take none).
    Population,
    /// The gold tax of the regions a player holds, a factor; tag `region` (the tax ledger's 25%).
    Tax,
    /// The sovereignty points from the regions a player holds, a factor; tag `region` (the
    /// Divan's 15%).
    RegionPoints,
    /// How fast a player's soldiers take flag points, a factor; tag `region` (the holy banner's
    /// 25%).
    CaptureSpeed,
    /// How fast the units carrying the tag go in a region their owner holds linked, a factor (the
    /// post relays' 10%).
    LinkedSpeed,
    /// How far a lot bartered moves the price, added to the rules' share; tag `market` (banking's
    /// 3% to 2%: −0.01).
    Slip,
    /// How much the buildings carrying the tag make a second, a factor (mass production's 25%).
    Production,
    /// Whether every region a player holds linked to a town center is wired as if a telegraph
    /// tower stood in it, added: above 0 it is; tag `region` (the Telegraph Network).
    Wired,
    /// What the carriers carrying the tag haul in one trip, a factor (the Mongols' Atlı Posta:
    /// ox carts twice).
    Haul,
}

/// What a technology or a nation's bonus does.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Effect {
    /// Multiplies a stat of everything carrying a tag: `Multiply(tag: "villager", stat: Speed, by: 1.1)`.
    Multiply { tag: String, stat: Stat, by: f32 },
    /// Adds to a stat of everything carrying a tag.
    Add {
        tag: String,
        stat: Stat,
        amount: f32,
    },
    /// Makes a unit, building or technology available from `age`, earlier than its own (the
    /// Mongols' ox cart in the Tribal Age).
    Unlock { id: String, age: Age },
    /// Turns every unit of one type into another (upgrade lines, the firearms reform).
    Convert { from: String, to: String },
}

/// A technology.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechDef {
    pub id: String,
    pub name: String,
    /// One line for the player: what it does (the command grid's tooltip).
    #[serde(default)]
    pub description: Option<String>,
    pub age: Age,
    /// Id of the building that researches it.
    pub building: String,
    pub cost: Cost,
    /// Seconds.
    pub time: f32,
    #[serde(default)]
    pub requires: Vec<String>,
    pub effects: Vec<Effect>,
    /// What bonuses look for besides its id: `gunpowder`… (a nation's gunpowder technologies
    /// cheaper).
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Advancing into an age (design document, section 3), researched at the town center.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgeDef {
    pub age: Age,
    /// "Kingdom Age".
    pub name: String,
    pub cost: Cost,
    /// Seconds; the town center trains nothing meanwhile.
    pub time: f32,
    /// What the player must have first.
    #[serde(default)]
    pub requires: Vec<AgeRequirement>,
}

/// One condition for advancing.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum AgeRequirement {
    /// Finished buildings of `count` different kinds of `age` (the town center does not count:
    /// every player has one).
    KindsOf { age: Age, count: u32 },
    /// A finished building of each of these kinds.
    Buildings(Vec<String>),
    /// This technology researched.
    Tech(String),
}

/// A nation (design document, section 6): what its players start with, how they differ, and what
/// is theirs alone.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NationDef {
    pub id: String,
    pub name: String,
    /// Its way of playing in a few words, for choosing it (section 6's "Tarz").
    #[serde(default)]
    pub description: Option<String>,
    /// Added to the starting resources.
    #[serde(default)]
    pub starting_bonus: Cost,
    /// Units its players start with besides the match's (the Mongols' two scouts).
    #[serde(default)]
    pub starting_units: Vec<String>,
    /// What holds for its players from the start, as a technology's effects do once researched.
    #[serde(default)]
    pub bonuses: Vec<Effect>,
    /// What holds from an age on, for each player once in it (the English archers' range).
    #[serde(default)]
    pub age_bonuses: Vec<AgeBonus>,
    /// Its own units and building: trained and built by its players alone. Left out until they
    /// are in the data.
    #[serde(default)]
    pub unique_unit: Option<String>,
    #[serde(default)]
    pub super_unit: Option<String>,
    #[serde(default)]
    pub unique_building: Option<String>,
    /// Its own technologies, researched by its players alone (section 6: two at the castle).
    #[serde(default)]
    pub techs: Vec<String>,
    /// Buildings of everyone's its players have one of their own instead: `{"temple": "kulliye"}`.
    #[serde(default)]
    pub replaces: BTreeMap<String, String>,
    /// Buildings its players pack up, carry and set up elsewhere (the Mongols').
    #[serde(default)]
    pub packs: Option<Packing>,
}

/// Which buildings a nation packs up and how: packed, a building travels as `unit` (id in
/// `units.ron`), bearing the share of hit points it had, and sets itself up where it is sent.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Packing {
    pub buildings: Vec<String>,
    pub unit: String,
    /// Seconds to pack up, standing useless meanwhile.
    pub pack_time: f32,
    /// Seconds to set up again where it is put down, with no worker.
    pub setup_time: f32,
}

/// A nation's effects that hold from an age on.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgeBonus {
    pub age: Age,
    pub effects: Vec<Effect>,
}
