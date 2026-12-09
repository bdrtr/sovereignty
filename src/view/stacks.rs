//! What the Industrial Age breathes out: coal smoke from a finished factory's stack and from a
//! foundry's two chimneys while it casts or researches, steam from a locomotive's stack and smoke
//! from a steam frigate's funnel while they move. Only what the viewer sees breathes: their own, and
//! another player's in sight; a ghost (a building as last seen) does not, so nothing is told of it.
//!
//! Each breathes from the stacks of the model it is drawn with: a nation's own factory and foundry
//! have theirs where its builder put them (`TOPS`, measured on the exported models).
//!
//! The engine's emitters read their entity's own transform, so each stack is an entity of its own at
//! a world position, moved with a moving thing every frame. Its particles rise: their share of the
//! particle system's gravity is negative (`ParticleEmitter::gravity_scale`).

use std::collections::BTreeMap;

use gizmo::core::component::IsHidden;
use gizmo::prelude::*;
use gizmo::renderer::components::ParticleEmitter;

use crate::sim::{Construction, PrevPosition, ProductionQueue, SimBuilding, SimId, SimIndex, SimUnit};

/// How far a unit must have gone in a step to breathe (it stands otherwise), metres.
const MOVING: f32 = 0.02;

/// When a stack breathes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum When {
    /// A finished building, always.
    Finished,
    /// A finished building with something in its queue.
    Working,
    /// A unit while it moves.
    Moving,
}

/// What comes out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Breath {
    Smoke,
    Steam,
}

/// A kind that breathes, when and what.
struct Breather {
    kind: &'static str,
    when: When,
    breath: Breath,
}

const BREATHERS: [Breather; 4] = [
    Breather { kind: "factory", when: When::Finished, breath: Breath::Smoke },
    Breather { kind: "foundry", when: When::Working, breath: Breath::Smoke },
    Breather { kind: "steam_locomotive", when: When::Moving, breath: Breath::Steam },
    Breather { kind: "steam_frigate", when: When::Moving, breath: Breath::Smoke },
];

fn breather_of(kind: &str) -> Option<&'static Breather> {
    BREATHERS.iter().find(|b| b.kind == kind)
}

/// The tops of a breathing model's stacks, metres (x to its right, y up, z to its front), measured
/// on the exported model (`assets/models/`; Blender's `(x, y, z)` is `(x, z, -y)` here, and a
/// nation's building is centred on its footprint by its bounds): the shared model by its kind, a
/// nation's own as `<nation>/<kind>`. Each nation's stacks stand where its builder put them.
const TOPS: [(&str, &[Vec3]); 12] = [
    ("factory", &[Vec3::new(2.7, 9.28, -2.9)]),
    ("ottoman/factory", &[Vec3::new(2.78, 9.85, -2.77)]),
    ("byzantine/factory", &[Vec3::new(2.84, 9.85, -2.97)]),
    ("england/factory", &[Vec3::new(3.15, 10.7, -2.74)]),
    ("mongol/factory", &[Vec3::new(2.83, 9.25, -2.99)]),
    ("foundry", &[Vec3::new(-2.4, 6.65, -2.6), Vec3::new(2.4, 6.65, -2.6)]),
    ("ottoman/foundry", &[Vec3::new(-3.0, 6.3, -3.15), Vec3::new(3.0, 6.3, -3.15)]),
    ("byzantine/foundry", &[Vec3::new(-2.9, 6.82, -2.92), Vec3::new(3.1, 6.82, -2.92)]),
    ("england/foundry", &[Vec3::new(-2.88, 8.75, -2.82), Vec3::new(0.63, 8.75, -2.82)]),
    ("mongol/foundry", &[Vec3::new(-2.6, 6.1, -3.03), Vec3::new(2.6, 6.1, -3.03)]),
    ("steam_locomotive", &[Vec3::new(0.0, 2.8, 1.7)]),
    ("steam_frigate", &[Vec3::new(0.0, 3.5, 0.0)]),
];

/// The tops of the stacks of the model `look` is drawn with (the shared model's without the
/// models, headless); none for a model not measured.
fn tops_of(world: &World, look: &super::models::Look) -> &'static [Vec3] {
    let model = super::models::drawn(world, look).unwrap_or_else(|| look.kind.clone());
    TOPS.iter().find(|(m, _)| *m == model).map_or(&[], |(_, tops)| tops)
}

/// The stacks breathing now and their emitters (a resource), by the thing's id and the stack's
/// place in its list.
#[derive(Default)]
pub(super) struct Breathing(BTreeMap<(SimId, usize), Entity>);

/// Starts the stacks that breathe now, moves those that go on with their thing, and stops the rest.
pub(super) fn update(world: &mut World) {
    let mut breathing = world.remove_resource::<Breathing>().unwrap_or_default();
    let now = breathing_now(world);
    let out: Vec<(SimId, usize)> = breathing.0.keys().filter(|k| !now.contains_key(k)).copied().collect();
    for key in out {
        if let Some(e) = breathing.0.remove(&key).and_then(|e| world.live(e)) {
            world.despawn(e);
        }
    }
    for (key, (at, breath)) in now {
        match breathing.0.get(&key).and_then(|e| world.live(*e)) {
            Some(e) => {
                if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(e) {
                    t.position = at;
                }
            }
            None => {
                let emitter = match breath {
                    Breath::Smoke => smoke(),
                    Breath::Steam => steam(),
                };
                let e = world.spawn_bundle((Transform::new(at), GlobalTransform::default(), emitter));
                tracing::trace!(id = key.0 .0, stack = key.1, ?breath, "a stack breathes");
                breathing.0.insert(key, e);
            }
        }
    }
    world.insert_resource(breathing);
}

/// Every stack that breathes now: where its top is in the world, and what comes out.
fn breathing_now(world: &World) -> BTreeMap<(SimId, usize), (Vec3, Breath)> {
    let mut now = BTreeMap::new();
    let Some(index) = world.get_resource::<SimIndex>() else { return now };
    let buildings = world.query::<(&SimBuilding, &Transform)>();
    let units = world.query::<(&SimUnit, &Transform, &PrevPosition)>();
    let sites = world.query::<&Construction>();
    let queues = world.query::<&ProductionQueue>();
    let hidden = world.query::<&IsHidden>();
    let places = world.query::<&Transform>();
    for (id, e) in index.iter() {
        let (breather, tops, at, heading) = if let Some((b, t)) = buildings.get(e) {
            let Some(breather) = breather_of(&b.kind) else { continue };
            let working = match breather.when {
                When::Working => queues.get(e).is_some_and(|q| !q.items.is_empty()),
                _ => true,
            };
            if sites.get(e).is_some() || !working || !super::fog::current(world, e) {
                continue;
            }
            (breather, tops_of(world, &super::models::Look::building(world, e, b)), t.position, 0.0)
        } else if let Some((u, t, prev)) = units.get(e) {
            let Some(breather) = breather_of(&u.kind) else { continue };
            let Some((view, _)) = super::view_of(world, id) else { continue };
            if t.position.distance(prev.0) <= MOVING || hidden.get(view).is_some() {
                continue;
            }
            let Some(drawn) = places.get(view).map(|t| t.position) else { continue };
            (breather, tops_of(world, &super::models::Look::unit(world, u)), drawn, super::models::heading_of(world, view).unwrap_or(0.0))
        } else {
            continue;
        };
        for (i, top) in tops.iter().enumerate() {
            now.insert((id, i), (top_at(at, heading, *top), breather.breath));
        }
    }
    now
}

/// Where a stack's `top` (in its model) is in the world, for a thing at `at` facing `heading`
/// (radians about Y from +Z).
fn top_at(at: Vec3, heading: f32, top: Vec3) -> Vec3 {
    at + Quat::from_rotation_y(heading) * top
}

/// Coal smoke: dark, slow, long-lived, swelling and paling as it climbs and drifts.
fn smoke() -> ParticleEmitter {
    let mut e = ParticleEmitter::new();
    e.spawn_rate = 8.0;
    e.initial_velocity = Vec3::new(0.5, 1.6, 0.15);
    e.velocity_randomness = 0.3;
    e.gravity_scale = -0.12;
    e.lifespan = 5.0;
    e.lifespan_randomness = 1.0;
    e.size_start = 1.2;
    e.size_end = 4.8;
    e.color_start = Vec4::new(0.14, 0.13, 0.12, 0.85);
    e.color_end = Vec4::new(0.4, 0.39, 0.38, 0.0);
    e
}

/// Steam: a white plume, dense at the stack, billowing up, swelling and thinning, gone in about
/// two thirds of a second. Thick enough that a locomotive at speed (some 18 m/s) leaves one cloud
/// behind it, not a string of balls (its puffs half a metre apart, each half clear, so they
/// merge), and short-lived enough that the cloud is some 11 m, not a ribbon down the line (it
/// lived 1.1 s, 20 m, before 2026-12-09): a particle is left where it was born, nothing carries
/// the engine's speed on.
fn steam() -> ParticleEmitter {
    let mut e = ParticleEmitter::new();
    e.spawn_rate = 40.0;
    e.initial_velocity = Vec3::new(0.6, 3.6, 0.2);
    e.velocity_randomness = 0.5;
    e.gravity_scale = -0.1;
    e.lifespan = 0.62;
    e.lifespan_randomness = 0.2;
    e.size_start = 0.8;
    e.size_end = 3.4;
    e.color_start = Vec4::new(0.93, 0.93, 0.92, 0.45);
    e.color_end = Vec4::new(0.97, 0.97, 0.97, 0.0);
    e
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use crate::sim::{setup, Job, PlayerId, Scenario, TOWN_CENTER};
    use crate::view::Viewer;

    fn duel() -> World {
        let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        data.rules.waves.clear();
        let mut world = World::new();
        setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
        world.insert_resource(Viewer { player: PlayerId(0) });
        world
    }

    fn stacks(world: &World) -> usize {
        world.get_resource::<Breathing>().map_or(0, |b| b.0.len())
    }

    fn town_center(world: &World, player: u8) -> Vec2 {
        world.query::<(&SimBuilding, &Transform)>().iter().find(|(b, _)| b.kind == TOWN_CENTER && b.owner == PlayerId(player)).map(|(_, t)| Vec2::new(t.position.x, t.position.z)).expect("a town center")
    }

    /// A building of `kind` for `player` near their town center, finished.
    fn raise(world: &mut World, kind: &str, player: u8) -> Entity {
        let def = world.get_resource::<GameData>().unwrap().buildings.get(kind).cloned().expect("in the data");
        let near = town_center(world, player);
        (0..40)
            .find_map(|i| {
                let a = i as f32 * 0.7;
                crate::sim::spawn_building_for_tests(world, &def, PlayerId(player), near + Vec2::new(a.cos(), a.sin()) * (16.0 + i as f32))
            })
            .expect("room for it")
    }

    #[test]
    fn a_finished_factory_smokes_a_foundry_only_while_it_works_and_only_where_the_viewer_sees() {
        let mut world = duel();
        let factory = raise(&mut world, "factory", 0);
        update(&mut world);
        assert_eq!(stacks(&world), 1, "the factory's stack");
        let (top, factory_at) = {
            let e = *world.get_resource::<Breathing>().unwrap().0.values().next().unwrap();
            (world.query::<&Transform>().get(e).unwrap().position, world.query::<&Transform>().get(factory).unwrap().position)
        };
        assert!(top.y > 8.0 && Vec2::new(top.x - factory_at.x, top.z - factory_at.z).length() < 5.0, "at the top of its stack: {top:?} over {factory_at:?}");

        world.add_component(factory, Construction { work_done: 1, work_total: 10 });
        update(&mut world);
        assert_eq!(stacks(&world), 0, "going up, it does not smoke");
        world.remove_component::<Construction>(factory);

        let foundry = raise(&mut world, "foundry", 0);
        update(&mut world);
        assert_eq!(stacks(&world), 1, "an idle foundry does not smoke");
        world.query_mut::<&mut ProductionQueue>().get_mut(foundry).expect("a foundry trains").items.push_back(Job::Unit("cannon".into()));
        update(&mut world);
        assert_eq!(stacks(&world), 3, "casting, both its chimneys smoke");

        raise(&mut world, "factory", 1);
        update(&mut world);
        assert_eq!(stacks(&world), 3, "the rival's factory, out of sight, shows nothing");

        world.despawn(factory);
        update(&mut world);
        assert_eq!(stacks(&world), 2, "gone, its smoke stops");
        assert_eq!(world.query::<&ParticleEmitter>().iter().count(), 2, "and its emitter is gone");
    }

    #[test]
    fn a_locomotive_steams_while_it_moves_and_not_when_it_stands() {
        let mut world = duel();
        let def = world.get_resource::<GameData>().unwrap().unit("steam_locomotive").cloned().expect("in the data");
        let at = town_center(&world, 0) + Vec2::new(12.0, 0.0);
        let id = crate::sim::spawn_unit_for_tests(&mut world, &def, PlayerId(0), at);
        let draw = |world: &mut World| {
            crate::view::sync(world, 0.05);
            world.apply_commands();
            update(world);
        };
        draw(&mut world);
        assert_eq!(stacks(&world), 0, "standing, no steam");

        // A step's run along +z (off the rails it would not go: the move is given by hand).
        let e = world.get_resource::<SimIndex>().unwrap().entity(id).unwrap();
        let from = Vec3::new(at.x, 0.0, at.y);
        world.query_mut::<&mut Transform>().get_mut(e).unwrap().position = from + Vec3::Z * 0.7;
        world.query_mut::<&mut PrevPosition>().get_mut(e).unwrap().0 = from;
        draw(&mut world);
        let breathing = world.get_resource::<Breathing>().unwrap().0.clone();
        assert_eq!(breathing.keys().copied().collect::<Vec<_>>(), vec![(id, 0)], "moving, its stack steams");
        let steam = world.query::<&Transform>().get(breathing[&(id, 0)]).unwrap().position;
        assert!(steam.y > 2.0 && steam.distance(from) < 4.5, "over the boiler: {steam:?}");

        world.query_mut::<&mut PrevPosition>().get_mut(e).unwrap().0 = from + Vec3::Z * 0.7;
        draw(&mut world);
        assert_eq!(stacks(&world), 0, "stopped, the steam stops");
    }

    /// Every model of a kind that breathes, the shared one and each nation's, has its stacks
    /// measured; and every measured one is a model that is there.
    #[test]
    fn every_breathing_model_has_its_stacks_measured() {
        let dir = crate::data::root().join("assets/models");
        let mut found = Vec::new();
        for folder in std::fs::read_dir(&dir).expect("the models").filter_map(|e| e.ok()).filter(|e| e.path().is_dir()) {
            let folder = folder.file_name().to_string_lossy().into_owned();
            for b in &BREATHERS {
                if dir.join(&folder).join(format!("{}.glb", b.kind)).exists() {
                    found.push(if folder == "blockout" { b.kind.to_string() } else { format!("{folder}/{}", b.kind) });
                }
            }
        }
        found.sort();
        let mut measured: Vec<String> = TOPS.iter().map(|(m, _)| m.to_string()).collect();
        measured.sort();
        assert_eq!(found, measured, "the models that breathe, and those whose stacks are measured");
    }

    /// A nation's own factory smokes from its own stack, not the shared model's.
    #[test]
    fn a_nations_factory_smokes_from_its_own_stack() {
        let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        data.rules.waves.clear();
        let mut world = World::new();
        let nations = ["england".to_string(), "mongol".to_string()];
        setup(&mut world, data, &Scenario::test_duel().with_nations(&nations)).expect("the duel sets up");
        world.insert_resource(Viewer { player: PlayerId(0) });
        world.insert_resource(super::super::Models::load(&crate::data::root().join("assets/models"), ["england", "mongol"]));
        let factory = raise(&mut world, "factory", 0);
        update(&mut world);
        let e = *world.get_resource::<Breathing>().unwrap().0.values().next().expect("it smokes");
        let smoke = world.query::<&Transform>().get(e).unwrap().position;
        let at = world.query::<&Transform>().get(factory).unwrap().position;
        let own = TOPS.iter().find(|(m, _)| *m == "england/factory").unwrap().1[0];
        assert!(smoke.distance(at + own) < 1e-4, "from the English mill's square chimney: {smoke:?}, the building at {at:?}");
    }

    #[test]
    fn a_stack_turns_with_what_it_is_on() {
        let top = Vec3::new(0.0, 2.8, 1.7);
        let at = Vec3::new(10.0, 0.0, 10.0);
        assert!(top_at(at, 0.0, top).distance(Vec3::new(10.0, 2.8, 11.7)) < 1e-5, "facing +z, the stack ahead is to +z");
        assert!(top_at(at, std::f32::consts::FRAC_PI_2, top).distance(Vec3::new(11.7, 2.8, 10.0)) < 1e-5, "facing +x, it is to +x");
    }
}
