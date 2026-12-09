//! A match's starting state: the map and where each player's base stands. What every base starts
//! with — buildings, units, the resource nodes around it — is the match rules' (`data/match.ron`),
//! laid out here the same way for every player, turned toward the map's centre, so starts mirror
//! each other.

use std::collections::BTreeSet;

use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use super::map::MapSpec;
use super::PlayerId;
use crate::data::{GameData, StartNodes};

/// One player's start.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlayerStart {
    pub player: PlayerId,
    /// Where the base's centre stands, world `(x, z)`.
    pub base: Vec2,
    /// The nation played (id in `data/nations/`): its buildings' look, its bonuses (`sim::nation`).
    pub nation: String,
}

/// Why a scenario does not fit the data.
#[derive(Debug, PartialEq)]
pub enum SetupError {
    DuplicatePlayer(PlayerId),
    BaseOffMap(PlayerId),
    /// A start building has no footprint, so it cannot stand.
    NoFootprint(String),
    UnknownNation(PlayerId, String),
    Settings(super::settings::SettingsError),
    /// A unit put on the map of a kind not in `units.ron`.
    UnknownUnit(String),
    /// A unit put on the map for no player of the scenario, or off it.
    UnitAstray(String),
    /// A building put on the map of a kind not in `buildings.ron`, or one with no footprint.
    UnknownBuilding(String),
    /// A building put on the map for no player of the scenario, or off it.
    BuildingAstray(String),
}

impl std::fmt::Display for SetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SetupError::DuplicatePlayer(p) => write!(f, "player {} is listed twice", p.0),
            SetupError::BaseOffMap(p) => write!(f, "player {}'s base is off the map", p.0),
            SetupError::NoFootprint(b) => write!(f, "start building \"{b}\" has no footprint in buildings.ron"),
            SetupError::UnknownNation(p, n) => write!(f, "player {} plays \"{n}\", which is not in data/nations", p.0),
            SetupError::Settings(e) => e.fmt(f),
            SetupError::UnknownUnit(u) => write!(f, "a unit \"{u}\" is put on the map, which is not in units.ron"),
            SetupError::UnitAstray(u) => write!(f, "a unit \"{u}\" is put on the map off it, or for no player of the match"),
            SetupError::UnknownBuilding(b) => write!(f, "a building \"{b}\" is put on the map, which is not in buildings.ron or has no footprint"),
            SetupError::BuildingAstray(b) => write!(f, "a building \"{b}\" is put on the map off it, or for no player of the match"),
        }
    }
}

impl std::error::Error for SetupError {}

/// Makes a named map's scenario.
pub type MakeScenario = fn() -> Scenario;

/// Everything needed to begin a match.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Scenario {
    pub map: MapSpec,
    pub players: Vec<PlayerStart>,
    /// The resource nodes the map itself lays, beyond each base's own (the rules'): a generated
    /// map's forests, game and rich mines (`sim::mapgen`).
    pub nodes: Vec<MapNode>,
    /// The match's settings; `None`, the data's rules as they are (`sim::settings`).
    pub settings: Option<super::settings::MatchSettings>,
    /// Units standing on the map from the start, beyond the bases' (the tutorial's band).
    #[serde(default)]
    pub units: Vec<PlacedUnit>,
    /// Buildings standing on the map from the start, finished, beyond the bases' (a showcase's
    /// walls and rails).
    #[serde(default)]
    pub buildings: Vec<PlacedBuilding>,
}

/// A unit a scenario puts on the map.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlacedUnit {
    pub player: PlayerId,
    /// Id in `data/units.ron`.
    pub kind: String,
    /// World `(x, z)`.
    pub at: Vec2,
}

/// A building a scenario puts on the map, finished.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlacedBuilding {
    pub player: PlayerId,
    /// Id in `data/buildings.ron`.
    pub kind: String,
    /// World `(x, z)` of its centre (snapped to the cells its footprint covers).
    pub at: Vec2,
}

/// Which map a match is played on: a test map by its name ([`Scenario::MAPS`]), or one made from
/// a template of `data/maps.ron` at a size, from a seed (`sim::mapgen`).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MapChoice {
    Test(String),
    Made {
        template: String,
        size: String,
        seed: u64,
    },
}

impl MapChoice {
    /// The match's scenario on this map, its players on the scenario's nations.
    pub fn scenario(&self, data: &GameData) -> Result<Scenario, super::mapgen::MapError> {
        match self {
            MapChoice::Test(name) => Scenario::named(name)
                .ok_or_else(|| super::mapgen::MapError::UnknownTemplate(name.clone())),
            MapChoice::Made {
                template,
                size,
                seed,
            } => super::mapgen::generate(data, template, size, *seed),
        }
    }
}

/// A resource node a map lays.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MapNode {
    /// Id in `data/resources.ron`.
    pub kind: String,
    /// World `(x, z)`.
    pub at: Vec2,
    /// What it holds, when not its kind's amount (a rich region's mine).
    pub amount: Option<u32>,
}

/// Spacing of the starting line-up, metres — a cell apart, wider than units push each other.
pub const START_SPACING: f32 = 2.0;
/// How far apart along the coast a base's fish lie, metres: room between them for a harbour on the
/// shore before the base (8 m) and boats to come alongside it.
pub const SEA_NODE_SPACING: f32 = 12.0;
/// How far apart a starting fleet's ships lie, along the coast and out to sea, metres: a galley's
/// length and room to turn.
pub const FLEET_SPACING: f32 = 8.0;
/// How far in front of the base's centre, toward the map's centre, the units line up, metres.
const LINE_UP_DISTANCE: f32 = 8.0;

impl Scenario {
    /// The nation every player of [`test_duel`](Self::test_duel) plays unless told another.
    pub const NATION: &'static str = "ottoman";

    /// The 1v1 test map: flat, 160 m, two bases in opposite corners.
    pub fn test_duel() -> Self {
        let corner = MapSpec::DUEL.half_extent() * 0.6;
        Scenario {
            map: MapSpec::DUEL,
            players: vec![
                PlayerStart {
                    player: PlayerId(0),
                    base: Vec2::new(-corner, corner),
                    nation: Self::NATION.into(),
                },
                PlayerStart {
                    player: PlayerId(1),
                    base: Vec2::new(corner, -corner),
                    nation: Self::NATION.into(),
                },
            ],
            nodes: Vec::new(),
            settings: None,
            units: Vec::new(),
            buildings: Vec::new(),
        }
    }

    /// The 1v1 coast test map (section 9's "Kıyı"): the sea along the east edge, the two bases
    /// mirrored along the coast, some 50 m inland, each with as much shore before it.
    pub fn coast_duel() -> Self {
        Scenario {
            map: MapSpec::COAST,
            players: vec![
                PlayerStart {
                    player: PlayerId(0),
                    base: Vec2::new(-16.0, 48.0),
                    nation: Self::NATION.into(),
                },
                PlayerStart {
                    player: PlayerId(1),
                    base: Vec2::new(-16.0, -48.0),
                    nation: Self::NATION.into(),
                },
            ],
            nodes: Vec::new(),
            settings: None,
            units: Vec::new(),
            buildings: Vec::new(),
        }
    }

    /// The 1v1 river test map: the river between the two bases, mirrored across it, some 48 m from
    /// it each.
    pub fn river_duel() -> Self {
        Scenario {
            map: MapSpec::RIVER,
            players: vec![
                PlayerStart {
                    player: PlayerId(0),
                    base: Vec2::new(0.0, 48.0),
                    nation: Self::NATION.into(),
                },
                PlayerStart {
                    player: PlayerId(1),
                    base: Vec2::new(0.0, -48.0),
                    nation: Self::NATION.into(),
                },
            ],
            nodes: Vec::new(),
            settings: None,
            units: Vec::new(),
            buildings: Vec::new(),
        }
    }

    /// The names a match can be asked for by (`--map`), with its scenario.
    pub const MAPS: [(&'static str, MakeScenario); 3] = [
        ("duel", Scenario::test_duel),
        ("coast", Scenario::coast_duel),
        ("river", Scenario::river_duel),
    ];

    /// The scenario named `name` among [`MAPS`](Self::MAPS).
    pub fn named(name: &str) -> Option<Self> {
        Self::MAPS
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, make)| make())
    }

    /// The same, played with `settings`.
    #[must_use]
    pub fn with_settings(mut self, settings: super::settings::MatchSettings) -> Self {
        self.settings = Some(settings);
        self
    }

    /// The same, the players playing `nations` in turn (the first player the first).
    #[must_use]
    pub fn with_nations(mut self, nations: &[String]) -> Self {
        for (start, nation) in self.players.iter_mut().zip(nations) {
            start.nation = nation.clone();
        }
        self
    }

    /// Checks the scenario against the data: every player once, every base on the map, every start
    /// building able to stand. (What the rules name exists: `GameData::load` checked that.)
    pub fn validate(&self, data: &GameData) -> Result<(), SetupError> {
        let half = self.map.half_extent();
        let mut seen = std::collections::BTreeSet::new();
        for start in &self.players {
            if !seen.insert(start.player) {
                return Err(SetupError::DuplicatePlayer(start.player));
            }
            if start.base.abs().max_element() > half {
                return Err(SetupError::BaseOffMap(start.player));
            }
            if !data.nations.contains_key(&start.nation) {
                return Err(SetupError::UnknownNation(
                    start.player,
                    start.nation.clone(),
                ));
            }
        }
        if let Some(b) = data.rules.start_buildings.iter().find(|b| {
            data.buildings
                .get(*b)
                .is_some_and(|d| d.footprint.is_none())
        }) {
            return Err(SetupError::NoFootprint(b.clone()));
        }
        if let Some(settings) = &self.settings {
            settings.check(data).map_err(SetupError::Settings)?;
        }
        for u in &self.units {
            if data.unit(&u.kind).is_none() {
                return Err(SetupError::UnknownUnit(u.kind.clone()));
            }
            if !seen.contains(&u.player) || u.at.abs().max_element() > half {
                return Err(SetupError::UnitAstray(u.kind.clone()));
            }
        }
        for b in &self.buildings {
            if data
                .buildings
                .get(&b.kind)
                .is_none_or(|d| d.footprint.is_none())
            {
                return Err(SetupError::UnknownBuilding(b.kind.clone()));
            }
            if !seen.contains(&b.player) || b.at.abs().max_element() > half {
                return Err(SetupError::BuildingAstray(b.kind.clone()));
            }
        }
        Ok(())
    }

    /// The unit vector from a base toward the map's centre (a base on the centre faces north).
    pub fn facing(base: Vec2) -> Vec2 {
        (-base).normalize_or(Vec2::new(0.0, -1.0))
    }

    /// Where the `i`-th starting unit stands: rows of four in front of the base, toward the centre.
    pub fn start_position(base: Vec2, i: usize) -> Vec3 {
        let ahead = Self::facing(base);
        let side = Vec2::new(-ahead.y, ahead.x);
        let (col, row) = ((i % 4) as f32 - 1.5, (i / 4) as f32);
        let at =
            base + ahead * (LINE_UP_DISTANCE + row * START_SPACING) + side * col * START_SPACING;
        Vec3::new(at.x, 0.0, at.y)
    }

    /// Where the sea's nodes of one kind go, on its `draught`'s water midway out: `per_player`
    /// before each base, [`SEA_NODE_SPACING`] apart along the coast and centred on the base's line;
    /// and `across` spread evenly along each coast (on a map with a sea on both sides, a base's on
    /// the sea it is near). None on a map without a sea.
    pub fn sea_positions(
        &self,
        nodes: &crate::data::SeaNodes,
        draught: crate::data::Draught,
    ) -> Vec<Vec3> {
        let Some(sea) = self.map.sea else {
            return Vec::new();
        };
        let half = self.map.half_extent();
        // Where along the coast, and on which side's sea.
        let mut zs: Vec<(f32, f32)> = Vec::new();
        for start in &self.players {
            let n = nodes.per_player as f32;
            let side = sea.side_of(start.base.x);
            zs.extend((0..nodes.per_player).map(|i| {
                (
                    start.base.y + (i as f32 - (n - 1.0) * 0.5) * SEA_NODE_SPACING,
                    side,
                )
            }));
        }
        let n = nodes.across as f32;
        for &side in sea.sides() {
            zs.extend(
                (0..nodes.across).map(|i| (-half + self.map.size * (i as f32 + 0.5) / n, side)),
            );
        }
        zs.into_iter()
            .map(|(z, side)| Vec3::new(sea.middle_of(draught, z, half) * side, 0.0, z))
            .collect()
    }

    /// Where a river's nodes of one kind go, in its middle — those of the shallows alone: a river
    /// has no deep water. `per_player` level with each base along the river, [`SEA_NODE_SPACING`]
    /// apart and centred on the base's line; `across` spread evenly along it. One that would lie in
    /// a ford, which is waded, moves on out of it, away from the map's centre — as far as its turn
    /// would have to on the other half, so a turned map's two sides keep theirs alike. None on a
    /// map without a river (the owner's wish, 2026-12-09: "balıklar oyunda hiç yok"). Bases level
    /// with each other across it share theirs.
    pub fn river_positions(
        &self,
        nodes: &crate::data::SeaNodes,
        draught: crate::data::Draught,
    ) -> Vec<Vec3> {
        let Some(river) = self
            .map
            .river
            .as_ref()
            .filter(|_| draught == crate::data::Draught::Shallow)
        else {
            return Vec::new();
        };
        let half = self.map.half_extent();
        let mut alongs: Vec<f32> = Vec::new();
        for start in &self.players {
            let (base, _) = river.local(start.base.x, start.base.y);
            let n = nodes.per_player as f32;
            alongs.extend(
                (0..nodes.per_player)
                    .map(|i| base + (i as f32 - (n - 1.0) * 0.5) * SEA_NODE_SPACING),
            );
        }
        let n = nodes.across as f32;
        alongs.extend((0..nodes.across).map(|i| -half + self.map.size * (i as f32 + 0.5) / n));
        alongs
            .into_iter()
            .map(|along| {
                let out = if along < 0.0 { -1.0 } else { 1.0 };
                let mut at = along;
                while river.forded_at(at) || (river.turned && river.forded_at(-at)) {
                    at += out * crate::grid::CELL_SIZE;
                }
                let (x, z) = river.world(at, river.middle_at(at));
                Vec3::new(x, 0.0, z)
            })
            .fold(Vec::new(), |mut kept: Vec<Vec3>, at| {
                if !kept.iter().any(|k| k.distance(at) < 1.0) {
                    kept.push(at);
                }
                kept
            })
    }

    /// Where a starting fleet lies before `base`, a ship for each of `draughts` and in its order:
    /// a grid over the water from the shore out to the map's edge, columns along the coast
    /// [`FLEET_SPACING`] apart and centred on the base's line, as many rows out to sea as fit. The
    /// deep-draught ships take the outermost places on deep water, the others the rest from the
    /// shore out (a shallow-draught ship sails deep water too). As many columns as it takes. None
    /// on a map without a sea.
    pub fn fleet_positions(&self, base: Vec2, draughts: &[crate::data::Draught]) -> Vec<Vec3> {
        use crate::data::Draught;
        let Some(sea) = self.map.sea else {
            return Vec::new();
        };
        let half = self.map.half_extent();
        let rows = ((half - sea.shore_at(base.y)) / FLEET_SPACING)
            .floor()
            .max(1.0) as usize;
        let deep_ships = draughts.iter().filter(|d| **d == Draught::Deep).count();
        let mut columns = draughts.len().div_ceil(rows).max(1);
        loop {
            // Every place, and whether it is on deep water clear of the shallows by half a spacing.
            let places: Vec<(Vec3, bool)> = (0..columns * rows)
                .map(|i| {
                    let (column, row) = (i % columns, i / columns);
                    let z = base.y + (column as f32 - (columns as f32 - 1.0) * 0.5) * FLEET_SPACING;
                    let from = sea.shore_at(z);
                    let x = from + (half - from) * (row as f32 + 0.5) / rows as f32;
                    (
                        Vec3::new(x * sea.side_of(base.x), 0.0, z),
                        x > sea.deep_at(z) + FLEET_SPACING * 0.5,
                    )
                })
                .collect();
            if places.iter().filter(|(_, deep)| *deep).count() >= deep_ships {
                // Deep ships from the outermost place in, the others from the innermost out.
                let mut order: Vec<usize> = (0..places.len()).collect();
                order.sort_by(|&a, &b| places[b].0.x.total_cmp(&places[a].0.x));
                let mut deep = order.iter().copied().filter(|&i| places[i].1);
                let mut taken = vec![false; places.len()];
                let mut out = vec![Vec3::ZERO; draughts.len()];
                for (ship, d) in draughts.iter().enumerate() {
                    if *d == Draught::Deep {
                        let i = deep.next().expect("counted above");
                        taken[i] = true;
                        out[ship] = places[i].0;
                    }
                }
                let mut rest = order.iter().rev().copied().filter(|&i| !taken[i]);
                for (ship, d) in draughts.iter().enumerate() {
                    if *d == Draught::Shallow {
                        out[ship] = places[rest.next().expect("as many places as ships")].0;
                    }
                }
                return out;
            }
            columns += 1;
        }
    }

    /// Where a base's nodes of one kind go: spread evenly over the patch's arc, at distances drawn
    /// from a fixed low-discrepancy sequence (no randomness: every machine lays out the same start),
    /// each on a free cell's centre that `reserved` does not hold. `reserved` is added to.
    pub fn node_positions(
        base: Vec2,
        nodes: &StartNodes,
        grid: &PlacementGrid,
        reserved: &mut BTreeSet<(i32, i32)>,
    ) -> Vec<Vec3> {
        let ahead = Self::facing(base);
        let (bearing, width) = (nodes.bearing.0.to_radians(), nodes.bearing.1.to_radians());
        let (near, far) = nodes.distance;
        let mut out = Vec::with_capacity(nodes.count as usize);
        for i in 0..nodes.count {
            let spot = (0..8u32).find_map(|attempt| {
                let k = f64::from(i * 8 + attempt);
                let angle = bearing - width / 2.0
                    + width * ((i as f32 + 0.5) / nodes.count as f32)
                    + attempt as f32 * 0.07;
                let frac = ((k * 0.618_033_988_75) % 1.0) as f32;
                let dist = near + (far - near) * frac;
                // Clockwise on screen (x right, z down) from the direction toward the centre.
                let dir = Vec2::new(
                    ahead.x * angle.cos() - ahead.y * angle.sin(),
                    ahead.x * angle.sin() + ahead.y * angle.cos(),
                );
                let p = base + dir * dist;
                let (x, z) = grid.cell_at(Vec3::new(p.x, 0.0, p.y));
                let cell = CellRect {
                    x,
                    z,
                    width: 1,
                    depth: 1,
                };
                (grid.is_free(cell) && !reserved.contains(&(x, z)))
                    .then(|| ((x, z), grid.centre_of(cell)))
            });
            match spot {
                Some((cell, at)) => {
                    reserved.insert(cell);
                    out.push(at);
                }
                None => {
                    tracing::warn!(kind = %nodes.kind, i, "no free cell for a start node; skipped")
                }
            }
        }
        out
    }

    /// The cells around a base kept clear of resource nodes: every taken cell within `radius` of it
    /// and its neighbours, so villagers can walk around the buildings to drop off.
    pub fn clearing(base: Vec2, grid: &PlacementGrid, radius: f32) -> BTreeSet<(i32, i32)> {
        let (cx, cz) = grid.cell_at(Vec3::new(base.x, 0.0, base.y));
        let r = (radius / grid.cell).ceil() as i32;
        let mut out = BTreeSet::new();
        for x in cx - r..=cx + r {
            for z in cz - r..=cz + r {
                if !grid.is_free(CellRect {
                    x,
                    z,
                    width: 1,
                    depth: 1,
                }) {
                    out.extend((-1..=1).flat_map(|dx| (-1..=1).map(move |dz| (x + dx, z + dz))));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_a_scenario_puts_on_the_map_stand_there_and_one_astray_is_refused() {
        let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        let placed = |player: u8, kind: &str, at: Vec2| PlacedUnit {
            player: PlayerId(player),
            kind: kind.into(),
            at,
        };
        let mut scenario = Scenario::test_duel();
        scenario.units = vec![
            placed(1, "militia", Vec2::new(10.0, 6.0)),
            placed(1, "militia", Vec2::new(12.0, 6.0)),
        ];
        scenario
            .validate(&data)
            .expect("two militia of the second player's, on the map");
        let mut world = gizmo::prelude::World::new();
        crate::sim::setup(&mut world, data.clone(), &scenario).expect("it sets up");
        let there: Vec<Vec2> = world
            .query::<(&crate::sim::SimUnit, &Transform)>()
            .iter()
            .filter(|(u, _)| u.owner == PlayerId(1) && u.kind == "militia")
            .map(|(_, t)| Vec2::new(t.position.x, t.position.z))
            .collect();
        assert_eq!(
            there.len(),
            2,
            "the rules start no one with militia: these are the scenario's"
        );
        assert!(
            there
                .iter()
                .all(|at| at.distance(Vec2::new(11.0, 6.0)) < 1.5),
            "{there:?}"
        );

        let with = |unit: PlacedUnit| Scenario {
            units: vec![unit],
            ..Scenario::test_duel()
        };
        assert_eq!(
            with(placed(1, "dragon", Vec2::ZERO)).validate(&data),
            Err(SetupError::UnknownUnit("dragon".into()))
        );
        assert_eq!(
            with(placed(5, "militia", Vec2::ZERO)).validate(&data),
            Err(SetupError::UnitAstray("militia".into())),
            "no fifth player"
        );
        assert_eq!(
            with(placed(0, "militia", Vec2::new(500.0, 0.0))).validate(&data),
            Err(SetupError::UnitAstray("militia".into())),
            "off the map"
        );
        // A scenario written before there were any reads as one with none.
        let old = ron::to_string(&Scenario::test_duel())
            .expect("a scenario is written")
            .replace(",units:[]", "");
        assert!(!old.contains("units:"), "{old}");
        assert_eq!(
            ron::from_str::<Scenario>(&old).expect("and read").units,
            Vec::new()
        );
    }

    #[test]
    fn buildings_a_scenario_puts_on_the_map_stand_finished_and_one_astray_is_refused() {
        let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        let placed = |player: u8, kind: &str, at: Vec2| PlacedBuilding {
            player: PlayerId(player),
            kind: kind.into(),
            at,
        };
        let mut scenario = Scenario::test_duel();
        // A wall of three pieces, and a rail of four the first player's network is made of.
        scenario.buildings = (0..3)
            .map(|i| placed(1, "stone_wall", Vec2::new(-4.0 + 2.0 * i as f32, 0.0)))
            .collect();
        scenario.buildings.extend(
            (0..4).map(|i| placed(0, "wagon_rail", Vec2::new(-5.0 + 2.0 * i as f32, 20.0))),
        );
        scenario
            .validate(&data)
            .expect("on the map, for the scenario's players");
        let mut world = gizmo::prelude::World::new();
        crate::sim::setup(&mut world, data.clone(), &scenario).expect("it sets up");
        let walls = world.query::<(gizmo::prelude::Entity, &crate::sim::SimBuilding)>();
        let walls: Vec<_> = walls
            .iter()
            .filter(|(_, b)| b.kind == "stone_wall")
            .map(|(e, b)| (e, b.owner))
            .collect();
        assert_eq!(walls.len(), 3);
        assert!(
            walls.iter().all(|&(e, owner)| owner == PlayerId(1)
                && world
                    .query::<&crate::sim::construction::Construction>()
                    .get(e)
                    .is_none()),
            "standing, not foundations"
        );
        let rails = world.get_resource::<crate::sim::Rails>().expect("set up");
        assert_eq!(
            rails.of(PlayerId(0)).map(|n| n.cells().count()),
            Some(4),
            "the rail's pieces joined the network"
        );

        let with = |building: PlacedBuilding| Scenario {
            buildings: vec![building],
            ..Scenario::test_duel()
        };
        assert_eq!(
            with(placed(1, "pyramid", Vec2::ZERO)).validate(&data),
            Err(SetupError::UnknownBuilding("pyramid".into()))
        );
        assert_eq!(
            with(placed(5, "house", Vec2::ZERO)).validate(&data),
            Err(SetupError::BuildingAstray("house".into())),
            "no fifth player"
        );
        assert_eq!(
            with(placed(0, "house", Vec2::new(0.0, -500.0))).validate(&data),
            Err(SetupError::BuildingAstray("house".into())),
            "off the map"
        );
        let old = ron::to_string(&Scenario::test_duel())
            .expect("a scenario is written")
            .replace(",buildings:[]", "");
        assert_eq!(
            ron::from_str::<Scenario>(&old)
                .expect("one written before there were any is read")
                .buildings,
            Vec::new()
        );
    }

    #[test]
    fn opposite_bases_get_mirrored_starts() {
        let nodes = StartNodes {
            kind: "tree".into(),
            count: 6,
            distance: (12.0, 18.0),
            bearing: (100.0, 50.0),
        };
        let (a, b) = (Vec2::new(-48.0, 48.0), Vec2::new(48.0, -48.0));
        let grid = PlacementGrid::centred(2.0, 80, 80);
        let pa = Scenario::node_positions(a, &nodes, &grid, &mut BTreeSet::new());
        let pb = Scenario::node_positions(b, &nodes, &grid, &mut BTreeSet::new());
        assert_eq!(pa.len(), 6);
        for (p, q) in pa.iter().zip(&pb) {
            // Point symmetry through the map's centre, up to the cell snap.
            assert!((*p + *q).length() <= 2.0 * 1.5, "{p:?} vs {q:?}");
        }
        let far: Vec<f32> = pa.iter().map(|p| Vec2::new(p.x, p.z).distance(a)).collect();
        assert!(far.iter().all(|d| (10.5..=19.5).contains(d)), "{far:?}");
    }

    #[test]
    fn units_line_up_toward_the_centre() {
        let base = Vec2::new(-48.0, 48.0);
        let first = Scenario::start_position(base, 0);
        assert!(
            Vec2::new(first.x, first.z).length() < base.length(),
            "closer to the centre than the base"
        );
    }
}
