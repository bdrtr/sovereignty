//! Small effects drawn from what the simulation did, never fed back into it: a spark where a blow
//! or an arrow lands (a unit's or a building's hit points went down since the last frame), and a
//! short trail behind every arrow.

use std::collections::BTreeMap;

use gizmo::prelude::*;
use gizmo::renderer::components::ParticleEmitter;

use crate::sim::{Health, SimBuilding, SimClock, SimId, SimUnit, HZ};

/// Where a spark appears on a unit: about its chest, metres.
const CHEST: f32 = 1.3;
/// How long an effect's emitter stays, seconds (its particles live less).
const LINGER_S: u64 = 1;

/// Each object's hit points as last seen (a resource).
#[derive(Default)]
pub(super) struct SeenHealth(BTreeMap<SimId, f32>);

/// An effect's emitter, removed at simulation step `until`.
#[derive(Clone, Copy, Debug)]
struct Fades {
    until: u64,
}
gizmo::core::impl_component!(Fades);

/// Sparks where hit points went down since the last call; old emitters removed.
pub(super) fn update(world: &mut World) {
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let mut seen = world.remove_resource::<SeenHealth>().unwrap_or_default();
    let mut hits: Vec<(Vec3, bool)> = Vec::new();
    let mut alive = BTreeMap::new();
    for (unit, health, t) in world.query::<(&SimUnit, &Health, &Transform)>().iter() {
        if seen.0.get(&unit.id).is_some_and(|&before| health.hp < before) {
            hits.push((t.position + Vec3::Y * CHEST, true));
        }
        alive.insert(unit.id, health.hp);
    }
    for (b, health, t) in world.query::<(&SimBuilding, &Health, &Transform)>().iter() {
        if seen.0.get(&b.id).is_some_and(|&before| health.hp < before) {
            hits.push((t.position + Vec3::Y * 1.5, false));
        }
        alive.insert(b.id, health.hp);
    }
    seen.0 = alive;
    world.insert_resource(seen);
    for (at, on_unit) in hits {
        world.spawn_bundle((Transform::new(at), GlobalTransform::default(), spark(on_unit), Fades { until: now + LINGER_S * u64::from(HZ) }));
    }
    let gone: Vec<Entity> = world.query::<(Entity, &Fades)>().iter().filter(|(_, f)| f.until <= now).map(|(e, _)| e).collect();
    for e in gone {
        if let Some(e) = world.live(e) {
            world.despawn(e);
        }
    }
}

/// A burst of sparks: warm on a unit (steel on flesh), dusty on a building (timber and plaster).
fn spark(on_unit: bool) -> ParticleEmitter {
    let colour = if on_unit { Vec4::new(1.0, 0.55, 0.12, 1.0) } else { Vec4::new(0.55, 0.45, 0.33, 1.0) };
    let mut e = ParticleEmitter::one_shot(if on_unit { 8 } else { 10 });
    e.initial_velocity = Vec3::new(0.0, 1.2, 0.0);
    e.velocity_randomness = if on_unit { 2.5 } else { 1.5 };
    e.lifespan = if on_unit { 0.3 } else { 0.6 };
    e.lifespan_randomness = 0.1;
    // Sized for the game camera, about 30 m away: smaller reads as a few loose pixels.
    e.size_start = if on_unit { 1.0 } else { 1.4 };
    e.size_end = 0.0;
    e.color_start = colour;
    e.color_end = Vec4::new(colour.x, colour.y * 0.6, colour.z * 0.4, 0.0);
    e
}

/// A short pale trail behind an arrow (an emitter on its view).
pub(super) fn arrow_trail() -> ParticleEmitter {
    let mut e = ParticleEmitter::new();
    e.spawn_rate = 40.0;
    e.initial_velocity = Vec3::ZERO;
    e.velocity_randomness = 0.05;
    e.lifespan = 0.22;
    e.lifespan_randomness = 0.03;
    e.size_start = 0.4;
    e.size_end = 0.0;
    e.color_start = Vec4::new(0.95, 0.93, 0.85, 0.7);
    e.color_end = Vec4::new(0.95, 0.93, 0.85, 0.0);
    e
}
