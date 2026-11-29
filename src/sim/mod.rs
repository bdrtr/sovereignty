//! The simulation: a fixed 20 Hz step that changes the world only through commands (design
//! document, section 13).
//!
//! This layer knows nothing of drawing, input or windows, so the same code runs in the client, in
//! a headless test and, later, on the authoritative server. Presentation reads it — the units'
//! `Transform`s and [`PrevPosition`]s, blended by [`SimClock::alpha`] — and never writes it.
//!
//! One step, in the document's order (later phases fill the gaps):
//! 1. apply the commands due ([`CommandQueue`]);
//! 2. economy, construction and production *(phase 1)*;
//! 3. movement: pathfinding writes velocities, the step moves the units;
//! 4. combat, sight, regions and victory *(phases 1–4)*.

mod clock;
mod command;
pub mod map;
mod scenario;
mod unit;

use std::hash::{Hash, Hasher};


use gizmo::physics::Velocity;
use gizmo::prelude::*;

pub use clock::{SimClock, DT, HZ, MAX_STEPS_PER_FRAME};
pub use command::{Command, CommandKind, CommandQueue};
pub use scenario::{PlayerStart, Scenario, SetupError, START_SPACING};
pub use unit::{PrevPosition, SimUnit, UnitId, UnitIndex};

use crate::data::GameData;

/// A player, numbered from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(pub u8);

/// Builds a match in an empty world: the data, the clock, the command queue, the map's
/// pathfinding grid and every player's starting units.
pub fn setup(world: &mut World, data: GameData, scenario: &Scenario) -> Result<(), SetupError> {
    scenario.validate(&data)?;
    world.insert_resource(SimClock::default());
    world.insert_resource(CommandQueue::default());
    world.insert_resource(UnitIndex::default());
    world.insert_resource(scenario.map.nav_grid());
    for start in &scenario.players {
        for (i, kind) in start.units.iter().enumerate() {
            let def = data.unit(kind).expect("validated above");
            unit::spawn(world, def, start.player, Scenario::start_position(start.base, i));
        }
    }
    world.insert_resource(data);
    Ok(())
}

/// Puts new game data in place between two steps, and gives existing units their new stats.
///
/// A development tool for tuning balance while playing (the data files reloaded, see
/// `app::DataFiles`). It bypasses the command queue, so a replay does not record it: never call it
/// in a multiplayer match or a recorded one. A unit whose kind has left the data keeps its stats.
pub fn replace_data(world: &mut World, data: GameData) {
    let mut updated = 0;
    let mut orphaned = 0;
    for (unit, mut agent) in world.query_mut::<(&SimUnit, &mut gizmo::ai::NavAgent)>().iter_mut() {
        match data.unit(&unit.kind) {
            Some(def) => {
                agent.max_speed = def.speed;
                updated += 1;
            }
            None => orphaned += 1,
        }
    }
    if orphaned > 0 {
        tracing::warn!(orphaned, "units whose kind is no longer in units.ron keep their old stats");
    }
    tracing::info!(updated, step = world.get_resource::<SimClock>().map_or(0, |c| c.step), "game data replaced");
    world.insert_resource(data);
}

/// Runs as many steps as `frame_dt` holds; returns how many ran.
pub fn advance(world: &mut World, frame_dt: f32) -> u32 {
    let steps = world.get_resource_mut::<SimClock>().map_or(0, |mut clock| clock.take_steps(frame_dt));
    for _ in 0..steps {
        step(world);
    }
    steps
}

/// One step.
pub fn step(world: &mut World) {
    let now = world.get_resource::<SimClock>().map_or(0, |clock| clock.step);
    let due = world.get_resource_mut::<CommandQueue>().map(|mut queue| queue.take_due(now)).unwrap_or_default();
    for command in &due {
        command::apply(world, command);
    }

    movement(world);

    if let Some(mut clock) = world.get_resource_mut::<SimClock>() {
        clock.step += 1;
    }
}

/// Pathfinding steers (writes `Velocity`); the step integrates. No physics body is involved: units
/// are agents on the ground plane.
fn movement(world: &mut World) {
    for (mut prev, t) in world.query_mut::<(&mut PrevPosition, &Transform)>().iter_mut() {
        prev.0 = t.position;
    }
    gizmo::ai::system::ai_frame(world, DT);
    for (mut t, v, _) in world.query_mut::<(&mut Transform, &Velocity, &SimUnit)>().iter_mut() {
        t.position += Vec3::new(v.linear.x, 0.0, v.linear.z) * DT;
    }
}

/// A hash of the simulation's state, for comparing two runs bit for bit. Covers the step and every
/// unit's id, owner, kind and position. FNV-1a, so the value is the same in every build and can be
/// written into a replay.
pub fn state_hash(world: &World) -> u64 {
    let mut h = Fnv1a::default();
    world.get_resource::<SimClock>().map_or(0, |c| c.step).hash(&mut h);
    if let Some(index) = world.get_resource::<UnitIndex>() {
        let units = world.query::<(&SimUnit, &Transform)>();
        for (id, entity) in index.iter() {
            id.hash(&mut h);
            if let Some((unit, t)) = units.get(entity) {
                unit.owner.hash(&mut h);
                unit.kind.hash(&mut h);
                for c in t.position.to_array() {
                    c.to_bits().hash(&mut h);
                }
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
