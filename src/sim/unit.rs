use gizmo::ai::NavAgent;
use gizmo::physics::Velocity;
use gizmo::prelude::*;

use super::combat;
use super::health::Health;
use super::ids::{SimId, SimIndex};
use super::worker::Worker;
use super::PlayerId;
use crate::data::UnitDef;

/// A unit in the simulation. Its entity's `Transform` is the truth; nothing on it is drawn.
#[derive(Clone, Debug)]
pub struct SimUnit {
    pub id: SimId,
    pub owner: PlayerId,
    /// Id in `data/units.ron`.
    pub kind: String,
}
gizmo::core::impl_component!(SimUnit);

/// Where the unit stood one step ago. Written by every step, for whoever blends between steps.
#[derive(Clone, Copy, Debug)]
pub struct PrevPosition(pub Vec3);
gizmo::core::impl_component!(PrevPosition);

/// Arrival radius of a walk order, metres.
const ARRIVAL_RADIUS: f32 = 0.6;
/// How far short of where it was sent a unit may stop, metres: the pathfinder calls an agent that a
/// crowd holds back (nearly stopped, no progress for half a second) arrived within 2.5 arrival
/// radii of its last waypoint (`gizmo_ai::NavAgent::arrival_radius`).
pub(super) const ARRIVAL_SLACK: f32 = ARRIVAL_RADIUS * 2.5;
/// How hard an agent turns toward its route; high, so units do not drift past corners.
const STEERING: f32 = 12.0;
/// Neighbours of the same side closer than this push each other apart, metres; the same for every
/// unit. Only one's own units are pushed off (the engine's separation group, the owner), so a unit
/// never pushes off the enemy it fights. Riders spaced by their bodies (2.3 m) ride into each other
/// less, but a spread squadron beats the spearmen of the combat check — a balance change, left to
/// the owner's play (tried 2026-12-01, docs/playtest.md).
const SEPARATION_RADIUS: f32 = 1.0;
const SEPARATION_WEIGHT: f32 = 1.5;
/// A ship keeps this many of its body radii from its own fleet's other ships, centre to centre,
/// while it sails, and stands aside its body's breadth for one sailing into it: a hull is longer
/// than its body (the reach its blows count from) is wide. With the soldiers' metre a fleet sent
/// at one target sailed into one heap of hulls and sails (the showcase's ships, 2026-12-09). Land
/// units keep the metre: spaced by their bodies the fights change (above), the owner's to weigh.
const SHIP_SPACING: f32 = 2.5;

/// Puts a unit on the ground at `at` (y is ignored). The world must have been through [`super::setup`].
pub(super) fn spawn(world: &mut World, def: &UnitDef, owner: PlayerId, at: Vec3) -> SimId {
    let id = world
        .get_resource::<SimIndex>()
        .expect("sim::setup inserts the SimIndex")
        .peek();
    let entity = body(world, def, owner, at, id);
    world
        .get_resource_mut::<SimIndex>()
        .expect("checked above")
        .insert(entity)
}

/// Puts back on the ground at `at` a unit that left it under `id` (out of shelter), fresh but for
/// what the caller restores.
pub(super) fn respawn(
    world: &mut World,
    def: &UnitDef,
    owner: PlayerId,
    at: Vec3,
    id: SimId,
) -> Entity {
    let entity = body(world, def, owner, at, id);
    world
        .get_resource_mut::<SimIndex>()
        .expect("sim::setup inserts the SimIndex")
        .restore(id, entity);
    entity
}

fn body(world: &mut World, def: &UnitDef, owner: PlayerId, at: Vec3, id: SimId) -> Entity {
    let at = Vec3::new(at.x, 0.0, at.z);
    // Replans spread by the unit's own id, not its entity's: entity ids depend on what else the
    // process spawned (views, effects), and the simulation must not. Standing, it steps aside for
    // a unit walking through and comes back: a block that has formed up does not wall in the ones
    // still coming to their places. It carries its owner's key: their gates open for it.
    let mut agent = NavAgent::new(
        super::modifiers::unit_speed(world, owner, &def.id).unwrap_or(def.speed),
        STEERING,
        ARRIVAL_RADIUS,
    )
    .with_separation(SEPARATION_RADIUS, SEPARATION_WEIGHT)
    .with_separation_group(u32::from(owner.0))
    .with_phase_key(id.0)
    .yielding();
    agent.pass_key = Some(super::building::gate_key(owner));
    agent.road_affinity = def.road_affinity.unwrap_or(1.0);
    agent.road_bonus = super::modifiers::road_bonus(world, owner, &def.id);
    // A ship sails the water its draught allows, apart from its fleet's others; everything else
    // walks.
    agent.travel = def.travel();
    if def.water.is_some() {
        agent.radius = def.radius;
        agent.separation_radius = def.radius * SHIP_SPACING;
    }
    let entity = world.spawn_bundle((
        Transform::new(at),
        GlobalTransform::default(),
        Velocity::default(),
        SimUnit {
            id,
            owner,
            kind: def.id.clone(),
        },
        PrevPosition(at),
    ));
    // A unit on rails is moved by its owner's rail traffic (`super::rails`), not by an agent.
    if !def.rails {
        world.add_component(entity, agent);
    }
    world.add_component(
        entity,
        Health::full(super::modifiers::max_hp(world, owner, &def.id).unwrap_or(def.hp)),
    );
    if let Some(carry) = def.carry {
        world.add_component(entity, Worker::new(carry));
    }
    if let Some(haul) = def.haul {
        world.add_component(
            entity,
            super::haul::Hauler::new(
                haul,
                def.load_time.unwrap_or(0.0),
                def.unload_time.unwrap_or(0.0),
            ),
        );
    }
    if let Some(c) = combat::new_combat(def, at) {
        world.add_component(entity, c);
    }
    entity
}
