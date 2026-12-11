//! The simulation: a fixed 20 Hz step that changes the world only through commands (design
//! document, section 13).
//!
//! This layer knows nothing of drawing, input or windows, so the same code runs in the client, in
//! a headless test and, later, on the authoritative server. Presentation reads it — the units'
//! `Transform`s and [`PrevPosition`]s, blended by [`SimClock::alpha`] — and never writes it.
//!
//! One step, in the document's order (later phases fill the gaps):
//! 1. apply the commands due ([`CommandQueue`]);
//! 2. economy: the workers' tasks — gathering and building ([`worker`]); the foundations' progress
//!    ([`construction`]); the production queues ([`production`]);
//! 3. movement: pathfinding writes velocities, the step moves the units;
//! 4. combat, sight, regions and victory *(phases 1–4)*.

pub mod age;
#[cfg(test)]
mod aim_tests;
pub mod animal;
#[cfg(test)]
mod animal_tests;
mod bridge;
#[cfg(test)]
mod bridge_tests;
mod building;
mod capture;
#[cfg(test)]
mod capture_tests;
mod clock;
#[cfg(test)]
mod coast_tests;
pub mod combat;
mod command;
pub mod construction;
pub mod cover;
#[cfg(test)]
mod defence_tech_tests;
pub mod depot;
pub mod economy;
pub mod factory;
#[cfg(test)]
mod factory_tests;
pub mod farm;
#[cfg(test)]
mod fish_tests;
#[cfg(test)]
mod fleet_tests;
pub mod garrison;
#[cfg(test)]
mod garrison_tests;
pub mod gather;
pub mod ground;
mod haul;
mod heal;
mod health;
mod ids;
#[cfg(test)]
mod industrial_bonuses_tests;
#[cfg(test)]
mod industrial_techs_tests;
#[cfg(test)]
mod industrial_units_tests;
#[cfg(test)]
mod landing_tests;
#[cfg(test)]
mod link_tests;
pub mod map;
pub mod mapgen;
#[cfg(test)]
mod mapgen_tests;
mod march;
pub mod market;
#[cfg(test)]
mod military_tech_tests;
pub mod modifiers;
pub mod nation;
#[cfg(test)]
mod nation_sea_tests;
#[cfg(test)]
mod nation_tech_tests;
#[cfg(test)]
mod nation_tests;
#[cfg(test)]
mod naval_tech_tests;
pub mod notice;
#[cfg(test)]
mod own_buildings_tests;
pub mod packing;
#[cfg(test)]
mod packing_tests;
pub mod production;
#[cfg(test)]
mod rail_tests;
pub mod rails;
pub mod reach;
pub mod region;
mod reload;
pub mod replay;
#[cfg(test)]
mod replay_tests;
mod resource;
pub mod roads;
mod scenario;
#[cfg(test)]
mod sea_haul_tests;
#[cfg(test)]
mod sea_region_tests;
pub mod settings;
#[cfg(test)]
mod settings_tests;
#[cfg(test)]
mod shore_fire_tests;
mod siege;
#[cfg(test)]
mod siege_tests;
pub mod sight;
pub mod sovereignty;
#[cfg(test)]
mod sovereignty_tests;
#[cfg(test)]
mod spread_tests;
#[cfg(test)]
mod standing_tests;
pub mod stats;
#[cfg(test)]
mod stats_tests;
#[cfg(test)]
mod super_tests;
pub mod supply;
#[cfg(test)]
mod supply_tests;
pub mod tax;
#[cfg(test)]
mod tax_tests;
pub mod tech;
pub mod telegraph;
#[cfg(test)]
mod telegraph_tests;
mod tower;
mod trade;
pub mod transport;
#[cfg(test)]
mod transport_tests;
#[cfg(test)]
mod unique_tests;
mod unit;
pub mod victory;
#[cfg(test)]
mod victory_tests;
mod waves;
pub mod worker;

use std::hash::{Hash, Hasher};

use gizmo::physics::Velocity;
use gizmo::prelude::*;

pub use building::{SimBuilding, TOWN_CENTER};

/// A finished building of `def` for `owner` at world `(x, z)` `at` if the ground is open there: for
/// tests outside the simulation.
#[cfg(test)]
pub fn spawn_building_for_tests(
    world: &mut World,
    def: &crate::data::BuildingDef,
    owner: PlayerId,
    at: Vec2,
) -> Option<Entity> {
    building::spawn(world, def, owner, Vec3::new(at.x, 0.0, at.y))
        .ok()
        .map(|(_, e)| e)
}

/// A unit of `def` of `owner`'s at `at`, as if trained there.
#[cfg(test)]
pub fn spawn_unit_for_tests(
    world: &mut World,
    def: &crate::data::UnitDef,
    owner: PlayerId,
    at: Vec2,
) -> SimId {
    unit::spawn(world, def, owner, Vec3::new(at.x, 0.0, at.y))
}
pub use age::Ages;
pub use clock::{SimClock, DT, HZ, MAX_STEPS_PER_FRAME};
pub use combat::{Combat, LastHurt, SimProjectile, Stance};
pub use command::{Command, CommandKind, CommandQueue};
pub use construction::{Construction, Refused};
pub use depot::Store;
pub use economy::{population, Population, Stock, Stocks};
pub use farm::Reseeds;
pub use haul::{ends as route_ends, Hauler};
pub use heal::mending;
pub use health::Health;
pub use ids::{SimId, SimIndex};
pub use market::Prices;
pub use modifiers::Modifiers;
pub use notice::{Notice, NoticeKind, Notices};
pub use production::{Job, ProductionQueue, Rally};
pub use rails::Rails;
pub use resource::SimResource;
pub use scenario::{
    MapChoice, MapNode, PlacedBuilding, PlacedUnit, PlayerStart, Scenario, SetupError,
    START_SPACING,
};
pub use tech::{Researched, Standing};
pub use trade::Trader;
pub use unit::{PrevPosition, SimUnit};
pub use victory::{Outcome, Victory};
pub use worker::{Task, Worker};

use crate::data::{GameData, ResourceDef};

/// A player, numbered from 0.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct PlayerId(pub u8);

/// The nation each player plays (a resource, set at setup).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Nations(pub std::collections::BTreeMap<PlayerId, String>);

/// How far around a base its buildings are looked for when keeping resource nodes clear, metres.
const BASE_CLEARING: f32 = 12.0;

/// A unit of `kind` for `owner` at world `(x, z)` `at`, set down by a test as a scenario would.
#[cfg(test)]
pub fn spawn_for_test(world: &mut World, kind: &str, owner: PlayerId, at: Vec2) -> SimId {
    let def = world
        .get_resource::<GameData>()
        .and_then(|d| d.unit(kind).cloned())
        .expect("a unit in the data");
    let id = unit::spawn(world, &def, owner, Vec3::new(at.x, 0.0, at.y));
    combat::index_units(world);
    id
}

/// A finished building of `kind` for `owner` at world `(x, z)` `at`, set down by a test as a
/// scenario's start buildings are.
#[cfg(test)]
pub fn raise_for_test(world: &mut World, kind: &str, owner: PlayerId, at: Vec2) -> SimId {
    let def = world
        .get_resource::<GameData>()
        .and_then(|d| d.buildings.get(kind).cloned())
        .expect("a building in the data");
    building::spawn(world, &def, owner, Vec3::new(at.x, 0.0, at.y))
        .expect("room for it")
        .0
}

/// Builds a match in an empty world: the data, the clock, the command queue, the map's
/// pathfinding grid, and for every player the starting stock and what the match rules give a
/// base — its buildings, the resource nodes around it, then its units.
pub fn setup(world: &mut World, mut data: GameData, scenario: &Scenario) -> Result<(), SetupError> {
    scenario.validate(&data)?;
    // The match's settings over the data's rules, before anything reads them.
    let settings = scenario
        .settings
        .clone()
        .unwrap_or_else(|| settings::MatchSettings::of(&data));
    settings.apply(&mut data);
    world.insert_resource(settings.clone());
    world.insert_resource(SimClock::default());
    world.insert_resource(CommandQueue::default());
    world.insert_resource(SimIndex::default());
    world.insert_resource(Outcome::default());
    world.insert_resource(Notices::default());
    world.insert_resource(Reseeds::default());
    world.insert_resource(Researched::default());
    world.insert_resource(Modifiers::default());
    world.insert_resource(Ages::default());
    world.insert_resource(Prices::default());
    world.insert_resource(Rails::default());
    let nav = scenario.map.nav_grid();
    world.insert_resource(reach::Areas::of(&nav));
    world.insert_resource(nav);
    world.insert_resource(scenario.map.placement_grid());
    world.insert_resource(region::Regions::of(scenario));
    world.insert_resource(sovereignty::Sovereignty::default());
    world.insert_resource(ground::field(&scenario.map));
    world.insert_resource(sight::Sight::new(
        scenario.map.size,
        scenario
            .players
            .iter()
            .map(|s| usize::from(s.player.0) + 1)
            .max()
            .unwrap_or(0),
    ));
    // In the world before anything is spawned: what spawns reads it (a building's queue, a unit's
    // speed).
    world.insert_resource(data.clone());
    world.insert_resource(Nations(
        scenario
            .players
            .iter()
            .map(|s| (s.player, s.nation.clone()))
            .collect(),
    ));
    world.insert_resource(stats::Records(
        scenario
            .players
            .iter()
            .map(|s| (s.player, stats::Record::default()))
            .collect(),
    ));
    let mut stocks = Stocks::default();
    let rules = data.rules.clone();
    for start in &scenario.players {
        let nation = data
            .nations
            .get(&start.nation)
            .expect("checked by Scenario::validate");
        stocks.0.insert(
            start.player,
            Stock::from_cost(nation::starting_stock(rules.starting_stock, nation)),
        );
        // Before anything of theirs stands: what spawns reads it (a tower's hit points).
        nation::start(world, start.player);
        age::start_in(world, start.player, settings.start_age);
        if let Some(level) = settings
            .level(&data)
            .filter(|l| settings.computers.contains(&start.player) && l.gather != 1.0)
        {
            tracing::info!(player = start.player.0, difficulty = %level.name, gather = level.gather, "a computer player gathers at its difficulty's rate");
            modifiers::apply(
                world,
                start.player,
                &crate::data::Effect::Multiply {
                    tag: modifiers::ANY_UNIT.into(),
                    stat: crate::data::Stat::GatherRate,
                    by: level.gather,
                },
            );
        }
        let start_units: Vec<&String> = rules
            .start_units
            .iter()
            .chain(&nation.starting_units)
            .collect();
        let centre = Vec3::new(start.base.x, 0.0, start.base.y);
        for kind in &rules.start_buildings {
            let def = data.buildings.get(kind).expect("checked by GameData::load");
            if let Err(blocked) = building::spawn(world, def, start.player, centre) {
                tracing::warn!(building = %kind, player = start.player.0, ?blocked, "a start building could not stand; left out");
            }
        }
        // Nodes keep clear of the base's buildings and the ring of cells around them.
        let mut reserved = {
            let grid = world
                .get_resource::<gizmo::rts::PlacementGrid>()
                .expect("inserted above");
            let mut reserved = Scenario::clearing(start.base, &grid, BASE_CLEARING);
            // And the spots the starting units line up on.
            reserved.extend(
                (0..start_units.len())
                    .map(|i| grid.cell_at(Scenario::start_position(start.base, i))),
            );
            reserved
        };
        for nodes in &rules.start_nodes {
            let def = data
                .resources
                .get(&nodes.kind)
                .expect("checked by GameData::load");
            let spots = {
                let grid = world
                    .get_resource::<gizmo::rts::PlacementGrid>()
                    .expect("inserted above");
                Scenario::node_positions(start.base, nodes, &grid, &mut reserved)
            };
            for at in spots {
                resource::spawn(world, def, at);
            }
        }
        for (i, kind) in start_units.into_iter().enumerate() {
            let def = data.unit(kind).expect("checked by GameData::load");
            unit::spawn(
                world,
                def,
                start.player,
                Scenario::start_position(start.base, i),
            );
        }
        // The fleet, each ship on water it can sail.
        let ships: Vec<_> = rules
            .start_ships
            .iter()
            .filter_map(|s| data.unit(s))
            .collect();
        let draughts: Vec<_> = ships.iter().filter_map(|u| u.water).collect();
        for (def, at) in ships
            .iter()
            .zip(scenario.fleet_positions(start.base, &draughts))
        {
            unit::spawn(world, def, start.player, at);
        }
    }
    // The buildings the scenario puts on the map beyond the bases', finished (checked by
    // `Scenario::validate`); one whose ground is taken is left out.
    for placed in &scenario.buildings {
        let def = data
            .buildings
            .get(&placed.kind)
            .expect("checked by Scenario::validate");
        match building::spawn(
            world,
            def,
            placed.player,
            Vec3::new(placed.at.x, 0.0, placed.at.y),
        ) {
            Ok((_, entity)) => construction::stands(world, entity),
            Err(blocked) => {
                tracing::warn!(building = %placed.kind, player = placed.player.0, ?blocked, "a scenario's building could not stand; left out")
            }
        }
    }
    // The water's nodes (fish): in the sea, on a map that has one, and in a river.
    for nodes in &rules.sea_nodes {
        let def = data
            .resources
            .get(&nodes.kind)
            .expect("checked by GameData::load");
        let draught = def.water.expect("checked by GameData::load");
        for at in scenario
            .sea_positions(nodes, draught)
            .into_iter()
            .chain(scenario.river_positions(nodes, draught))
        {
            resource::spawn(world, def, at);
        }
    }
    // What the map itself lays: a generated map's forests, game and rich mines. A node whose cell
    // a base has taken is left out.
    for node in &scenario.nodes {
        let Some(def) = data.resources.get(&node.kind) else {
            tracing::warn!(kind = %node.kind, "a map's node is of a kind not in resources.ron; left out");
            continue;
        };
        let at = Vec3::new(node.at.x, 0.0, node.at.y);
        let free = {
            let grid = world
                .get_resource::<gizmo::rts::PlacementGrid>()
                .expect("inserted above");
            let (x, z) = grid.cell_at(at);
            grid.is_free(gizmo::rts::CellRect {
                x,
                z,
                width: 1,
                depth: 1,
            })
        };
        if !free {
            continue;
        }
        match node.amount {
            Some(amount) => resource::spawn(
                world,
                &ResourceDef {
                    amount,
                    ..def.clone()
                },
                at,
            ),
            None => resource::spawn(world, def, at),
        };
    }
    // The units the scenario puts on the map beyond the bases' (checked by `Scenario::validate`); a
    // wagon on its owner's rails, the piece nearest where it was put, or left out without any.
    for placed in &scenario.units {
        let def = data
            .unit(&placed.kind)
            .expect("checked by Scenario::validate");
        let rail = def
            .rails
            .then(|| rails::nearest(world, placed.player, placed.at));
        if rail == Some(None) {
            tracing::warn!(unit = %placed.kind, player = placed.player.0, "a scenario's wagon has no rails of its owner's to run on; left out");
            continue;
        }
        let id = unit::spawn(
            world,
            def,
            placed.player,
            Vec3::new(placed.at.x, 0.0, placed.at.y),
        );
        if let (Some(Some(cell)), Some(e)) = (
            rail,
            world.get_resource::<SimIndex>().and_then(|i| i.entity(id)),
        ) {
            rails::put_on(world, placed.player, e, cell);
        }
    }
    world.insert_resource(stocks);
    Ok(())
}

/// Puts new game data in place between two steps, and gives existing units their new stats.
///
/// A development tool for tuning balance while playing (the data files reloaded, see
/// `app::DataFiles`). It bypasses the command queue, so a replay does not record it: never call it
/// in a multiplayer match or a recorded one. A unit whose kind has left the data keeps its stats.
pub fn replace_data(world: &mut World, mut data: GameData) {
    // The match's settings stay over the new rules.
    if let Some(settings) = world.get_resource::<settings::MatchSettings>() {
        settings.apply(&mut data);
    }
    let old = world.remove_resource::<GameData>();
    world.insert_resource(data);
    let done = reload::refresh(world, old.as_ref());
    if done.orphaned > 0 {
        tracing::warn!(
            orphaned = done.orphaned,
            "units whose kind is no longer in units.ron keep their old stats"
        );
    }
    tracing::info!(
        units = done.units,
        nodes = done.nodes,
        step = world.get_resource::<SimClock>().map_or(0, |c| c.step),
        "game data replaced"
    );
}

/// One step.
pub fn step(world: &mut World) {
    // Where everything stood before this step moves it: the views blend from here.
    for (mut prev, t) in world
        .query_mut::<(&mut PrevPosition, &Transform)>()
        .iter_mut()
    {
        prev.0 = t.position;
    }
    let now = world
        .get_resource::<SimClock>()
        .map_or(0, |clock| clock.step);
    replay::before_step(world, now);
    reach::step(world);
    let due = world
        .get_resource_mut::<CommandQueue>()
        .map(|mut queue| queue.take_due(now))
        .unwrap_or_default();
    for command in &due {
        command::apply(world, command);
    }

    // Which drop-offs write to the main stock, and which roads join to a town center, this step.
    roads::index(world);
    region::link(world);
    modifiers::linked_speeds(world);
    supply::step(world);
    worker::step(world);
    packing::step(world);
    construction::step(world);
    production::step(world);
    factory::step(world);
    market::step(world);
    trade::step(world);
    haul::step(world);
    waves::step(world);
    garrison::step(world);
    transport::step(world);
    combat::step(world);
    heal::step(world);
    siege::step(world);
    victory::step(world);
    capture::step(world);
    sovereignty::step(world);
    tax::step(world);
    animal::step(world);
    movement(world);
    // Wagons run on their rails, not as agents: put where the rail traffic has them.
    rails::step(world);
    // Who sees what, where everything now stands.
    sight::step(world);
    cover::step(world);

    if let Some(mut clock) = world.get_resource_mut::<SimClock>() {
        clock.step += 1;
    }
    replay::after_step(world, &due);
}

/// Pathfinding steers (writes `Velocity`); the step integrates. No physics body is involved: units
/// are agents on the ground plane.
fn movement(world: &mut World) {
    gizmo::ai::system::ai_frame(world, DT);
    for (mut t, v, _) in world
        .query_mut::<(&mut Transform, &Velocity, &SimUnit)>()
        .iter_mut()
    {
        t.position += Vec3::new(v.linear.x, 0.0, v.linear.z) * DT;
    }
}

/// A hash of the simulation's state, for comparing two runs bit for bit: the step, every player's
/// stock, and every object — units (owner, kind, position, what a worker carries and does),
/// resource nodes (what is left; an animal, where it is and how it lives), buildings (owner, kind,
/// hit points, construction, production), units' hit points and combat, arrows in flight. FNV-1a,
/// so the value is the same in every build and can be written into a replay.
pub fn state_hash(world: &World) -> u64 {
    let mut h = Fnv1a::default();
    world
        .get_resource::<SimClock>()
        .map_or(0, |c| c.step)
        .hash(&mut h);
    if let Some(stocks) = world.get_resource::<Stocks>() {
        for (player, stock) in &stocks.0 {
            player.hash(&mut h);
            stock.hash(&mut h);
        }
    }
    if let Some(reseeds) = world.get_resource::<Reseeds>() {
        reseeds.hash(&mut h);
    }
    if let Some(researched) = world.get_resource::<Researched>() {
        researched.hash(&mut h);
    }
    if let Some(modifiers) = world.get_resource::<Modifiers>() {
        modifiers.hash_into(&mut h);
    }
    if let Some(ages) = world.get_resource::<Ages>() {
        ages.hash(&mut h);
    }
    if let Some(settings) = world.get_resource::<settings::MatchSettings>() {
        settings.hash(&mut h);
    }
    if let Some(prices) = world.get_resource::<Prices>() {
        prices.hash(&mut h);
    }
    ground::hash_into(world, &mut h);
    if let Some(sight) = world.get_resource::<sight::Sight>() {
        sight.hash_into(&mut h);
    }
    if let Some(regions) = world.get_resource::<region::Regions>() {
        regions.hash_into(&mut h);
    }
    if let Some(points) = world.get_resource::<sovereignty::Sovereignty>() {
        points.hash_into(&mut h);
    }
    if let Some(outcome) = world.get_resource::<Outcome>() {
        outcome.hash_into(&mut h);
    }
    let Some(index) = world.get_resource::<SimIndex>() else {
        return h.finish();
    };
    let units = world.query::<(&SimUnit, &Transform)>();
    let workers = world.query::<&Worker>();
    let health = world.query::<&Health>();
    let sites = world.query::<&Construction>();
    let queues = world.query::<&ProductionQueue>();
    let nodes = world.query::<&SimResource>();
    let animals = world.query::<&animal::Animal>();
    let places = world.query::<&Transform>();
    let buildings = world.query::<&SimBuilding>();
    let fighters = world.query::<&Combat>();
    let arrows = world.query::<(&SimProjectile, &Transform)>();
    let volleys = world.query::<&tower::Volley>();
    let traders = world.query::<&Trader>();
    let haulers = world.query::<&Hauler>();
    let stores = world.query::<&Store>();
    let outputs = world.query::<&factory::Output>();
    let garrisons = world.query::<&garrison::Garrison>();
    let entering = world.query::<&garrison::Entering>();
    let boarding = world.query::<&transport::Boarding>();
    let landing = world.query::<&transport::Landing>();
    let deployed = world.query::<&siege::Deploy>();
    let packing = world.query::<&packing::Packing>();
    let packed = world.query::<&packing::Packed>();
    let setting_up = world.query::<&packing::SettingUp>();
    let out_of_supply = world.query::<&supply::OutOfSupply>();
    for (id, entity) in index.iter() {
        id.hash(&mut h);
        if let Some((unit, t)) = units.get(entity) {
            unit.owner.hash(&mut h);
            unit.kind.hash(&mut h);
            for c in t.position.to_array() {
                c.to_bits().hash(&mut h);
            }
            if let Some(g) = workers.get(entity) {
                g.carrying.map(|(r, m)| (r as u8, m)).hash(&mut h);
                format!("{:?}", g.task).hash(&mut h);
            }
            health.get(entity).map(|hp| hp.hp.to_bits()).hash(&mut h);
            if let Some(c) = fighters.get(entity) {
                format!("{:?}", c).hash(&mut h);
            }
            traders.get(entity).copied().hash(&mut h);
            haulers.get(entity).copied().hash(&mut h);
            entering.get(entity).copied().hash(&mut h);
            boarding.get(entity).copied().hash(&mut h);
            if let Some(l) = landing.get(entity) {
                l.hash_into(&mut h);
            }
            // A ship's hold.
            if let Some(g) = garrisons.get(entity) {
                g.hash_into(&mut h);
            }
            if let Some(d) = deployed.get(entity) {
                d.hash_into(&mut h);
            }
            if let Some(p) = packed.get(entity) {
                p.building.hash(&mut h);
                p.to.map(|to| (to.x.to_bits(), to.y.to_bits())).hash(&mut h);
            }
            out_of_supply.get(entity).copied().hash(&mut h);
        }
        if let Some((p, t)) = arrows.get(entity) {
            (
                p.target,
                p.damage.to_bits(),
                p.aim.map(|a| (a.x.to_bits(), a.z.to_bits())),
            )
                .hash(&mut h);
            for c in t.position.to_array() {
                c.to_bits().hash(&mut h);
            }
        }
        if let Some(node) = nodes.get(entity) {
            node.remaining.hash(&mut h);
            // An animal walks: where it stands, and how it lives.
            if let Some(a) = animals.get(entity) {
                if let Some(t) = places.get(entity) {
                    for c in t.position.to_array() {
                        c.to_bits().hash(&mut h);
                    }
                }
                a.hash_into(&mut h);
            }
        }
        if let Some(b) = buildings.get(entity) {
            b.owner.hash(&mut h);
            b.kind.hash(&mut h);
            health.get(entity).map(|hp| hp.hp.to_bits()).hash(&mut h);
            sites.get(entity).copied().hash(&mut h);
            volleys.get(entity).copied().hash(&mut h);
            packing.get(entity).copied().hash(&mut h);
            setting_up.get(entity).is_some().hash(&mut h);
            stores.get(entity).copied().hash(&mut h);
            outputs.get(entity).copied().hash(&mut h);
            if let Some(g) = garrisons.get(entity) {
                g.hash_into(&mut h);
            }
            if let Some(q) = queues.get(entity) {
                format!("{:?}", q).hash(&mut h);
            }
        }
    }
    h.finish()
}

/// 64-bit FNV-1a: tiny, and unlike `DefaultHasher` fixed across Rust versions.
struct Fnv1a(u64);

impl Default for Fnv1a {
    fn default() -> Self {
        Fnv1a(0xcbf2_9ce4_8422_2325)
    }
}

impl Hasher for Fnv1a {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A started test duel from the repository's data.
    fn duel() -> World {
        let mut data = GameData::load(&crate::data::default_dir())
            .expect("repository data loads")
            .as_documented();
        // No region tax: what these tests count in the stock is what was paid and carried home.
        data.rules.regions.tax = 0.0;
        let mut world = World::new();
        setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
        world
    }

    fn unit_of(world: &World, player: PlayerId, kind: &str) -> (SimId, Entity) {
        let index = world.get_resource::<SimIndex>().unwrap();
        let units = world.query::<&SimUnit>();
        let found = index
            .iter()
            .find(|(_, e)| {
                units
                    .get(*e)
                    .is_some_and(|u| u.owner == player && u.kind == kind)
            })
            .unwrap();
        found
    }

    #[test]
    fn a_unit_walks_at_its_speed_across_open_ground() {
        let mut world = duel();
        // The scout stands in the front row with nobody ahead of it.
        let (id, entity) = unit_of(&world, PlayerId(0), "scout");
        let speed = world.get_resource::<GameData>().unwrap().units["scout"].speed;
        let from = world.query::<&Transform>().get(entity).unwrap().position;
        // 30 m toward the map's centre: open ground, the start's nodes lie to the sides.
        let to = Vec2::new(from.x, from.z) + Scenario::facing(Vec2::new(from.x, from.z)) * 30.0;
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Move {
                    units: vec![id],
                    to,
                },
            });
        for _ in 0..(5 * HZ) {
            step(&mut world);
        }
        let walked = world
            .query::<&Transform>()
            .get(entity)
            .unwrap()
            .position
            .distance(from);
        // Its speed for 5 s, less about a second the engine's agents take to reach full speed.
        assert!(
            walked > speed * 4.0,
            "walked {walked} m in 5 s at {speed} m/s"
        );
    }

    fn town_center(world: &World, player: PlayerId) -> (SimId, Entity) {
        let index = world.get_resource::<SimIndex>().unwrap();
        let buildings = world.query::<&SimBuilding>();
        let found = index
            .iter()
            .find(|(_, e)| {
                buildings
                    .get(*e)
                    .is_some_and(|b| b.owner == player && b.kind == "town_center")
            })
            .unwrap();
        found
    }

    fn food(world: &World) -> u64 {
        world.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(crate::data::Resource::Food)
    }

    #[test]
    fn repeat_mode_trains_again_whenever_the_stock_pays() {
        let mut world = duel();
        let (tc, entity) = town_center(&world, PlayerId(0));
        {
            let mut queue = world.get_resource_mut::<CommandQueue>().unwrap();
            queue.push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Train {
                    building: tc,
                    unit: "villager".into(),
                },
            });
            queue.push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Repeat {
                    building: tc,
                    on: true,
                },
            });
        }
        step(&mut world);
        assert_eq!(food(&world), 150, "the first villager is paid when queued");
        // Its 25 s: out it comes, and the next is queued and paid at once.
        for _ in 0..(25 * HZ + 2) {
            step(&mut world);
        }
        let queued = world
            .query::<&ProductionQueue>()
            .get(entity)
            .unwrap()
            .items
            .len();
        assert_eq!((queued, food(&world)), (1, 100));
        // With no food the queue runs empty and waits; food comes, and it trains again.
        world
            .get_resource_mut::<Stocks>()
            .unwrap()
            .0
            .get_mut(&PlayerId(0))
            .unwrap()
            .food = 0;
        for _ in 0..(25 * HZ + 2) {
            step(&mut world);
        }
        assert!(
            world
                .query::<&ProductionQueue>()
                .get(entity)
                .unwrap()
                .items
                .is_empty(),
            "nothing to pay with"
        );
        world
            .get_resource_mut::<Stocks>()
            .unwrap()
            .0
            .get_mut(&PlayerId(0))
            .unwrap()
            .add(crate::data::Resource::Food, 60 * economy::MICRO);
        step(&mut world);
        assert_eq!(
            world
                .query::<&ProductionQueue>()
                .get(entity)
                .unwrap()
                .items
                .len(),
            1,
            "queued again once paid for"
        );
        assert_eq!(food(&world), 10);
    }

    /// Both players' villagers to the food nearest each, and both town centers training villagers
    /// without end: a minute of this spawns units, walks a crowd and gathers.
    fn busy_economy(world: &mut World) {
        let orders: Vec<Command> = {
            let index = world.get_resource::<SimIndex>().unwrap();
            let units = world.query::<(&SimUnit, &Transform)>();
            let nodes = world.query::<(&SimResource, &Transform)>();
            let mut orders = Vec::new();
            for player in [PlayerId(0), PlayerId(1)] {
                for (id, e) in index.iter() {
                    let Some((u, t)) = units
                        .get(e)
                        .filter(|(u, _)| u.owner == player && u.kind == "villager")
                    else {
                        continue;
                    };
                    let _ = u;
                    let node = index
                        .iter()
                        .filter_map(|(n, ne)| {
                            nodes
                                .get(ne)
                                .filter(|(r, _)| r.resource == crate::data::Resource::Food)
                                .map(|(_, nt)| (n, nt.position.distance(t.position)))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
                        .map(|(n, _)| n)
                        .unwrap();
                    orders.push(Command {
                        player,
                        step: 0,
                        kind: CommandKind::Gather {
                            units: vec![id],
                            node,
                        },
                    });
                }
            }
            orders
        };
        let centers = [
            town_center(world, PlayerId(0)).0,
            town_center(world, PlayerId(1)).0,
        ];
        let mut queue = world.get_resource_mut::<CommandQueue>().unwrap();
        for c in orders {
            queue.push(c);
        }
        for (player, tc) in [PlayerId(0), PlayerId(1)].into_iter().zip(centers) {
            queue.push(Command {
                player,
                step: 0,
                kind: CommandKind::Train {
                    building: tc,
                    unit: "villager".into(),
                },
            });
            queue.push(Command {
                player,
                step: 0,
                kind: CommandKind::Repeat {
                    building: tc,
                    on: true,
                },
            });
        }
    }

    /// Two squads — six militia and four archers each — on either side of the first player's
    /// town center, ordered at each other: they go round it (routes that bend, so when one is
    /// planned changes it), arrows fly, units die. Their orders are taken at the next step.
    fn battle(world: &mut World) {
        let data = world.get_resource::<GameData>().unwrap().clone();
        let centre = {
            let (_, tc) = town_center(world, PlayerId(0));
            world.query::<&Transform>().get(tc).unwrap().position
        };
        let mut squads = [Vec::new(), Vec::new()];
        for (side, player) in [PlayerId(0), PlayerId(1)].into_iter().enumerate() {
            let x = if side == 0 { -14.0 } else { 14.0 };
            for (i, kind) in [
                "militia", "militia", "militia", "militia", "militia", "militia", "archer",
                "archer", "archer", "archer",
            ]
            .iter()
            .enumerate()
            {
                let at = centre
                    + Vec3::new(
                        x * if *kind == "archer" { 1.4 } else { 1.0 },
                        0.0,
                        -7.5 + 1.5 * i as f32,
                    );
                squads[side].push(unit::spawn(world, &data.units[*kind], player, at));
            }
        }
        let mut queue = world.get_resource_mut::<CommandQueue>().unwrap();
        for (side, player) in [PlayerId(0), PlayerId(1)].into_iter().enumerate() {
            let foe = &squads[1 - side];
            for (i, &unit) in squads[side].iter().enumerate() {
                queue.push(Command {
                    player,
                    step: 0,
                    kind: CommandKind::Attack {
                        units: vec![unit],
                        target: foe[i % foe.len()],
                    },
                });
            }
        }
    }

    /// Regression (2026-11-29): the simulation must not depend on entities that are not its own.
    /// With hit sparks — view entities spawned and despawned as a battle goes — the 10-minute
    /// match ended differently: what the server computes would differ from what a client with
    /// effects computes. Same commands, one world with short-lived strangers spawned every step:
    /// the same state, step by step.
    #[test]
    fn entities_outside_the_simulation_do_not_change_it() {
        let (mut plain, mut busy) = (duel(), duel());
        for world in [&mut plain, &mut busy] {
            busy_economy(world);
        }
        let mut strangers: std::collections::VecDeque<Entity> = std::collections::VecDeque::new();
        for n in 0..(60 * HZ) {
            // The squads come when strangers have been about a while: their entities are
            // numbered differently in the two worlds.
            if n == 5 * HZ {
                battle(&mut plain);
                battle(&mut busy);
            }
            step(&mut plain);
            for k in 0..3 {
                strangers.push_back(busy.spawn_bundle((
                    Transform::new(Vec3::new(k as f32, 0.0, n as f32)),
                    GlobalTransform::default(),
                )));
            }
            // Most go again soon (their ids are reused); one in three stays, so the ids the
            // simulation's own entities get drift ever further from the plain world's.
            while strangers.len() > 12 {
                let gone = strangers.pop_front().unwrap();
                if n % 3 != 0 {
                    if let Some(e) = busy.live(gone) {
                        busy.despawn(e);
                    }
                }
            }
            step(&mut busy);
            assert_eq!(
                state_hash(&plain),
                state_hash(&busy),
                "the two worlds part at step {n}"
            );
        }
        let soldiers = plain
            .query::<&SimUnit>()
            .iter()
            .filter(|u| u.kind != "villager" && u.kind != "scout")
            .count();
        assert!(
            soldiers < 20,
            "the battle was fought: {soldiers} of 20 soldiers stand"
        );
    }

    /// A move ordered onto a building — a right click on one's own town center, or on its roof
    /// beside the click circle — brings the units beside it, not nowhere (checked after a
    /// playtest, 2026-11-29: the engine routes to the open ground nearest a blocked target).
    #[test]
    fn a_move_onto_a_building_walks_beside_it() {
        let mut world = duel();
        let (_, tc_entity) = town_center(&world, PlayerId(0));
        let centre = world.query::<&Transform>().get(tc_entity).unwrap().position;
        let (id, entity) = unit_of(&world, PlayerId(0), "scout");
        // From 25 m out, toward the map's centre (open ground), so standing still cannot pass.
        let away = Scenario::facing(Vec2::new(centre.x, centre.z)) * 25.0;
        let start = centre + Vec3::new(away.x, 0.0, away.y);
        world
            .query_mut::<&mut Transform>()
            .get_mut(entity)
            .unwrap()
            .position = start;
        world
            .query_mut::<&mut PrevPosition>()
            .get_mut(entity)
            .unwrap()
            .0 = start;
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Move {
                    units: vec![id],
                    to: Vec2::new(centre.x, centre.z),
                },
            });
        for _ in 0..(15 * HZ) {
            step(&mut world);
        }
        let at = world.query::<&Transform>().get(entity).unwrap().position;
        let footprint = world
            .query::<&SimBuilding>()
            .get(tc_entity)
            .unwrap()
            .footprint;
        let reach = footprint.max_element() * 0.5 * std::f32::consts::SQRT_2 + 2.5;
        assert!(
            at.distance(centre) < reach,
            "the scout stopped {} m from the town center's centre",
            at.distance(centre)
        );
    }

    /// A finished `kind` building of player 0's, 14 m out from its town center (`side` turns it
    /// round the base, so two do not overlap).
    fn own_building(world: &mut World, kind: &str, side: f32) -> SimId {
        let data = world.get_resource::<GameData>().unwrap().clone();
        let centre = {
            let (_, e) = town_center(world, PlayerId(0));
            world.query::<&Transform>().get(e).unwrap().position
        };
        let ahead = Scenario::facing(Vec2::new(centre.x, centre.z));
        let dir = Vec2::new(
            ahead.x * side.cos() - ahead.y * side.sin(),
            ahead.x * side.sin() + ahead.y * side.cos(),
        );
        building::spawn(
            world,
            &data.buildings[kind],
            PlayerId(0),
            centre + Vec3::new(dir.x, 0.0, dir.y) * 14.0,
        )
        .expect("open ground")
        .0
    }

    /// A finished building of player 0's of `kind` on the first open ground round its town center,
    /// nearest first: for a large one (a castle).
    fn building_at_open(world: &mut World, kind: &str) -> (SimId, Entity) {
        let def = world.get_resource::<GameData>().unwrap().buildings[kind].clone();
        let centre = {
            let (_, e) = town_center(world, PlayerId(0));
            world.query::<&Transform>().get(e).unwrap().position
        };
        (0..48)
            .find_map(|k| {
                let (distance, turn) = (
                    16.0 + 4.0 * (k / 12) as f32,
                    k as f32 * std::f32::consts::TAU / 12.0,
                );
                building::spawn(
                    world,
                    &def,
                    PlayerId(0),
                    centre + Vec3::new(turn.cos(), 0.0, turn.sin()) * distance,
                )
                .ok()
            })
            .unwrap_or_else(|| panic!("no open ground for a {kind}"))
    }

    /// A finished building of player 0's of `kind` `distance` metres from its town center along
    /// its facing turned by `turn` radians.
    fn building_at(world: &mut World, kind: &str, distance: f32, turn: f32) -> (SimId, Entity) {
        let data = world.get_resource::<GameData>().unwrap().clone();
        let centre = {
            let (_, e) = town_center(world, PlayerId(0));
            world.query::<&Transform>().get(e).unwrap().position
        };
        let ahead = Scenario::facing(Vec2::new(centre.x, centre.z));
        let dir = Vec2::new(
            ahead.x * turn.cos() - ahead.y * turn.sin(),
            ahead.x * turn.sin() + ahead.y * turn.cos(),
        );
        building::spawn(
            world,
            &data.buildings[kind],
            PlayerId(0),
            centre + Vec3::new(dir.x, 0.0, dir.y) * distance,
        )
        .expect("open ground")
    }

    /// New data reaches what is already on the map: a tree's rate and amount, a villager's load and
    /// hit points — and a villager's speed keeps its owner's technology on top of the new one.
    #[test]
    fn reloaded_data_reaches_the_units_and_nodes_on_the_map() {
        let mut world = duel();
        tech::complete(&mut world, PlayerId(0), "wheelbarrow");
        let (_, villager) = unit_of(&world, PlayerId(0), "villager");
        let tree = world
            .query::<(Entity, &SimResource)>()
            .iter()
            .find(|(_, r)| r.kind == "tree")
            .map(|(e, _)| e)
            .unwrap();
        let held = world.query::<&SimResource>().get(tree).unwrap().remaining;
        let mut data = world.get_resource::<GameData>().unwrap().clone();
        data.resources.get_mut("tree").unwrap().rate = 0.8;
        data.resources.get_mut("tree").unwrap().amount *= 2;
        let v = data.units.get_mut("villager").unwrap();
        (v.speed, v.carry, v.hp) = (3.0, Some(20), v.hp * 2.0);
        replace_data(&mut world, data);
        let node = world.query::<&SimResource>().get(tree).unwrap().clone();
        assert_eq!(node.rate, economy::per_step(0.8), "the tree's rate");
        assert_eq!(
            node.remaining,
            held * 2,
            "what it holds keeps its share of the amount"
        );
        assert_eq!(
            world.query::<&Worker>().get(villager).unwrap().capacity,
            20 * economy::MICRO,
            "the villager's load"
        );
        let h = *world.query::<&Health>().get(villager).unwrap();
        assert_eq!((h.hp, h.max), (h.max, h.max), "full hit points stay full");
        let speed = world
            .query::<&gizmo::ai::NavAgent>()
            .get(villager)
            .unwrap()
            .max_speed;
        assert!(
            (speed - 3.0 * 1.10).abs() < 1e-4,
            "the new speed, with the wheelbarrow's 10%: {speed}"
        );
    }

    /// A road laid from the town center to a far lumber camp: each finished piece is fast ground,
    /// the camp it joins is connected — but still keeps its local store — and a road cannot be
    /// attacked.
    #[test]
    fn a_road_speeds_its_ground_and_connects_a_far_camp() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let (_, tc_entity) = town_center(&world, PlayerId(0));
        let tc_at = world.query::<&Transform>().get(tc_entity).unwrap().position;
        // A camp 40 m along +x (far beyond 30 m), on open ground at the town center's latitude.
        let ahead = Scenario::facing(Vec2::new(tc_at.x, tc_at.z));
        let along = if ahead.x >= 0.0 { 1.0 } else { -1.0 };
        let camp_at = tc_at + Vec3::new(along * 40.0, 0.0, 0.0);
        let (_, camp) = building::spawn(
            &mut world,
            &data.buildings["lumber_camp"],
            PlayerId(0),
            camp_at,
        )
        .expect("open ground");
        step(&mut world);
        assert!(!depot::is_main(&world, camp), "40 m out: a local store");
        // A track along z = the town center's, from its edge (5 m) to the camp's (3 m short).
        let grid = world
            .get_resource::<gizmo::rts::PlacementGrid>()
            .unwrap()
            .clone();
        let (from, to) = (
            grid.cell_at(tc_at + Vec3::new(along * 6.0, 0.0, 0.0)),
            grid.cell_at(camp_at - Vec3::new(along * 4.0, 0.0, 0.0)),
        );
        let cells = grid.route(from, to, 100).expect("open ground between");
        let mut pieces = Vec::new();
        for c in &cells {
            let at = grid.centre_of(gizmo::rts::CellRect {
                x: c.0,
                z: c.1,
                width: 1,
                depth: 1,
            });
            pieces.push(
                building::spawn(&mut world, &data.buildings["track"], PlayerId(0), at)
                    .expect("free")
                    .1,
            );
        }
        // Spawned whole, as a finished piece: paved as its builders' last stroke would.
        for &p in &pieces {
            roads::pave(&mut world, p);
        }
        let nav = world.get_resource::<gizmo::ai::NavGrid>().unwrap();
        let mid = world
            .query::<&Transform>()
            .get(pieces[pieces.len() / 2])
            .unwrap()
            .position;
        assert_eq!(
            nav.speed_at_world(mid),
            data.buildings["track"].ground_speed.unwrap(),
            "fast ground"
        );
        drop(nav);
        step(&mut world);
        assert!(
            depot::is_connected(&world, camp),
            "the road joins it to the town center"
        );
        assert!(
            !depot::is_main(&world, camp),
            "and it still keeps its own store: carts haul it"
        );
        let piece = world.query::<&SimBuilding>().get(pieces[0]).unwrap().id;
        let raider = unit::spawn(
            &mut world,
            &data.units["militia"],
            PlayerId(1),
            mid + Vec3::new(0.0, 0.0, 3.0),
        );
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(1),
                step: 0,
                kind: CommandKind::Attack {
                    units: vec![raider],
                    target: piece,
                },
            });
        for _ in 0..(5 * HZ) {
            step(&mut world);
        }
        assert!(
            world.live(pieces[0]).is_some(),
            "a road cannot be destroyed"
        );
        assert_eq!(
            world.query::<&Health>().get(pieces[0]).unwrap().hp,
            data.buildings["track"].hp,
            "nor struck"
        );
    }

    /// Wood brought to a lumber camp near the town center is in the main stock at once; brought to
    /// one far out it stays in the camp's store, counted but not spendable.
    #[test]
    fn far_drop_offs_keep_a_local_store() {
        let mut world = duel();
        let (_, near) = building_at(&mut world, "lumber_camp", 16.0, 0.0);
        let (_, far) = building_at(&mut world, "lumber_camp", 50.0, 0.0);
        let wood = |w: &World| {
            w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(crate::data::Resource::Wood)
        };
        let before = wood(&world);
        assert!(depot::deliver(
            &mut world,
            PlayerId(0),
            near,
            crate::data::Resource::Wood,
            10 * economy::MICRO
        ));
        assert_eq!(wood(&world), before + 10, "near: the main stock");
        assert!(depot::deliver(
            &mut world,
            PlayerId(0),
            far,
            crate::data::Resource::Wood,
            10 * economy::MICRO
        ));
        assert_eq!(wood(&world), before + 10, "far: not the main stock");
        assert_eq!(
            world.query::<&Store>().get(far).map(|s| s.total()),
            Some(10),
            "but the camp's"
        );
    }

    /// A granary holds 600; a load that would pass that waits. An ox cart routed from it hauls what
    /// it holds home, 60 a trip.
    #[test]
    fn a_granary_fills_and_an_ox_cart_hauls_it_home() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let (granary, entity) = building_at(&mut world, "granary", 45.0, 0.6);
        for _ in 0..60 {
            assert!(depot::deliver(
                &mut world,
                PlayerId(0),
                entity,
                crate::data::Resource::Gold,
                10 * economy::MICRO
            ));
        }
        assert!(
            !depot::deliver(
                &mut world,
                PlayerId(0),
                entity,
                crate::data::Resource::Gold,
                10 * economy::MICRO
            ),
            "600 and full"
        );
        let at = world.query::<&Transform>().get(entity).unwrap().position;
        let cart = unit::spawn(
            &mut world,
            &data.units["ox_cart"],
            PlayerId(0),
            at + Vec3::new(0.0, 0.0, 5.0),
        );
        let gold = |w: &World| {
            w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(crate::data::Resource::Gold)
        };
        let before = gold(&world);
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Haul {
                    units: vec![cart],
                    from: granary,
                    to: None,
                },
            });
        for _ in 0..(90 * HZ) {
            step(&mut world);
        }
        let got = gold(&world) - before;
        assert!(got >= 60 && got % 60 == 0, "whole loads of 60 home: {got}");
        let cart_entity = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(cart)
            .unwrap();
        let on_board = world
            .query::<&Hauler>()
            .get(cart_entity)
            .unwrap()
            .load
            .map_or(0, |(_, n)| n / economy::MICRO);
        assert_eq!(
            world.query::<&Store>().get(entity).unwrap().total() + on_board + got,
            600,
            "what left the granary came home, or is on its way"
        );
        assert_eq!(
            world.get_resource::<stats::Records>().unwrap().0[&PlayerId(0)].hauled / economy::MICRO,
            got,
            "and the match's record counts what came home"
        );
    }

    /// A store destroyed is plundered: half of what it held goes to whoever struck it last.
    #[test]
    fn a_destroyed_store_is_plundered() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let (_, camp) = building_at(&mut world, "lumber_camp", 50.0, 0.0);
        assert!(depot::deliver(
            &mut world,
            PlayerId(0),
            camp,
            crate::data::Resource::Wood,
            100 * economy::MICRO
        ));
        let at = world.query::<&Transform>().get(camp).unwrap().position;
        let raider = unit::spawn(
            &mut world,
            &data.units["militia"],
            PlayerId(1),
            at + Vec3::new(5.0, 0.0, 0.0),
        );
        let wood = |w: &World| {
            w.get_resource::<Stocks>().unwrap().0[&PlayerId(1)].whole(crate::data::Resource::Wood)
        };
        let before = wood(&world);
        world.query_mut::<&mut Health>().get_mut(camp).unwrap().hp = 1.0;
        let target = world.query::<&SimBuilding>().get(camp).unwrap().id;
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(1),
                step: 0,
                kind: CommandKind::Attack {
                    units: vec![raider],
                    target,
                },
            });
        for _ in 0..(10 * HZ) {
            step(&mut world);
        }
        assert!(world.live(camp).is_none(), "destroyed");
        assert_eq!(wood(&world) - before, 50, "half of the 100 it held");
    }

    /// Buying a lot of food costs its price and raises it 3%; selling wood lowers wood's; both
    /// drift back to balance within the recovery time.
    #[test]
    fn the_market_moves_its_prices_and_they_drift_back() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let rules = data.rules.market;
        let market = own_building(&mut world, "market", 0.0);
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            PlayerId(0),
            Stock::from_cost(crate::data::Cost {
                food: 0,
                wood: 500,
                gold: 500,
            }),
        );
        let stock = |w: &World| w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)];
        let order = |w: &mut World, kind| {
            w.get_resource_mut::<CommandQueue>().unwrap().push(Command {
                player: PlayerId(0),
                step: 0,
                kind,
            })
        };
        use crate::data::Resource::{Food, Gold, Wood};
        order(
            &mut world,
            CommandKind::Barter {
                market,
                resource: Food,
                buy: true,
            },
        );
        order(
            &mut world,
            CommandKind::Barter {
                market,
                resource: Wood,
                buy: false,
            },
        );
        step(&mut world);
        let s = stock(&world);
        assert_eq!(s.whole(Food), u64::from(rules.lot));
        assert_eq!(s.whole(Wood), 500 - u64::from(rules.lot));
        assert_eq!(
            s.whole(Gold),
            500,
            "paid 100 for food, got 100 for wood, both at balance"
        );
        let price = |w: &World, r| {
            w.get_resource::<Prices>()
                .unwrap()
                .gold(&rules, PlayerId(0), r)
        };
        assert_eq!(price(&world, Food), 103, "bought: dearer");
        assert_eq!(price(&world, Wood), 97, "sold: cheaper");
        for _ in 0..((rules.recovery as u64 + 1) * u64::from(HZ)) {
            step(&mut world);
        }
        assert_eq!(
            (price(&world, Food), price(&world, Wood)),
            (100, 100),
            "back to balance"
        );
    }

    /// A caravan sent between two of its owner's markets walks there and back, and each time it is
    /// home its owner gets gold for the distance.
    #[test]
    fn a_caravan_brings_gold_home_for_the_distance() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let home = own_building(&mut world, "market", 0.0);
        let away = own_building(&mut world, "market", -1.2);
        let at = |w: &World, id: SimId| {
            w.query::<&Transform>()
                .get(w.get_resource::<SimIndex>().unwrap().entity(id).unwrap())
                .unwrap()
                .position
        };
        let distance = at(&world, home).distance(at(&world, away));
        let start = at(&world, home) + Vec3::new(0.0, 0.0, -5.5);
        let caravan = unit::spawn(&mut world, &data.units["caravan"], PlayerId(0), start);
        let gold = |w: &World| {
            w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(crate::data::Resource::Gold)
        };
        let before = gold(&world);
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Trade {
                    units: vec![caravan],
                    market: away,
                },
            });
        // Paid once a trip: the first payment is one trip's, and it keeps going for a second.
        let per_trip = f64::from(distance) * f64::from(data.rules.market.gold_per_metre);
        let mut payments = Vec::new();
        let mut last = before;
        for _ in 0..(60 * HZ) {
            step(&mut world);
            let now = gold(&world);
            if now != last {
                payments.push(now - last);
                last = now;
            }
        }
        assert!(payments.len() >= 2, "it keeps trading: {payments:?}");
        // Gold is kept in millionths; the shown whole gold of one trip is its floor or ceiling.
        assert!(
            payments.iter().all(|&p| (p as f64 - per_trip).abs() <= 1.0),
            "{distance:.1} m a trip: {payments:?}, expected about {per_trip:.1}"
        );
    }

    /// Upgrading the spear line turns the militia in the field into spearmen at once — a wounded
    /// one keeps its share of hit points — and the barracks trains spearmen from then on, a
    /// militia already queued coming out a spearman.
    #[test]
    fn an_upgraded_line_changes_the_field_and_the_barracks() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let barracks = own_building(&mut world, "barracks", 0.0);
        let soldier = unit::spawn(
            &mut world,
            &data.units["militia"],
            PlayerId(0),
            Vec3::new(1.0, 0.0, 1.0),
        );
        let entity = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(soldier)
            .unwrap();
        world.query_mut::<&mut Health>().get_mut(entity).unwrap().hp =
            data.units["militia"].hp / 2.0;
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            PlayerId(0),
            Stock::from_cost(crate::data::Cost {
                food: 1000,
                wood: 1000,
                gold: 1000,
            }),
        );
        // The spear line opens in the Kingdom Age.
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), crate::data::Age::Kingdom);
        let order = |w: &mut World, kind| {
            w.get_resource_mut::<CommandQueue>().unwrap().push(Command {
                player: PlayerId(0),
                step: 0,
                kind,
            })
        };
        order(
            &mut world,
            CommandKind::Train {
                building: barracks,
                unit: "militia".into(),
            },
        );
        step(&mut world);
        tech::complete(&mut world, PlayerId(0), "spearman_line");
        let u = world.query::<&SimUnit>().get(entity).unwrap().kind.clone();
        let h = *world.query::<&Health>().get(entity).unwrap();
        assert_eq!(u, "spearman");
        assert_eq!(
            (h.max, h.hp),
            (data.units["spearman"].hp, data.units["spearman"].hp / 2.0),
            "half, as before"
        );
        for _ in 0..((data.units["militia"].train_time.unwrap() as u64 + 2) * u64::from(HZ)) {
            step(&mut world);
        }
        let spearmen = world
            .query::<&SimUnit>()
            .iter()
            .filter(|u| u.owner == PlayerId(0) && u.kind == "spearman")
            .count();
        assert_eq!(spearmen, 2, "the queued militia came out a spearman");
        order(
            &mut world,
            CommandKind::Train {
                building: barracks,
                unit: "militia".into(),
            },
        );
        order(
            &mut world,
            CommandKind::Train {
                building: barracks,
                unit: "spearman".into(),
            },
        );
        step(&mut world);
        let queued: Vec<String> = world
            .query::<&ProductionQueue>()
            .get(
                world
                    .get_resource::<SimIndex>()
                    .unwrap()
                    .entity(barracks)
                    .unwrap(),
            )
            .unwrap()
            .items
            .iter()
            .map(|j| j.id().to_string())
            .collect();
        assert_eq!(queued, ["spearman"], "militia no longer, spearmen now");
    }

    /// The Sovereignty Age's tier: each line's fourth unit is the third's about a quarter better,
    /// and with the spear line's three upgrades the barracks trains halberdiers where it trained
    /// militia, the pikemen in the field becoming halberdiers too.
    #[test]
    fn the_fourth_tier_crowns_each_line() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        for (below, top) in [
            ("pikeman", "halberdier"),
            ("long_swordsman", "guard"),
            ("crossbowman", "heavy_crossbowman"),
            ("cavalry_company", "elite_light_cavalry"),
            ("heavy_cavalry", "armoured_cavalry"),
        ] {
            let (b, t) = (&data.units[below], &data.units[top]);
            let line = data.techs.values().find(|x| x.effects.iter().any(|e| matches!(e, crate::data::Effect::Convert { from, to } if from == below && to == top)));
            let line = line.unwrap_or_else(|| panic!("no line from {below} to {top}"));
            assert_eq!(
                (line.age, line.cost.food, line.cost.gold),
                (crate::data::Age::Sovereignty, 400, 300),
                "{top}"
            );
            assert_eq!(t.hp, (b.hp * 1.25).round(), "{top}'s hit points");
            let (bd, td) = (
                b.attack.as_ref().unwrap().damage,
                t.attack.as_ref().unwrap().damage,
            );
            assert_eq!(td, (bd * 1.25).round(), "{top}'s attack");
        }
        let barracks = own_building(&mut world, "barracks", 0.0);
        let pike = unit::spawn(
            &mut world,
            &data.units["pikeman"],
            PlayerId(0),
            Vec3::new(1.0, 0.0, 1.0),
        );
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            PlayerId(0),
            Stock::from_cost(crate::data::Cost {
                food: 1000,
                wood: 1000,
                gold: 1000,
            }),
        );
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), crate::data::Age::Sovereignty);
        for line in ["spearman_line", "pikeman_line", "halberdier_line"] {
            tech::complete(&mut world, PlayerId(0), line);
        }
        let entity = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(pike)
            .unwrap();
        assert_eq!(
            world.query::<&SimUnit>().get(entity).unwrap().kind,
            "halberdier"
        );
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Train {
                    building: barracks,
                    unit: "halberdier".into(),
                },
            });
        for _ in 0..((data.units["halberdier"].train_time.unwrap() as u64 + 2) * u64::from(HZ)) {
            step(&mut world);
        }
        let halberdiers = world
            .query::<&SimUnit>()
            .iter()
            .filter(|u| u.owner == PlayerId(0) && u.kind == "halberdier")
            .count();
        assert_eq!(halberdiers, 2, "one in the field, one trained");
    }

    /// The blacksmith's technologies reach the battle: Iron Casting makes a militia strike one
    /// harder, the rival's Scale Armour takes one off; Fletching lengthens an archer's reach.
    #[test]
    fn blacksmith_technologies_change_the_blows() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let theirs = unit::spawn(
            &mut world,
            &data.units["militia"],
            PlayerId(1),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let target = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(theirs)
            .unwrap();
        let blow = |w: &World| {
            combat::damage(
                w,
                &combat::attack_of(w, PlayerId(0), &data.units["militia"]).unwrap(),
                &[],
                target,
            )
        };
        let base = blow(&world);
        tech::complete(&mut world, PlayerId(0), "iron_casting");
        assert_eq!(blow(&world), base + 1.0, "Iron Casting");
        tech::complete(&mut world, PlayerId(1), "scale_armor");
        assert_eq!(blow(&world), base, "the rival's Scale Armour");
        let range = |w: &World| {
            combat::attack_of(w, PlayerId(0), &data.units["archer"])
                .unwrap()
                .range
        };
        let before = range(&world);
        tech::complete(&mut world, PlayerId(0), "fletching");
        assert_eq!(range(&world), before + 1.0, "Fletching");
    }

    /// A standard bearer's banner gives friendly units within 8 m one more armour: a militia's
    /// blow lands for one less on its neighbour, and for its full weight on one farther off.
    #[test]
    fn a_standard_bearer_shields_those_around_it() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let at = Vec3::new(0.0, 0.0, 0.0);
        let near = unit::spawn(&mut world, &data.units["militia"], PlayerId(0), at);
        let far = unit::spawn(
            &mut world,
            &data.units["militia"],
            PlayerId(0),
            at + Vec3::new(20.0, 0.0, 0.0),
        );
        unit::spawn(
            &mut world,
            &data.units["standard_bearer"],
            PlayerId(0),
            at + Vec3::new(3.0, 0.0, 0.0),
        );
        combat::index_units(&mut world);
        let attack = data.units["militia"].attack.clone().unwrap();
        let entity =
            |w: &World, id: SimId| w.get_resource::<SimIndex>().unwrap().entity(id).unwrap();
        let full = (attack.damage - data.units["militia"].armor.melee).max(1.0);
        assert_eq!(
            combat::damage(&world, &attack, &[], entity(&world, far)),
            full,
            "out of the banner's reach"
        );
        assert_eq!(
            combat::damage(&world, &attack, &[], entity(&world, near)),
            (full - 1.0).max(1.0),
            "one more armour under it"
        );
    }

    /// A priest standing by heals a hurt militia a hit point a second, up to its full hit points;
    /// a ram beside it, a siege engine, it does not heal.
    #[test]
    fn a_priest_heals_the_hurt_beside_it_but_not_a_ram() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let at = Vec3::new(0.0, 0.0, 0.0);
        let entity =
            |w: &World, id: SimId| w.get_resource::<SimIndex>().unwrap().entity(id).unwrap();
        unit::spawn(&mut world, &data.units["priest"], PlayerId(0), at);
        let militia = unit::spawn(
            &mut world,
            &data.units["militia"],
            PlayerId(0),
            at + Vec3::new(4.0, 0.0, 0.0),
        );
        let ram = unit::spawn(
            &mut world,
            &data.units["ram"],
            PlayerId(0),
            at + Vec3::new(-4.0, 0.0, 0.0),
        );
        let rival = unit::spawn(
            &mut world,
            &data.units["militia"],
            PlayerId(1),
            at + Vec3::new(0.0, 0.0, 6.0),
        );
        for id in [militia, ram, rival] {
            let e = entity(&world, id);
            combat::set_stance(&mut world, e, Stance::Passive);
            world.query_mut::<&mut Health>().get_mut(e).unwrap().hp = 10.0;
        }
        for _ in 0..(5 * HZ) {
            step(&mut world);
        }
        let hp = |w: &World, id: SimId| w.query::<&Health>().get(entity(w, id)).unwrap().hp;
        let rate = data.units["priest"].heal.as_ref().unwrap().rate;
        assert!(
            (hp(&world, militia) - (10.0 + 5.0 * rate)).abs() < 1e-3,
            "{}",
            hp(&world, militia)
        );
        assert_eq!(hp(&world, ram), 10.0, "a siege engine is not healed");
        assert_eq!(hp(&world, rival), 10.0, "nor another player's unit");
        for _ in 0..(60 * HZ) {
            step(&mut world);
        }
        assert_eq!(
            hp(&world, militia),
            data.units["militia"].hp,
            "up to its full hit points"
        );
    }

    /// The Empire Age's buildings train its units: the stable heavy cavalry, the temple priests,
    /// the siege workshop rams and mangonels; the foundry its cannon in the Sovereignty Age.
    #[test]
    fn the_empire_ages_buildings_train_its_units() {
        let mut world = duel();
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            PlayerId(0),
            Stock::from_cost(crate::data::Cost {
                food: 5000,
                wood: 5000,
                gold: 5000,
            }),
        );
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), crate::data::Age::Empire);
        for (building, unit) in [
            ("stable", "heavy_cavalry"),
            ("temple", "priest"),
            ("siege_workshop", "ram"),
            ("siege_workshop", "mangonel"),
            ("foundry", "cannon"),
        ] {
            let (id, _) = building_at_open(&mut world, building);
            if unit == "cannon" {
                assert!(matches!(
                    production::train(&mut world, PlayerId(0), id, unit),
                    Err(production::Refused::TooEarly)
                ));
                world
                    .get_resource_mut::<Ages>()
                    .unwrap()
                    .0
                    .insert(PlayerId(0), crate::data::Age::Sovereignty);
            }
            assert!(
                production::train(&mut world, PlayerId(0), id, unit).is_ok(),
                "the {building} trains the {unit}"
            );
        }
    }

    /// The wonder is raised only in the Sovereignty Age, at its full price: a thousand of each.
    #[test]
    fn a_wonder_waits_for_the_sovereignty_age_and_costs_a_thousand_of_each() {
        let mut world = duel();
        let rich = crate::data::Cost {
            food: 5000,
            wood: 5000,
            gold: 5000,
        };
        world
            .get_resource_mut::<Stocks>()
            .unwrap()
            .0
            .insert(PlayerId(0), Stock::from_cost(rich));
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), crate::data::Age::Empire);
        let centre = {
            let (_, e) = town_center(&world, PlayerId(0));
            world.query::<&Transform>().get(e).unwrap().position
        };
        let ahead = Scenario::facing(Vec2::new(centre.x, centre.z));
        let at = Vec2::new(centre.x, centre.z) + ahead * 26.0;
        assert!(matches!(
            construction::place(&mut world, PlayerId(0), "wonder", at),
            Err(construction::Refused::TooEarly)
        ));
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), crate::data::Age::Sovereignty);
        construction::place(&mut world, PlayerId(0), "wonder", at)
            .expect("open ground, the age and the price");
        let left = world.get_resource::<Stocks>().unwrap().0[&PlayerId(0)];
        assert_eq!(
            left,
            Stock::from_cost(crate::data::Cost {
                food: 4000,
                wood: 4000,
                gold: 4000
            })
        );
    }

    /// A wall with a gate in it: the owner's villager walks through the gate; the rival's never
    /// steps into it (it may walk round the wall's end, as it should).
    #[test]
    fn a_gate_opens_for_its_owner_only() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let centre = {
            let (_, e) = town_center(&world, PlayerId(0));
            world.query::<&Transform>().get(e).unwrap().position
        };
        let ahead = Scenario::facing(Vec2::new(centre.x, centre.z));
        let middle = Vec2::new(centre.x, centre.z) + ahead * 24.0;
        // A wall along z, 15 cells, the gate in the middle.
        for k in -7..=7 {
            let at = Vec3::new(middle.x, 0.0, middle.y + k as f32 * crate::grid::CELL_SIZE);
            let kind = if k == 0 { "wooden_gate" } else { "wooden_wall" };
            building::spawn(&mut world, &data.buildings[kind], PlayerId(0), at)
                .expect("open ground");
        }
        let side = |x: f32| Vec3::new(middle.x + x, 0.0, middle.y);
        let friend = unit::spawn(&mut world, &data.units["villager"], PlayerId(0), side(-6.0));
        let stranger = unit::spawn(
            &mut world,
            &data.units["villager"],
            PlayerId(1),
            side(-6.0) + Vec3::new(0.0, 0.0, 2.0),
        );
        for (who, id) in [(PlayerId(0), friend), (PlayerId(1), stranger)] {
            world
                .get_resource_mut::<CommandQueue>()
                .unwrap()
                .push(Command {
                    player: who,
                    step: 0,
                    kind: CommandKind::Move {
                        units: vec![id],
                        to: Vec2::new(middle.x + 6.0, middle.y),
                    },
                });
        }
        let gate = Vec3::new(middle.x, 0.0, middle.y);
        let at = |w: &World, id: SimId| {
            w.query::<&Transform>()
                .get(w.get_resource::<SimIndex>().unwrap().entity(id).unwrap())
                .unwrap()
                .position
        };
        let (mut friend_closest, mut stranger_closest) = (f32::MAX, f32::MAX);
        for _ in 0..(8 * HZ) {
            step(&mut world);
            friend_closest = friend_closest.min(at(&world, friend).distance(gate));
            stranger_closest = stranger_closest.min(at(&world, stranger).distance(gate));
        }
        assert!(
            friend_closest < 0.8 && at(&world, friend).x - middle.x > 4.0,
            "through its own gate"
        );
        assert!(
            stranger_closest > crate::grid::CELL_SIZE,
            "the rival never steps into it: {stranger_closest}"
        );
    }

    /// An arrow tower shoots an enemy within 8 m of it — the shot lands, for its damage less the
    /// target's pierce armour — and not one farther.
    #[test]
    fn an_arrow_tower_shoots_what_comes_within_its_range() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let tower = own_building(&mut world, "arrow_tower", 0.0);
        let at = world
            .query::<&Transform>()
            .get(
                world
                    .get_resource::<SimIndex>()
                    .unwrap()
                    .entity(tower)
                    .unwrap(),
            )
            .unwrap()
            .position;
        let near = unit::spawn(
            &mut world,
            &data.units["militia"],
            PlayerId(1),
            at + Vec3::new(6.0, 0.0, 0.0),
        );
        let far = unit::spawn(
            &mut world,
            &data.units["militia"],
            PlayerId(1),
            at + Vec3::new(-14.0, 0.0, 0.0),
        );
        let hp = |w: &World, id: SimId| {
            w.get_resource::<SimIndex>()
                .unwrap()
                .entity(id)
                .and_then(|e| w.query::<&Health>().get(e).map(|h| h.hp))
        };
        // Hold them still: stand ground and nothing to walk to.
        for id in [near, far] {
            let e = world
                .get_resource::<SimIndex>()
                .unwrap()
                .entity(id)
                .unwrap();
            combat::set_stance(&mut world, e, Stance::Passive);
        }
        for _ in 0..HZ {
            step(&mut world);
        }
        let shot = data.units["militia"].hp - hp(&world, near).unwrap();
        let damage = data.buildings["arrow_tower"]
            .attack
            .as_ref()
            .unwrap()
            .damage
            - data.units["militia"].armor.pierce;
        assert_eq!(shot, damage.max(1.0), "one arrow landed on the near one");
        assert_eq!(
            hp(&world, far),
            Some(data.units["militia"].hp),
            "the far one is out of range"
        );
    }

    /// A castle looses its four arrows together at one enemy (section 4: "4 ok").
    #[test]
    fn a_castle_looses_four_arrows_at_once() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let (castle, entity) = building_at_open(&mut world, "castle");
        let b = world.query::<&SimBuilding>().get(entity).unwrap().clone();
        let at = world.query::<&Transform>().get(entity).unwrap().position;
        let edge = b.footprint.x * 0.5;
        let near = unit::spawn(
            &mut world,
            &data.units["militia"],
            PlayerId(1),
            at + Vec3::new(edge + 5.0, 0.0, 0.0),
        );
        let e = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(near)
            .unwrap();
        combat::set_stance(&mut world, e, Stance::Passive);
        let hp = |w: &World| w.query::<&Health>().get(e).map(|h| h.hp);
        for _ in 0..HZ {
            step(&mut world);
        }
        let attack = data.buildings["castle"].attack.clone().unwrap();
        let one = (attack.damage - data.units["militia"].armor.pierce).max(1.0);
        assert_eq!(
            data.units["militia"].hp - hp(&world).unwrap(),
            one * attack.shots as f32,
            "{} arrows landed from castle {castle:?}",
            attack.shots
        );
    }

    /// A watch tower upgraded in the Kingdom Age becomes an arrow tower where it stands, paid at
    /// the arrow tower's price, its hit points keeping their share.
    #[test]
    fn a_watch_tower_upgrades_into_an_arrow_tower() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let tower = own_building(&mut world, "watch_tower", 0.0);
        let entity = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(tower)
            .unwrap();
        world.query_mut::<&mut Health>().get_mut(entity).unwrap().hp =
            data.buildings["watch_tower"].hp / 2.0;
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            PlayerId(0),
            Stock::from_cost(crate::data::Cost {
                food: 500,
                wood: 500,
                gold: 500,
            }),
        );
        let upgrade = |w: &mut World| {
            w.get_resource_mut::<CommandQueue>().unwrap().push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Upgrade { building: tower },
            })
        };
        upgrade(&mut world);
        step(&mut world);
        assert!(
            world
                .query::<&ProductionQueue>()
                .get(entity)
                .unwrap()
                .items
                .is_empty(),
            "not in the tribal age"
        );
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), crate::data::Age::Kingdom);
        upgrade(&mut world);
        for _ in 0..((data.buildings["arrow_tower"].build_time as u64 + 1) * u64::from(HZ)) {
            step(&mut world);
        }
        let b = world
            .query::<&SimBuilding>()
            .get(entity)
            .unwrap()
            .kind
            .clone();
        assert_eq!(b, "arrow_tower");
        let h = *world.query::<&Health>().get(entity).unwrap();
        assert_eq!(
            (h.max, h.hp),
            (
                data.buildings["arrow_tower"].hp,
                data.buildings["arrow_tower"].hp / 2.0
            ),
            "half its hit points, as before"
        );
        let gold = world.get_resource::<Stocks>().unwrap().0[&PlayerId(0)]
            .whole(crate::data::Resource::Gold);
        assert_eq!(
            gold,
            500 - u64::from(data.buildings["arrow_tower"].cost.gold)
        );
        // And in the Empire Age into a stone tower, the line's last.
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            PlayerId(0),
            Stock::from_cost(crate::data::Cost {
                food: 500,
                wood: 500,
                gold: 500,
            }),
        );
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), crate::data::Age::Empire);
        upgrade(&mut world);
        for _ in 0..((data.buildings["stone_tower"].build_time as u64 + 1) * u64::from(HZ)) {
            step(&mut world);
        }
        assert_eq!(
            world.query::<&SimBuilding>().get(entity).unwrap().kind,
            "stone_tower"
        );
    }

    /// A fence laid as a line: a foundation on every cell, each paid for, and the villagers build
    /// one after another until the whole line stands.
    #[test]
    fn a_fence_line_is_paid_piece_by_piece_and_built_end_to_end() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let centre = {
            let (_, e) = town_center(&world, PlayerId(0));
            world.query::<&Transform>().get(e).unwrap().position
        };
        let ahead = Scenario::facing(Vec2::new(centre.x, centre.z));
        let across = Vec2::X; // along the grid: the game lays a line cell by cell
        let start = Vec2::new(centre.x, centre.z) + ahead * 24.0;
        let at: Vec<Vec2> = (0..5)
            .map(|k| start + across * (k as f32 * crate::grid::CELL_SIZE))
            .collect();
        let workers: Vec<SimId> = {
            let index = world.get_resource::<SimIndex>().unwrap();
            let units = world.query::<&SimUnit>();
            let found = index
                .iter()
                .filter(|(_, e)| {
                    units
                        .get(*e)
                        .is_some_and(|u| u.owner == PlayerId(0) && u.kind == "villager")
                })
                .map(|(id, _)| id)
                .take(2)
                .collect();
            found
        };
        let wood = |w: &World| {
            w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(crate::data::Resource::Wood)
        };
        let before = wood(&world);
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::BuildLine {
                    units: workers,
                    building: "wooden_fence".into(),
                    at,
                },
            });
        step(&mut world);
        assert_eq!(
            before - wood(&world),
            5 * u64::from(data.buildings["wooden_fence"].cost.wood),
            "each piece paid"
        );
        let fences = |w: &World| {
            let index = w.get_resource::<SimIndex>().unwrap();
            let b = w.query::<&SimBuilding>();
            let sites = w.query::<&Construction>();
            let all: Vec<bool> = index
                .iter()
                .filter_map(|(_, e)| {
                    b.get(e)
                        .filter(|b| b.kind == "wooden_fence")
                        .map(|_| sites.get(e).is_none())
                })
                .collect();
            all
        };
        assert_eq!(fences(&world).len(), 5, "a foundation on every cell");
        for _ in 0..(60 * HZ) {
            step(&mut world);
        }
        assert!(
            fences(&world).iter().all(|done| *done),
            "the whole line stands: {:?}",
            fences(&world)
        );
    }

    /// Advancing needs two kinds of tribal buildings besides the town center; then it is paid,
    /// takes its time with the town center training nothing behind it, and every player is told.
    #[test]
    fn advancing_waits_for_two_kinds_of_buildings_then_takes_its_time() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let (tc, tc_entity) = town_center(&world, PlayerId(0));
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            PlayerId(0),
            Stock::from_cost(crate::data::Cost {
                food: 2000,
                wood: 2000,
                gold: 2000,
            }),
        );
        let order = |w: &mut World, kind| {
            w.get_resource_mut::<CommandQueue>().unwrap().push(Command {
                player: PlayerId(0),
                step: 0,
                kind,
            })
        };
        order(&mut world, CommandKind::Advance { building: tc });
        step(&mut world);
        let queued = |w: &World| {
            w.query::<&ProductionQueue>()
                .get(tc_entity)
                .unwrap()
                .items
                .clone()
        };
        assert!(queued(&world).is_empty(), "no buildings yet");
        assert_eq!(
            world
                .get_resource::<Notices>()
                .unwrap()
                .latest(PlayerId(0))
                .map(|n| n.kind),
            Some(NoticeKind::NeedsKindsOf {
                age: crate::data::Age::Tribal,
                count: 2
            })
        );
        own_building(&mut world, "house", 0.0);
        own_building(&mut world, "lumber_camp", -1.0);
        let food = |w: &World| {
            w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(crate::data::Resource::Food)
        };
        let before = food(&world);
        order(&mut world, CommandKind::Advance { building: tc });
        order(
            &mut world,
            CommandKind::Train {
                building: tc,
                unit: "villager".into(),
            },
        );
        step(&mut world);
        assert_eq!(
            before - food(&world),
            u64::from(data.ages[&crate::data::Age::Kingdom].cost.food)
                + u64::from(data.units["villager"].cost.food)
        );
        let steps = (data.ages[&crate::data::Age::Kingdom].time * HZ as f32) as u64;
        for _ in 0..steps - 5 {
            step(&mut world);
        }
        assert_eq!(
            age::of(&world, PlayerId(0)),
            crate::data::Age::Tribal,
            "not before its time"
        );
        assert!(
            matches!(queued(&world).back(), Some(Job::Unit(_))),
            "the villager waits behind the advance"
        );
        for _ in 0..10 {
            step(&mut world);
        }
        assert_eq!(age::of(&world, PlayerId(0)), crate::data::Age::Kingdom);
        let told = NoticeKind::Advanced {
            who: PlayerId(0),
            age: crate::data::Age::Kingdom,
        };
        assert_eq!(
            world
                .get_resource::<Notices>()
                .unwrap()
                .latest(PlayerId(1))
                .map(|n| n.kind),
            Some(told),
            "the rival is told"
        );
    }

    /// The Sovereignty Age waits for a finished castle and a university (section 3), says so by
    /// name, and then is reached like any other.
    #[test]
    fn the_sovereignty_age_waits_for_a_castle_and_a_university() {
        use crate::data::Age;
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let (tc, _) = town_center(&world, PlayerId(0));
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), Age::Empire);
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            PlayerId(0),
            Stock::from_cost(crate::data::Cost {
                food: 5000,
                wood: 5000,
                gold: 5000,
            }),
        );
        let advance = |w: &mut World| {
            w.get_resource_mut::<CommandQueue>().unwrap().push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Advance { building: tc },
            })
        };
        let told = |w: &World| {
            w.get_resource::<Notices>()
                .unwrap()
                .latest(PlayerId(0))
                .map(|n| n.kind)
        };
        advance(&mut world);
        step(&mut world);
        assert_eq!(
            told(&world),
            Some(NoticeKind::NeedsNamed {
                age: Age::Sovereignty
            }),
            "neither yet"
        );
        building_at_open(&mut world, "castle");
        advance(&mut world);
        step(&mut world);
        assert!(
            !age::advancing(&world, PlayerId(0)),
            "a castle alone is not enough"
        );
        building_at_open(&mut world, "university");
        advance(&mut world);
        step(&mut world);
        assert!(age::advancing(&world, PlayerId(0)), "both: advancing");
        for _ in 0..(data.ages[&Age::Sovereignty].time * HZ as f32) as u64 + 5 {
            step(&mut world);
        }
        assert_eq!(age::of(&world, PlayerId(0)), Age::Sovereignty);
    }

    /// The Industrial Age (section 3): a foundry, a station and Iron Rail first; 1,500 food, 500
    /// wood and 1,200 gold; three minutes; and nothing after it.
    #[test]
    fn the_industrial_age_waits_for_a_foundry_a_station_and_iron_rail() {
        use crate::data::{Age, Resource};
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let (tc, _) = town_center(&world, PlayerId(0));
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), Age::Sovereignty);
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            PlayerId(0),
            Stock::from_cost(crate::data::Cost {
                food: 5000,
                wood: 5000,
                gold: 5000,
            }),
        );
        let advance = |w: &mut World| {
            w.get_resource_mut::<CommandQueue>().unwrap().push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Advance { building: tc },
            })
        };
        let told = |w: &World| {
            w.get_resource::<Notices>()
                .unwrap()
                .latest(PlayerId(0))
                .map(|n| n.kind)
        };
        building_at_open(&mut world, "foundry");
        building_at_open(&mut world, "station");
        advance(&mut world);
        step(&mut world);
        assert_eq!(
            told(&world),
            Some(NoticeKind::NeedsNamed {
                age: Age::Industrial
            }),
            "not without Iron Rail"
        );
        assert!(!age::advancing(&world, PlayerId(0)));
        world
            .get_resource_mut::<Researched>()
            .unwrap()
            .0
            .entry(PlayerId(0))
            .or_default()
            .insert("iron_rail".into());
        let stock = |w: &World| {
            [Resource::Food, Resource::Wood, Resource::Gold]
                .map(|r| w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(r))
        };
        let before = stock(&world);
        advance(&mut world);
        step(&mut world);
        assert!(age::advancing(&world, PlayerId(0)), "all three: advancing");
        let cost = data.ages[&Age::Industrial].cost;
        assert_eq!((cost.food, cost.wood, cost.gold), (1500, 500, 1200));
        let after = stock(&world);
        assert_eq!(
            [
                before[0] - after[0],
                before[1] - after[1],
                before[2] - after[2]
            ],
            [1500, 500, 1200],
            "paid when queued"
        );
        for _ in 0..(180 * HZ) as u64 + 5 {
            step(&mut world);
        }
        assert_eq!(age::of(&world, PlayerId(0)), Age::Industrial);
        assert!(
            !age::may_advance_here(&world, PlayerId(0), building::TOWN_CENTER),
            "the last age"
        );
    }

    /// A technology is paid for when queued, takes its time, and then changes what it says: Double
    /// Axe, villagers chop 15% faster. It is researched once.
    #[test]
    fn a_technology_is_paid_researched_and_takes_hold() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let camp = own_building(&mut world, "lumber_camp", 0.0);
        let food = |w: &World| {
            w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(crate::data::Resource::Food)
        };
        let before = food(&world);
        let research = |w: &mut World| {
            w.get_resource_mut::<CommandQueue>().unwrap().push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Research {
                    building: camp,
                    tech: "double_axe".into(),
                },
            })
        };
        research(&mut world);
        research(&mut world); // a second time: refused, not paid twice
        step(&mut world);
        assert_eq!(
            before - food(&world),
            u64::from(data.techs["double_axe"].cost.food),
            "paid once"
        );
        let steps = (data.techs["double_axe"].time * HZ as f32) as u64;
        for _ in 0..steps - 5 {
            step(&mut world);
        }
        assert!(
            !world
                .get_resource::<Researched>()
                .unwrap()
                .has(PlayerId(0), "double_axe"),
            "not before its time"
        );
        for _ in 0..10 {
            step(&mut world);
        }
        assert!(world
            .get_resource::<Researched>()
            .unwrap()
            .has(PlayerId(0), "double_axe"));
        let tree = data.resources["tree"].clone();
        let node = SimResource {
            id: SimId(0),
            kind: tree.id.clone(),
            resource: tree.resource,
            remaining: 1,
            rate: economy::per_step(tree.rate),
            radius: 1.0,
            blocks: true,
            farm: None,
            afloat: false,
        };
        let tags = data.units["villager"].tags.clone();
        let rate = modifiers::gather_rate(&world, PlayerId(0), &tags, &node);
        assert_eq!(rate, (node.rate as f64 * 1.15).round() as u64, "15% faster");
        assert_eq!(
            modifiers::gather_rate(&world, PlayerId(1), &tags, &node),
            node.rate,
            "only for the player who researched it"
        );
        research(&mut world);
        step(&mut world);
        assert!(
            world
                .query::<&ProductionQueue>()
                .get(
                    world
                        .get_resource::<SimIndex>()
                        .unwrap()
                        .entity(camp)
                        .unwrap()
                )
                .unwrap()
                .items
                .is_empty(),
            "researched once"
        );
    }

    /// A technology of a later age is refused; once the player is in it, it can be had — and
    /// Wheelbarrow speeds up the villagers already walking.
    #[test]
    fn a_later_age_technology_waits_for_its_age() {
        let mut world = duel();
        let (tc, _) = town_center(&world, PlayerId(0));
        let queue_it = |w: &mut World| {
            w.get_resource_mut::<CommandQueue>().unwrap().push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Research {
                    building: tc,
                    tech: "wheelbarrow".into(),
                },
            })
        };
        queue_it(&mut world);
        step(&mut world);
        let queued = |w: &World| {
            w.query::<&ProductionQueue>()
                .get(w.get_resource::<SimIndex>().unwrap().entity(tc).unwrap())
                .unwrap()
                .items
                .len()
        };
        assert_eq!(queued(&world), 0, "too early in the tribal age");
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), crate::data::Age::Kingdom);
        queue_it(&mut world);
        step(&mut world);
        assert_eq!(queued(&world), 1);
        let (_, villager) = unit_of(&world, PlayerId(0), "villager");
        let before = world
            .query::<&gizmo::ai::NavAgent>()
            .get(villager)
            .unwrap()
            .max_speed;
        tech::complete(&mut world, PlayerId(0), "wheelbarrow");
        let after = world
            .query::<&gizmo::ai::NavAgent>()
            .get(villager)
            .unwrap()
            .max_speed;
        assert!((after / before - 1.10).abs() < 1e-4, "{before} → {after}");
    }

    /// A finished farm beside the town center, with `food` left in its field: (farm, field).
    fn farm_with(world: &mut World, food: u64) -> (SimId, SimId) {
        let data = world.get_resource::<GameData>().unwrap().clone();
        let centre = {
            let (_, e) = town_center(world, PlayerId(0));
            world.query::<&Transform>().get(e).unwrap().position
        };
        let ahead = Scenario::facing(Vec2::new(centre.x, centre.z));
        let at = centre + Vec3::new(ahead.x, 0.0, ahead.y) * 12.0;
        let (farm, entity) =
            building::spawn(world, &data.buildings["farm"], PlayerId(0), at).expect("open ground");
        farm::grow(world, entity);
        let field = {
            let index = world.get_resource::<SimIndex>().unwrap();
            let nodes = world.query::<&SimResource>();
            let found = index
                .iter()
                .find(|(_, e)| {
                    nodes
                        .get(*e)
                        .is_some_and(|n| n.farm.is_some_and(|(f, _)| f == farm))
                })
                .unwrap();
            found
        };
        world
            .query_mut::<&mut SimResource>()
            .get_mut(field.1)
            .unwrap()
            .remaining = food * economy::MICRO;
        (farm, field.0)
    }

    /// A farm grows a field its owner's villager works, standing in it; food comes home; with no
    /// reseed queued the spent farm is gone and its ground free; walkable all the while.
    #[test]
    fn a_farm_feeds_its_farmer_then_runs_out() {
        let mut world = duel();
        let (farm, field) = farm_with(&mut world, 12);
        let farm_at = world
            .query::<&Transform>()
            .get(
                world
                    .get_resource::<SimIndex>()
                    .unwrap()
                    .entity(farm)
                    .unwrap(),
            )
            .unwrap()
            .position;
        {
            let nav = world.get_resource::<gizmo::ai::NavGrid>().unwrap();
            assert!(
                nav.is_walkable(nav.world_to_grid(farm_at)),
                "a farm is walked over"
            );
        }
        let (id, entity) = unit_of(&world, PlayerId(0), "villager");
        let food = |w: &World| {
            w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(crate::data::Resource::Food)
        };
        let before = food(&world);
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Gather {
                    units: vec![id],
                    node: field,
                },
            });
        let mut stood_in = false;
        for _ in 0..(90 * HZ) {
            step(&mut world);
            if matches!(
                world.query::<&Worker>().get(entity).unwrap().task,
                Task::Gathering(_)
            ) {
                stood_in |= world
                    .query::<&Transform>()
                    .get(entity)
                    .unwrap()
                    .position
                    .distance(farm_at)
                    < 2.0;
            }
        }
        assert!(stood_in, "the farmer works standing in the field");
        assert!(
            food(&world) >= before + 10,
            "food {before} → {}",
            food(&world)
        );
        let index = world.get_resource::<SimIndex>().unwrap();
        assert!(index.entity(farm).is_none(), "the spent farm is gone");
        assert!(index.entity(field).is_none());
        let grid = world.get_resource::<gizmo::rts::PlacementGrid>().unwrap();
        assert!(
            grid.is_free(grid.footprint_at(farm_at, (3, 3))),
            "its ground is free to build on"
        );
    }

    /// A reseed queued at a mill is paid at once and spent when a field runs out: the farm grows a
    /// new field and the farmer works on.
    #[test]
    fn a_queued_reseed_regrows_the_farm() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let (farm, field) = farm_with(&mut world, 5);
        let mill_at = world
            .query::<&Transform>()
            .get(
                world
                    .get_resource::<SimIndex>()
                    .unwrap()
                    .entity(farm)
                    .unwrap(),
            )
            .unwrap()
            .position
            + Vec3::new(10.0, 0.0, 0.0);
        let (mill, _) = building::spawn(&mut world, &data.buildings["mill"], PlayerId(0), mill_at)
            .expect("open ground");
        let wood = |w: &World| {
            w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(crate::data::Resource::Wood)
        };
        let before = wood(&world);
        let (id, entity) = unit_of(&world, PlayerId(0), "villager");
        let queue = |w: &mut World, kind| {
            w.get_resource_mut::<CommandQueue>().unwrap().push(Command {
                player: PlayerId(0),
                step: 0,
                kind,
            })
        };
        queue(&mut world, CommandKind::Reseed { mill, count: 2 });
        queue(
            &mut world,
            CommandKind::Gather {
                units: vec![id],
                node: field,
            },
        );
        step(&mut world);
        assert_eq!(world.get_resource::<Reseeds>().unwrap().of(PlayerId(0)), 2);
        assert_eq!(
            before - wood(&world),
            2 * u64::from(data.buildings["farm"].cost.wood),
            "paid in advance"
        );
        for _ in 0..(60 * HZ) {
            step(&mut world);
        }
        assert!(
            world
                .get_resource::<SimIndex>()
                .unwrap()
                .entity(farm)
                .is_some(),
            "the farm still stands"
        );
        assert_eq!(
            world.get_resource::<Reseeds>().unwrap().of(PlayerId(0)),
            1,
            "one reseed spent"
        );
        assert!(
            matches!(
                world.query::<&Worker>().get(entity).unwrap().task,
                Task::Gathering(_) | Task::ToNode(_) | Task::ToDrop { .. }
            ),
            "still farming"
        );
    }

    /// Nobody farms another player's field.
    #[test]
    fn another_players_farm_is_not_theirs_to_work() {
        let mut world = duel();
        let (_, field) = farm_with(&mut world, 300);
        let (id, entity) = unit_of(&world, PlayerId(1), "villager");
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(1),
                step: 0,
                kind: CommandKind::Gather {
                    units: vec![id],
                    node: field,
                },
            });
        for _ in 0..HZ {
            step(&mut world);
        }
        assert_eq!(
            world.query::<&Worker>().get(entity).unwrap().task,
            Task::Idle
        );
    }

    /// A villager sent to the start region's gold mine brings gold home: the mine is there, 2,500
    /// strong, and the player's gold grows by what it carries.
    #[test]
    fn a_villager_mines_gold_and_brings_it_home() {
        let mut world = duel();
        let (id, entity) = unit_of(&world, PlayerId(0), "villager");
        let (mine, amount) = {
            let from = world.query::<&Transform>().get(entity).unwrap().position;
            let index = world.get_resource::<SimIndex>().unwrap();
            let nodes = world.query::<(&SimResource, &Transform)>();
            index
                .iter()
                .filter_map(|(n, e)| {
                    nodes
                        .get(e)
                        .filter(|(r, _)| r.kind == "gold_mine")
                        .map(|(r, t)| (n, r.remaining / crate::sim::economy::MICRO, t.position))
                })
                .min_by(|a, b| a.2.distance(from).total_cmp(&b.2.distance(from)))
                .map(|(n, left, _)| (n, left))
                .expect("a gold mine in the start region")
        };
        assert_eq!(amount, 2500);
        let gold = |w: &World| {
            w.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].whole(crate::data::Resource::Gold)
        };
        let before = gold(&world);
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Gather {
                    units: vec![id],
                    node: mine,
                },
            });
        for _ in 0..(90 * HZ) {
            step(&mut world);
        }
        assert!(
            gold(&world) >= before + 10,
            "gold {} → {}",
            before,
            gold(&world)
        );
    }

    /// Several units sent to one point march as one body: at the slowest one's pace, and formed up
    /// there with the militia in front of the archers, not piled on the point.
    #[test]
    fn a_group_marches_formed_up_at_the_slowest_pace() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let centre = {
            let (_, e) = town_center(&world, PlayerId(0));
            world.query::<&Transform>().get(e).unwrap().position
        };
        let facing = Scenario::facing(Vec2::new(centre.x, centre.z));
        let start = centre + Vec3::new(facing.x, 0.0, facing.y) * 20.0;
        // Archers in front at the start, militia behind: the order has to swap them.
        let mut ids = Vec::new();
        for k in 0..12 {
            let kind = if k < 6 { "archer" } else { "militia" };
            let across = Vec3::new(-facing.y, 0.0, facing.x) * ((k % 6) as f32 * 1.5 - 3.75);
            let back = Vec3::new(facing.x, 0.0, facing.y) * if k < 6 { 0.0 } else { -2.0 };
            ids.push(unit::spawn(
                &mut world,
                &data.units[kind],
                PlayerId(0),
                start + across + back,
            ));
        }
        let to = start + Vec3::new(facing.x, 0.0, facing.y) * 25.0;
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Move {
                    units: ids.clone(),
                    to: Vec2::new(to.x, to.z),
                },
            });
        let pace = data.units["archer"].speed.min(data.units["militia"].speed);
        let mut fastest: f32 = 0.0;
        for _ in 0..(30 * HZ) {
            step(&mut world);
            let index = world.get_resource::<SimIndex>().unwrap();
            let v = world.query::<&Velocity>();
            for id in &ids {
                fastest = fastest.max(v.get(index.entity(*id).unwrap()).unwrap().linear.length());
            }
        }
        assert!(
            fastest <= pace + 0.05,
            "kept to the slowest pace {pace}: {fastest}"
        );
        let index = world.get_resource::<SimIndex>().unwrap();
        let ts = world.query::<&Transform>();
        let at: Vec<Vec3> = ids
            .iter()
            .map(|id| ts.get(index.entity(*id).unwrap()).unwrap().position)
            .collect();
        let along = |p: &Vec3| (*p - to).dot(Vec3::new(facing.x, 0.0, facing.y));
        let mean = |r: std::ops::Range<usize>| {
            r.clone().map(|k| along(&at[k])).sum::<f32>() / r.len() as f32
        };
        assert!(
            mean(6..12) > mean(0..6) + 1.0,
            "militia in front: {} vs archers {}",
            mean(6..12),
            mean(0..6)
        );
        assert!(at.iter().all(|p| p.distance(to) < 6.0), "all came: {at:?}");
        for (i, a) in at.iter().enumerate() {
            for b in &at[i + 1..] {
                assert!(a.distance(*b) > 0.8, "not piled: {a:?} {b:?}");
            }
        }
    }

    /// Regression (2026-11-30, playtest): villagers picked berries standing two metres off the bush:
    /// they stopped as soon as they came within the slack of the open cell's centre beside it. They
    /// walk on, picking, to a spot just past the bush's edge.
    #[test]
    fn a_villager_picks_berries_standing_by_the_bush() {
        let mut world = duel();
        let (id, entity) = unit_of(&world, PlayerId(0), "villager");
        let (bush, bush_at) = {
            let from = world.query::<&Transform>().get(entity).unwrap().position;
            let index = world.get_resource::<SimIndex>().unwrap();
            let nodes = world.query::<(&SimResource, &Transform)>();
            index
                .iter()
                .filter_map(|(n, e)| {
                    nodes
                        .get(e)
                        .filter(|(r, _)| r.kind == "berry_bush")
                        .map(|(_, t)| (n, t.position))
                })
                .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)))
                .unwrap()
        };
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Gather {
                    units: vec![id],
                    node: bush,
                },
            });
        for _ in 0..(20 * HZ) {
            step(&mut world);
            if matches!(
                world.query::<&Worker>().get(entity).unwrap().task,
                Task::Gathering(_)
            ) {
                break;
            }
        }
        assert!(
            matches!(
                world.query::<&Worker>().get(entity).unwrap().task,
                Task::Gathering(_)
            ),
            "it started picking"
        );
        // It starts as it comes near and walks the last steps picking.
        for _ in 0..(3 * HZ) {
            step(&mut world);
        }
        let at = world.query::<&Transform>().get(entity).unwrap().position;
        let d = Vec2::new(at.x - bush_at.x, at.z - bush_at.z).length();
        // Its spot is just past the bush's 0.9 m edge; it stops within the agent's 0.6 m arrival
        // radius of it. Before: 3.5–4.5 m.
        assert!(d < 2.3, "picking {d} m from the bush's centre");
    }

    /// A villager whose bush runs out, with no other in its owner's regions, stands idle rather
    /// than walk to the bushes in the rival's base (the owner's call, 2026-12-08); a bush in a
    /// region its owner has taken is gone to.
    #[test]
    fn a_villager_out_of_bushes_keeps_to_its_owners_regions() {
        let mut world = duel();
        let (id, entity) = unit_of(&world, PlayerId(0), "villager");
        let from = world.query::<&Transform>().get(entity).unwrap().position;
        let mut own: Vec<(SimId, Entity, f32)> = {
            let index = world.get_resource::<SimIndex>().unwrap();
            let nodes = world.query::<(&SimResource, &Transform)>();
            index
                .iter()
                .filter_map(|(n, e)| {
                    nodes
                        .get(e)
                        .filter(|(r, t)| r.kind == "berry_bush" && t.position.distance(from) < 40.0)
                        .map(|(_, t)| (n, e, t.position.distance(from)))
                })
                .collect()
        };
        own.sort_by(|a, b| a.2.total_cmp(&b.2));
        let (bush, bush_entity, _) = own[0];
        // The base's other bushes gone; the one it works nearly bare.
        for &(_, e, _) in &own[1..] {
            resource::remove(&mut world, e);
        }
        world
            .query_mut::<&mut SimResource>()
            .get_mut(bush_entity)
            .unwrap()
            .remaining = 2 * economy::MICRO;
        let rivals = world
            .query::<&SimResource>()
            .iter()
            .filter(|r| r.kind == "berry_bush")
            .count();
        assert!(rivals > 1, "the rival's base keeps its bushes");
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Gather {
                    units: vec![id],
                    node: bush,
                },
            });
        let task = |w: &World| w.query::<&Worker>().get(entity).unwrap().task.clone();
        for _ in 0..(40 * HZ) {
            step(&mut world);
        }
        assert_eq!(
            task(&world),
            Task::Idle,
            "no bush in its regions: it stands idle, not off to the rival's"
        );

        // A bush in a neutral region: gone to once its owner holds the region.
        let (region, centre) = {
            let r = world.get_resource::<region::Regions>().unwrap();
            r.list
                .iter()
                .find(|g| g.owner.is_none())
                .map(|g| (g.id, g.centre))
                .unwrap()
        };
        let data = world.get_resource::<GameData>().unwrap().clone();
        let far = Vec3::new(centre.x + 10.0, 0.0, centre.y);
        resource::spawn(&mut world, &data.resources["berry_bush"], far);
        if let Some(mut w) = world.query_mut::<&mut Worker>().get_mut(entity) {
            w.last_node = Some(("berry_bush".into(), from));
        }
        gather::next_node_for_test(&mut world, entity);
        assert_eq!(task(&world), Task::Idle, "not while no one holds it");
        world
            .get_resource_mut::<region::Regions>()
            .unwrap()
            .list
            .iter_mut()
            .find(|g| g.id == region)
            .unwrap()
            .owner = Some(PlayerId(0));
        gather::next_node_for_test(&mut world, entity);
        assert!(
            matches!(task(&world), Task::ToNode(_)),
            "its own region's bush: {:?}",
            task(&world)
        );
    }

    /// Regression (2026-11-30, playtest: "they go too far into each other"): a rider struck from a
    /// metre off its target's centre, its horse through the villager. Melee reach counts both
    /// bodies: it strikes from beside it — and still kills it.
    #[test]
    fn a_rider_strikes_from_beside_its_target() {
        let mut world = duel();
        let data = world.get_resource::<GameData>().unwrap().clone();
        let centre = {
            let (_, e) = town_center(&world, PlayerId(0));
            world.query::<&Transform>().get(e).unwrap().position
        };
        let away = Scenario::facing(Vec2::new(centre.x, centre.z)) * 25.0;
        let at = centre + Vec3::new(away.x, 0.0, away.y);
        let victim = unit::spawn(&mut world, &data.units["villager"], PlayerId(1), at);
        let rider = unit::spawn(
            &mut world,
            &data.units["light_cavalry"],
            PlayerId(0),
            at + Vec3::new(10.0, 0.0, 0.0),
        );
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Attack {
                    units: vec![rider],
                    target: victim,
                },
            });
        let mut closest = f32::MAX;
        for _ in 0..(20 * HZ) {
            step(&mut world);
            let index = world.get_resource::<SimIndex>().unwrap();
            let (Some(v), Some(r)) = (index.entity(victim), index.entity(rider)) else {
                break;
            };
            let d = world
                .query::<&Transform>()
                .get(v)
                .unwrap()
                .position
                .distance(world.query::<&Transform>().get(r).unwrap().position);
            closest = closest.min(d);
        }
        assert!(
            world
                .get_resource::<SimIndex>()
                .unwrap()
                .entity(victim)
                .is_none(),
            "the villager fell"
        );
        // Their bodies (1 m and 0.4 m) do not meet; before, it stood a metre off the villager's centre.
        assert!(
            closest > 1.4,
            "the rider came within {closest} m of the villager's centre"
        );
    }

    /// A refused order tells its player why (playtest, 2026-11-29: "I can't train soldiers and
    /// nothing says why"): a villager with 30 food in stock is short 20 of its 50.
    #[test]
    fn a_refused_order_tells_the_player_why() {
        let mut world = duel();
        let (tc, _) = town_center(&world, PlayerId(0));
        world
            .get_resource_mut::<Stocks>()
            .unwrap()
            .0
            .get_mut(&PlayerId(0))
            .unwrap()
            .food = 30 * economy::MICRO;
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Train {
                    building: tc,
                    unit: "villager".into(),
                },
            });
        step(&mut world);
        let notice = world
            .get_resource::<Notices>()
            .unwrap()
            .latest(PlayerId(0))
            .map(|n| n.kind);
        assert_eq!(
            notice,
            Some(NoticeKind::CannotAfford(economy::Shortfall {
                food: 20,
                wood: 0,
                gold: 0
            }))
        );
        assert!(
            world
                .get_resource::<Notices>()
                .unwrap()
                .latest(PlayerId(1))
                .is_none(),
            "the other player is told nothing"
        );
    }

    /// Regression (2026-11-29): repeat mode turned on before the first unit could be paid for had
    /// nothing to repeat, and the building never trained.
    #[test]
    fn repeat_mode_trains_the_buildings_unit_even_if_none_was_queued() {
        let mut world = duel();
        let (tc, entity) = town_center(&world, PlayerId(0));
        world
            .get_resource_mut::<Stocks>()
            .unwrap()
            .0
            .get_mut(&PlayerId(0))
            .unwrap()
            .food = 0;
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: 0,
                kind: CommandKind::Repeat {
                    building: tc,
                    on: true,
                },
            });
        step(&mut world);
        assert!(world
            .query::<&ProductionQueue>()
            .get(entity)
            .unwrap()
            .items
            .is_empty());
        world
            .get_resource_mut::<Stocks>()
            .unwrap()
            .0
            .get_mut(&PlayerId(0))
            .unwrap()
            .add(crate::data::Resource::Food, 50 * economy::MICRO);
        step(&mut world);
        assert_eq!(
            world
                .query::<&ProductionQueue>()
                .get(entity)
                .unwrap()
                .items
                .front()
                .map(Job::id),
            Some("villager")
        );
    }

    #[test]
    fn a_buildings_cells_are_taken_and_blocked_together() {
        let world = duel();
        let placement = world.get_resource::<gizmo::rts::PlacementGrid>().unwrap();
        let nav = world.get_resource::<gizmo::ai::NavGrid>().unwrap();
        let (b, at) = world
            .query::<(&SimBuilding, &Transform)>()
            .iter()
            .map(|(b, t)| (b.clone(), t.position))
            .next()
            .unwrap();
        let half = b.footprint * 0.5;
        // Every cell centre inside the footprint is taken and unwalkable; the ring outside is free.
        for (dx, dz, inside) in [
            (0.0, 0.0, true),
            (half.x - 1.0, half.y - 1.0, true),
            (half.x + 1.0, 0.0, false),
            (0.0, -half.y - 1.0, false),
        ] {
            let p = at + Vec3::new(dx, 0.0, dz);
            let (x, z) = placement.cell_at(p);
            let taken = !placement.is_free(gizmo::rts::CellRect {
                x,
                z,
                width: 1,
                depth: 1,
            });
            let blocked = !nav.is_walkable(nav.world_to_grid(p));
            assert_eq!((taken, blocked), (inside, inside), "{p:?}");
        }
    }
}
