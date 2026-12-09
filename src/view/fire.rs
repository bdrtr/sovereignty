//! Buildings on fire (design document, section 13: "%33 canda bina yangını"): a building in its
//! last damage state ([`super::models::damage_of`] 2, below a third of its hit points) burns —
//! flames low on it and smoke rising high — until it is repaired above that or falls. A larger
//! building burns in more places. Only what the viewer sees burns: their own, and another
//! player's in sight; a ghost (a building as last seen) does not, so nothing is told of it.
//!
//! The engine's emitters read their entity's own transform, so each fire is an entity of its own
//! at a world position, not a child of the building's view.

use std::collections::BTreeMap;

use gizmo::prelude::*;
use gizmo::renderer::components::ParticleEmitter;

use crate::sim::{SimBuilding, SimId, SimIndex};

/// How high on a building its flames stand, as a share of its placeholder height.
const FLAME_AT: f32 = 0.55;
/// Footprint (its longer side, metres) up to which a building burns in one place; one more place
/// for every further this many metres, up to [`MOST_FIRES`].
const ONE_FIRE_UP_TO: f32 = 5.0;
const MOST_FIRES: usize = 3;

/// The burning buildings and their fires' emitters (a resource).
#[derive(Default)]
pub(super) struct Burning(BTreeMap<SimId, Vec<Entity>>);

/// Lights the fires of the buildings that burn now and puts out those of the ones that no longer
/// do (repaired, fallen, or out of the viewer's sight).
pub(super) fn update(world: &mut World) {
    let mut burning = world.remove_resource::<Burning>().unwrap_or_default();
    let now: BTreeMap<SimId, (Vec3, Vec2)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            world.insert_resource(burning);
            return;
        };
        let buildings = world.query::<(&SimBuilding, &Transform)>();
        index
            .iter()
            .filter_map(|(id, e)| {
                buildings
                    .get(e)
                    .map(|(b, t)| (id, e, b.footprint, t.position))
            })
            .filter(|&(_, e, _, _)| {
                super::models::damage_of(world, e) == 2 && super::fog::current(world, e)
            })
            .map(|(id, _, footprint, at)| (id, (at, footprint)))
            .collect()
    };
    let out: Vec<SimId> = burning
        .0
        .keys()
        .filter(|id| !now.contains_key(id))
        .copied()
        .collect();
    for id in out {
        for e in burning.0.remove(&id).unwrap_or_default() {
            if let Some(e) = world.live(e) {
                world.despawn(e);
            }
        }
    }
    for (id, (at, footprint)) in now {
        if burning.0.contains_key(&id) {
            continue;
        }
        let height = super::placeholder::building_height(footprint);
        let fires: Vec<Entity> = places(id, footprint)
            .into_iter()
            .flat_map(|p| {
                let base = Vec3::new(at.x + p.x, at.y + height * FLAME_AT, at.z + p.y);
                [(base, flames()), (base + Vec3::Y * 0.8, smoke())]
            })
            .map(|(where_, emitter)| {
                world.spawn_bundle((Transform::new(where_), GlobalTransform::default(), emitter))
            })
            .collect();
        tracing::trace!(id = id.0, fires = fires.len() / 2, "building on fire");
        burning.0.insert(id, fires);
    }
    world.insert_resource(burning);
}

/// Where on a building of `footprint` its fires are, from its centre: one on a small building, a
/// few spread over a large one, each building's own (by its id).
fn places(id: SimId, footprint: Vec2) -> Vec<Vec2> {
    let longer = footprint.max_element();
    let n =
        (1 + ((longer - ONE_FIRE_UP_TO).max(0.0) / ONE_FIRE_UP_TO).ceil() as usize).min(MOST_FIRES);
    if n == 1 {
        return vec![Vec2::ZERO];
    }
    let turn = (id.0 % 7) as f32 * 0.9;
    (0..n)
        .map(|i| {
            let a = turn + i as f32 * std::f32::consts::TAU / n as f32;
            Vec2::new(a.cos() * footprint.x, a.sin() * footprint.y) * 0.28
        })
        .collect()
}

/// Flames: short-lived, quick, small tongues of orange going to red. Few and small: the
/// particles give off their own light and blend over each other, and many large ones wash out to
/// one pale glow.
fn flames() -> ParticleEmitter {
    let mut e = ParticleEmitter::new();
    e.spawn_rate = 20.0;
    e.initial_velocity = Vec3::new(0.0, 2.6, 0.0);
    e.velocity_randomness = 0.7;
    e.lifespan = 0.5;
    e.lifespan_randomness = 0.15;
    e.size_start = 0.75;
    e.size_end = 0.1;
    e.color_start = Vec4::new(0.95, 0.34, 0.04, 0.85);
    e.color_end = Vec4::new(0.55, 0.06, 0.01, 0.0);
    e
}

/// Smoke: slow, long-lived, swelling as it rises and thinning out. It rises on its own (a negative
/// share of the particles' gravity): thrown up at 2.2 m/s under the whole of it, as it was until
/// 2026-12-08, it fell back into the building within a quarter of a second.
fn smoke() -> ParticleEmitter {
    let mut e = ParticleEmitter::new();
    e.spawn_rate = 12.0;
    e.initial_velocity = Vec3::new(0.4, 2.2, 0.15);
    e.velocity_randomness = 0.5;
    e.gravity_scale = -0.12;
    e.lifespan = 3.4;
    e.lifespan_randomness = 0.6;
    e.size_start = 1.0;
    e.size_end = 3.8;
    e.color_start = Vec4::new(0.13, 0.12, 0.11, 0.8);
    e.color_end = Vec4::new(0.32, 0.3, 0.29, 0.0);
    e
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use crate::sim::{setup, Health, Scenario, TOWN_CENTER};
    use crate::view::Viewer;

    fn duel() -> World {
        let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        data.rules.waves.clear();
        let mut world = World::new();
        setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
        world.insert_resource(Viewer {
            player: crate::sim::PlayerId(0),
        });
        world
    }

    fn fires(world: &World) -> usize {
        world
            .get_resource::<Burning>()
            .map_or(0, |b| b.0.values().map(Vec::len).sum())
    }

    #[test]
    fn a_building_below_a_third_of_its_hit_points_burns_until_it_is_repaired_and_only_where_the_viewer_sees(
    ) {
        let mut world = duel();
        let (mine, theirs): (Vec<_>, Vec<_>) = world
            .query::<(Entity, &SimBuilding)>()
            .iter()
            .filter(|(_, b)| b.kind == TOWN_CENTER)
            .map(|(e, b)| (e, b.owner))
            .partition(|(_, o)| o.0 == 0);
        let (mine, theirs) = (mine[0].0, theirs[0].0);
        let set = |world: &mut World, e: Entity, share: f32| {
            let mut q = world.query_mut::<&mut Health>();
            let mut h = q.get_mut(e).unwrap();
            h.hp = h.max * share;
        };
        update(&mut world);
        assert_eq!(fires(&world), 0, "whole, nothing burns");

        set(&mut world, mine, 0.5);
        update(&mut world);
        assert_eq!(
            fires(&world),
            0,
            "at half, it smokes in its model but does not burn"
        );

        set(&mut world, mine, 0.3);
        set(&mut world, theirs, 0.3);
        update(&mut world);
        let burning = world.get_resource::<Burning>().unwrap().0.keys().count();
        assert_eq!(
            burning, 1,
            "the viewer's own burns; the rival's, out of sight, does not show"
        );
        let n = fires(&world);
        assert!(
            n > 2 && n.is_multiple_of(2),
            "flames and smoke in each place, a town center burning in more than one: {n} emitters"
        );

        set(&mut world, mine, 0.8);
        update(&mut world);
        assert_eq!(fires(&world), 0, "repaired, the fire is out");
        assert_eq!(
            world.query::<&ParticleEmitter>().iter().count(),
            0,
            "and its emitters gone"
        );
    }

    #[test]
    fn a_small_building_burns_in_one_place_a_large_one_in_up_to_three_over_its_footprint() {
        assert_eq!(places(SimId(4), Vec2::splat(4.0)), vec![Vec2::ZERO]);
        let large = places(SimId(4), Vec2::splat(16.0));
        assert_eq!(large.len(), MOST_FIRES);
        assert!(large.iter().all(|p| p.x.abs() < 8.0 && p.y.abs() < 8.0));
    }
}
