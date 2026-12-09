//! Ships on the water as the player sees them: every ship's view rides a light swell — rising and
//! falling, pitching and rolling with the waves under it (`gizmo::physics::Afloat`), where the
//! simulation keeps it flat on the water — and a ship that is lost goes down by the head in a patch
//! of water of its own (`begin_sinking`, a `FluidZone` round where it went down) before its wreck is
//! taken away. View only: nothing here touches the simulation, and the swell is not the same from
//! one machine to another.

use gizmo::physics::components::Collider;
use gizmo::physics::world::{FluidZone, PhysicsWorld, ZoneShape};
use gizmo::physics::{afloat_system, begin_sinking, Afloat, SinkSpec, Swell};
use gizmo::prelude::*;

/// The still water's height: the ground's (the sea is drawn as sheets just above it).
const WATER_Y: f32 = 0.0;
/// The swell: 0.12 m high, 12 m crest to crest, a crest every 4.5 s, coming in from the east.
const SWELL_HEIGHT: f32 = 0.12;
const SWELL_LENGTH: f32 = 12.0;
const SWELL_PERIOD: f32 = 4.5;
const SWELL_HEADING: f32 = std::f32::consts::PI;
/// The most a hull pitches or rolls, degrees.
const MOST_TILT: f32 = 6.0;
/// How deep the water a wreck goes down in, metres; it is gone under the sheets well before.
const DEPTH: f32 = 12.0;
/// Half the height of a hull going down, metres: the placeholder hull's.
const HULL_HALF_HEIGHT: f32 = 0.8;
/// Seconds a wreck is left going down before it is taken away.
pub(super) const WRECK_SECONDS: u64 = 15;

/// The time the swell has run, seconds (a resource).
#[derive(Default)]
struct Tide(f32);

/// The patch of water a wreck goes down in (on its view), taken away with it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wreck {
    centre: Vec3,
}
gizmo::core::impl_component!(Wreck);

/// The half extents of the hull a ship of `radius` (its body's, in the data) rides the swell on:
/// four radii long and two fifths as wide, as the ships are drawn (tools/blender/blockout.py: the
/// galleon's radius 2 and 8 m, the fire ship's 1.2 and 4.8 m).
pub(super) fn hull(radius: f32) -> Vec3 {
    Vec3::new(0.8 * radius, HULL_HALF_HEIGHT, 2.0 * radius)
}

/// How a ship view whose hull is `half` (half extents) rides the swell.
pub(super) fn afloat(half: Vec3) -> Afloat {
    let swell = Swell::new(SWELL_HEIGHT, SWELL_LENGTH, SWELL_PERIOD).with_heading(SWELL_HEADING);
    Afloat::new(WATER_Y, 2.0 * half.z, 2.0 * half.x)
        .with_swell(swell)
        .with_max_tilt(MOST_TILT.to_radians())
}

/// Moves the swell on by a frame of `dt` seconds and sets every afloat view on it. After the views
/// have been put where their ships are.
pub(super) fn ride(world: &mut World, dt: f32) {
    let time = {
        if world.get_resource::<Tide>().is_none() {
            world.insert_resource(Tide::default());
        }
        let mut tide = world.get_resource_mut::<Tide>().expect("inserted above");
        tide.0 += dt;
        tide.0
    };
    afloat_system(world, time);
}

/// The ship whose view is `view` is lost: it goes down in water of its own, its hull a box as long
/// and wide as the one it rode the swell on. Returns whether it did — not when the view does not
/// ride the water.
pub(super) fn sink(world: &mut World, view: Entity) -> bool {
    let Some((hull, at)) = world
        .query::<(&Afloat, &Transform)>()
        .get(view)
        .map(|(a, t)| (*a, t.position))
    else {
        return false;
    };
    let half = Vec3::new(hull.beam * 0.5, HULL_HALF_HEIGHT, hull.length * 0.5);
    super::ruin::ready(world);
    let centre = Vec3::new(at.x, WATER_Y, at.z);
    let reach = 2.0 * half.max_element();
    if let Some(mut physics) = world.get_resource_mut::<PhysicsWorld>() {
        physics.fluid_zones.push(FluidZone {
            shape: ZoneShape::Box {
                min: centre - Vec3::new(reach, DEPTH, reach),
                max: centre + Vec3::new(reach, 0.0, reach),
            },
            density: 1000.0,
            linear_drag: 2000.0,
            quadratic_drag: 2000.0,
            ..Default::default()
        });
    }
    if !begin_sinking(world, view, half, SinkSpec::default()) {
        forget(world, centre);
        return false;
    }
    // It goes down through the ground the rubble lands on: the sea floor is not drawn.
    if let Some(mut c) = world.query_mut::<&mut Collider>().get_mut(view) {
        c.collision_layer.mask = 0;
    }
    world.add_component(view, Wreck { centre });
    true
}

/// A wreck taken away: the water it went down in goes with it.
pub(super) fn bury(world: &mut World, view: Entity) {
    if let Some(w) = world.query::<&Wreck>().get(view).copied() {
        forget(world, w.centre);
    }
}

fn forget(world: &mut World, centre: Vec3) {
    if let Some(mut physics) = world.get_resource_mut::<PhysicsWorld>() {
        physics.fluid_zones.retain(|z| !matches!(z.shape, ZoneShape::Box { min, max } if ((min + max) * 0.5).x == centre.x && ((min + max) * 0.5).z == centre.z));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ship(world: &mut World, at: Vec3) -> Entity {
        let half = Vec3::new(0.9, 0.8, 2.2);
        world.spawn_bundle((Transform::new(at), GlobalTransform::default(), afloat(half)))
    }

    fn frame(world: &mut World) {
        ride(world, 1.0 / 60.0);
        super::super::ruin::step(world, 1.0 / 60.0);
        world.apply_commands();
    }

    #[test]
    fn a_ship_rides_the_swell_where_it_is() {
        let mut world = World::new();
        let e = ship(&mut world, Vec3::new(40.0, 0.0, 3.0));
        let mut heights = Vec::new();
        for _ in 0..300 {
            frame(&mut world);
            let t = *world.query::<&Transform>().get(e).unwrap();
            assert_eq!((t.position.x, t.position.z), (40.0, 3.0));
            heights.push(t.position.y);
        }
        let (lo, hi) = heights
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), &h| (a.min(h), b.max(h)));
        assert!(
            hi - lo > 0.05 && lo > -0.3 && hi < 0.3,
            "it rises and falls a little: {lo}..{hi}"
        );
    }

    #[test]
    fn a_lost_ship_goes_down_by_the_head_and_its_water_goes_with_it() {
        let mut world = World::new();
        world.insert_resource(gizmo::core::commands::CommandQueue::default());
        let e = ship(&mut world, Vec3::new(40.0, 0.0, 3.0));
        frame(&mut world);
        assert!(sink(&mut world, e));
        assert!(
            world.query::<&Afloat>().get(e).is_none(),
            "it rides the swell no more"
        );
        let mut bow_down = 0.0f32;
        for _ in 0..(10 * 60) {
            frame(&mut world);
            let r = world.query::<&Transform>().get(e).unwrap().rotation;
            bow_down = bow_down.min((r * Vec3::NEG_Z).y);
        }
        let t = *world.query::<&Transform>().get(e).unwrap();
        assert!(
            t.position.y < -2.0,
            "under the water, through the ground: {}",
            t.position.y
        );
        assert!(bow_down < -0.2, "by the head: {bow_down}");
        assert!(
            Vec2::new(t.position.x - 40.0, t.position.z - 3.0).length() < 3.0,
            "where it went down: {}",
            t.position
        );
        bury(&mut world, e);
        assert!(
            world
                .get_resource::<PhysicsWorld>()
                .unwrap()
                .fluid_zones
                .is_empty(),
            "its water is gone"
        );
    }

    #[test]
    fn a_land_view_does_not_sink() {
        let mut world = World::new();
        let e = world.spawn_bundle((Transform::new(Vec3::ZERO), GlobalTransform::default()));
        assert!(!sink(&mut world, e));
    }
}
