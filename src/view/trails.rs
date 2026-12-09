//! What follows a moving thing: a short pale trail behind every arrow (and a musket's ball, a stone),
//! a grey wake of powder smoke behind a cannon's ball, and dust kicked up behind
//! what is heavy on its feet or its wheels — riders, siege engines, carts and caravans — while it
//! moves (design document, section 13: "toz"). A trail is an emitter on the thing's view (its root,
//! at a world position, as the engine's emitters want); it runs only while the thing is shown —
//! nothing of a hidden rider's dust gives it away — and, for dust, only while it moves, and stops
//! when it is dead.

use gizmo::core::component::IsHidden;
use gizmo::prelude::*;
use gizmo::renderer::components::ParticleEmitter;

use super::SimView;
use crate::data::GameData;
use crate::sim::PrevPosition;

/// The unit tags whose units raise dust as they move.
const DUSTY: [&str; 4] = ["cavalry", "siege", "caravan", "carrier"];
/// How far a unit must have gone in a step to raise dust, metres (it stands otherwise).
const MOVING: f32 = 0.02;

/// What kind of trail an emitter on a view is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Trail {
    Arrow,
    Smoke,
    Dust,
}
gizmo::core::impl_component!(Trail);

/// Whether a unit of `kind` raises dust.
pub(super) fn dusty(data: &GameData, kind: &str) -> bool {
    data.unit(kind)
        .is_some_and(|u| u.tags.iter().any(|t| DUSTY.contains(&t.as_str())))
}

/// The trail of an arrow, or the dust of a unit that raises it, on view `root`.
pub(super) fn attach(world: &mut World, root: Entity, trail: Trail) {
    let emitter = match trail {
        Trail::Arrow => arrow(),
        Trail::Smoke => smoke(),
        Trail::Dust => dust(),
    };
    if let Some(root) = world.live(root) {
        world.add_component(root, emitter);
        world.add_component(root, trail);
    }
}

/// Every trail on or off for this frame: shown, and (dust) moving and alive.
pub(super) fn update(world: &mut World) {
    let switch: Vec<(Entity, bool)> = {
        let hidden = world.query::<&IsHidden>();
        let moved = world.query::<(&Transform, &PrevPosition)>();
        world
            .query::<(Entity, &SimView, &Trail, &ParticleEmitter)>()
            .iter()
            .filter_map(|(view, v, trail, e)| {
                let shown = hidden.get(view).is_none();
                let on = shown
                    && match trail {
                        Trail::Arrow | Trail::Smoke => true,
                        Trail::Dust => moved
                            .get(v.sim)
                            .is_some_and(|(t, p)| t.position.distance(p.0) > MOVING),
                    };
                (on != e.is_active).then_some((view, on))
            })
            .collect()
    };
    let mut emitters = world.query_mut::<&mut ParticleEmitter>();
    for (view, on) in switch {
        if let Some(mut e) = emitters.get_mut(view) {
            e.is_active = on;
        }
    }
}

/// A short pale trail behind an arrow.
fn arrow() -> ParticleEmitter {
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

/// A cannon's ball: a wake of its powder's smoke, longer and greyer than an arrow's, swelling as it
/// hangs.
fn smoke() -> ParticleEmitter {
    let mut e = ParticleEmitter::new();
    e.spawn_rate = 50.0;
    e.initial_velocity = Vec3::ZERO;
    e.velocity_randomness = 0.15;
    e.lifespan = 0.6;
    e.lifespan_randomness = 0.1;
    e.size_start = 0.5;
    e.size_end = 1.4;
    e.color_start = Vec4::new(0.82, 0.82, 0.8, 0.6);
    e.color_end = Vec4::new(0.8, 0.8, 0.78, 0.0);
    e
}

/// Dust at the feet or the wheels: low, slow, swelling and fading, the dry ground's tan. Off until
/// the unit moves.
fn dust() -> ParticleEmitter {
    let mut e = ParticleEmitter::new();
    e.spawn_rate = 14.0;
    e.local_offset = Vec3::new(0.0, 0.25, 0.0);
    e.initial_velocity = Vec3::new(0.0, 0.5, 0.0);
    e.velocity_randomness = 0.6;
    e.lifespan = 0.9;
    e.lifespan_randomness = 0.25;
    e.size_start = 0.7;
    e.size_end = 1.9;
    e.color_start = Vec4::new(0.56, 0.47, 0.33, 0.65);
    e.color_end = Vec4::new(0.62, 0.55, 0.42, 0.0);
    e.is_active = false;
    e
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{
        setup, step, Command, CommandKind, CommandQueue, PlayerId, Scenario, SimClock, SimUnit,
    };
    use crate::view::{view_of, Viewer};

    #[test]
    fn a_rider_raises_dust_while_it_moves_and_not_when_it_stands_a_villager_never() {
        let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        data.rules.waves.clear();
        let rider = data
            .units
            .values()
            .find(|u| u.tags.iter().any(|t| t == "cavalry"))
            .map(|u| u.id.clone())
            .expect("a rider");
        assert!(dusty(&data, &rider));
        let villager = data
            .units
            .values()
            .find(|u| u.tags.iter().any(|t| t == "villager"))
            .map(|u| u.id.clone())
            .expect("a villager");
        assert!(!dusty(&data, &villager));
        let mut world = World::new();
        setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
        world.insert_resource(Viewer {
            player: PlayerId(0),
        });
        let at = world
            .query::<(&SimUnit, &Transform)>()
            .iter()
            .find(|(u, _)| u.owner == PlayerId(0))
            .map(|(_, t)| Vec2::new(t.position.x, t.position.z))
            .unwrap();
        let id =
            crate::sim::spawn_for_test(&mut world, &rider, PlayerId(0), at + Vec2::new(4.0, 0.0));
        let draw = |world: &mut World| {
            crate::view::sync(world, 0.05);
            world.apply_commands();
        };
        draw(&mut world);
        let active = |world: &World| {
            let (view, _) = view_of(world, id).expect("the rider has a view");
            world
                .query::<&ParticleEmitter>()
                .get(view)
                .map(|e| e.is_active)
        };
        assert_eq!(active(&world), Some(false), "standing, no dust");

        let step_now = world.get_resource::<SimClock>().unwrap().step;
        world
            .get_resource_mut::<CommandQueue>()
            .unwrap()
            .push(Command {
                player: PlayerId(0),
                step: step_now,
                kind: CommandKind::Move {
                    units: vec![id],
                    to: at + Vec2::new(30.0, 0.0),
                },
            });
        for _ in 0..4 {
            step(&mut world);
        }
        draw(&mut world);
        assert_eq!(active(&world), Some(true), "riding, dust");

        let villagers: Vec<Entity> = world
            .query::<(Entity, &SimUnit)>()
            .iter()
            .filter(|(_, u)| u.kind == villager)
            .map(|(e, _)| e)
            .collect();
        let views: Vec<Entity> = world
            .query::<(Entity, &SimView)>()
            .iter()
            .filter(|(_, v)| villagers.contains(&v.sim))
            .map(|(e, _)| e)
            .collect();
        assert!(
            !views.is_empty()
                && views
                    .iter()
                    .all(|v| world.query::<&Trail>().get(*v).is_none()),
            "a villager's view has no dust to raise"
        );
    }
}
