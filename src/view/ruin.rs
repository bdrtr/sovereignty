//! A destroyed building falling apart (design document, section 10: "yıkılırken Gizmo'nun Voronoi
//! kırılması kullanılır; parçalar 4 saniyede yere oturup kaybolur"). When a building's view goes,
//! a block the size of its footprint stands where it stood, is broken by a small blast from under
//! it into Voronoi pieces — the engine's fracture — in stone grey or timber brown, and the pieces
//! fall onto the ground and are gone four seconds later.
//!
//! View only, and with the ships going down ([`super::fleet`]) the only physics in the game:
//! nothing in the simulation has a collider, so the physics world holds only the ground, the rubble
//! and the wrecks, and what it does changes no match.

use gizmo::physics::components::{Breakable, Collider, Explosion, ExplosionFalloff};
use gizmo::physics::world::PhysicsWorld;
use gizmo::prelude::*;
use gizmo::renderer::components::MaterialDesc;
use gizmo::simple::FixedPhysics;

use crate::data::{Age, GameData};

/// How long the pieces lie before they are gone, seconds (section 10).
const DEBRIS_SECONDS: f32 = 4.0;
/// How tall the broken block stands for each metre of the footprint's longer side, and its
/// least and greatest height, metres: about the buildings' own proportions.
const HEIGHT_PER_METRE: f32 = 0.3;
const LEAST_HEIGHT: f32 = 1.5;
const GREATEST_HEIGHT: f32 = 4.0;
/// Pieces for each metre of the footprint's longer side, and the most: the fracture's cost climbs
/// with the count (a castle's 14 m gives the most).
const PIECES_PER_METRE: f32 = 2.5;
const MOST_PIECES: u32 = 32;
const LEAST_PIECES: u32 = 3;
/// The blast that breaks it: under its centre, too weak to throw the pieces far.
const BLAST_DEPTH: f32 = 0.5;
const BLAST_PUSH: f32 = 20.0;
/// Half the ground slab's thickness, metres: the pieces land on its top at height zero.
const GROUND_HALF_DEPTH: f32 = 1.0;
/// Half its width, metres: beyond any map (section 12's largest is 260 m across).
const GROUND_HALF_WIDTH: f32 = 400.0;
/// The palette swatches the rubble is drawn in: stone for an armoured building or one of the
/// Empire Age or later, timber for the rest.
const STONE: &str = "cut_stone";
const TIMBER: &str = "raw_wood";

/// The building kind a view shows (on a building view's root), for the rubble when it goes.
#[derive(Clone, Debug)]
pub(super) struct BuildingKind(pub String);
gizmo::core::impl_component!(BuildingKind);

/// The physics the rubble runs on (a resource, inserted with the first ruin).
struct Rubble {
    physics: FixedPhysics,
}

/// A building of `kind` that stood at `at` falls apart — unless nothing of it stands up to fall:
/// a farm (walked over) goes as a field does, whether destroyed or run out. The longer side of what
/// fell, metres, if anything did.
pub(super) fn fall(world: &mut World, at: Vec3, kind: &str) -> Option<f32> {
    let data = world.get_resource::<GameData>().map(|d| d.clone())?;
    let def = data.buildings.get(kind).filter(|d| !d.walkable)?;
    let (x, z) = def.footprint?;
    ready(world);
    let longer = x.max(z);
    let height = (longer * HEIGHT_PER_METRE).clamp(LEAST_HEIGHT, GREATEST_HEIGHT);
    // Section 10: the ages change the material, thatch to timber to stone.
    let stone = def.age >= Age::Empire || def.armor.melee > 0.0 || def.armor.pierce > 0.0;
    let swatch = if stone { STONE } else { TIMBER };
    let colour = data
        .palette
        .materials
        .iter()
        .find(|s| s.name == swatch)
        .map_or(Vec4::splat(0.5), |s| super::albedo(s.colour));
    let centre = Vec3::new(at.x, height / 2.0, at.z);
    let pieces = ((longer * PIECES_PER_METRE).round() as u32).clamp(LEAST_PIECES, MOST_PIECES);
    world.spawn_bundle((
        Transform::new(centre),
        GlobalTransform::default(),
        Collider::box_collider(Vec3::new(x / 2.0, height / 2.0, z / 2.0)),
        Breakable {
            max_pieces: pieces,
            threshold: 0.0,
            current_health: 1.0,
            max_health: 1.0,
            debris_lifetime: DEBRIS_SECONDS,
            ..Default::default()
        },
        MaterialDesc::new().with_pbr(colour, 0.9, 0.0),
    ));
    let reach = longer + height;
    world.spawn_bundle((
        Transform::new(centre - Vec3::new(0.0, height / 2.0 + BLAST_DEPTH, 0.0)),
        Explosion {
            force_radius: reach,
            force: BLAST_PUSH,
            damage: f32::MAX / 4.0,
            damage_radius: reach,
            falloff: ExplosionFalloff::None,
            ..Default::default()
        },
    ));
    tracing::debug!(%kind, pieces, "building falls apart");
    Some(longer)
}

/// The physics world and the ground the rubble lands on, the first time (a sinking ship's water
/// is in the same world).
pub(super) fn ready(world: &mut World) {
    if world.get_resource::<Rubble>().is_some() {
        return;
    }
    if world.get_resource::<PhysicsWorld>().is_none() {
        world.insert_resource(PhysicsWorld::new().with_gravity(Vec3::new(0.0, -9.81, 0.0)));
    }
    let physics = world
        .get_resource::<PhysicsWorld>()
        .map(|w| FixedPhysics::for_world(&w, 4))
        .expect("inserted above");
    world.insert_resource(Rubble { physics });
    // A slab under the whole map, its top at the ground, with no body: static geometry.
    world.spawn_bundle((
        Transform::new(Vec3::new(0.0, -GROUND_HALF_DEPTH, 0.0)),
        GlobalTransform::default(),
        Collider::box_collider(Vec3::new(
            GROUND_HALF_WIDTH,
            GROUND_HALF_DEPTH,
            GROUND_HALF_WIDTH,
        )),
    ));
}

/// Steps the rubble's physics by a frame of `dt` seconds, once there has been a ruin.
pub(super) fn step(world: &mut World, dt: f32) {
    let Some(mut rubble) = world.remove_resource::<Rubble>() else {
        return;
    };
    rubble.physics.advance(world, dt);
    world.insert_resource(rubble);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gizmo::physics::components::Debris;

    /// A castle falls into Voronoi pieces that come down onto the ground, and four seconds later
    /// they are gone.
    #[test]
    fn a_fallen_castle_breaks_into_pieces_that_settle_and_go() {
        let mut world = World::new();
        world.insert_resource(GameData::load(&crate::data::default_dir()).unwrap());
        world.insert_resource(gizmo::core::commands::CommandQueue::default());
        fall(&mut world, Vec3::new(10.0, 0.0, -4.0), "castle");
        let frame = |w: &mut World| {
            step(w, 1.0 / 60.0);
            w.apply_commands();
        };
        for _ in 0..30 {
            frame(&mut world);
        }
        let pieces: Vec<Vec3> = world
            .query::<(&Debris, &Transform)>()
            .iter()
            .map(|(_, t)| t.position)
            .collect();
        assert!(pieces.len() >= 4, "{} pieces", pieces.len());
        for _ in 0..90 {
            frame(&mut world);
        }
        let low = world
            .query::<(&Debris, &Transform)>()
            .iter()
            .map(|(_, t)| t.position.y)
            .fold(f32::MAX, f32::min);
        assert!(
            (-0.5..3.0).contains(&low),
            "the lowest piece lies at {low} m: on the ground"
        );
        for _ in 0..(4 * 60) {
            frame(&mut world);
        }
        assert_eq!(
            world.query::<&Debris>().iter().count(),
            0,
            "gone after four seconds"
        );
    }

    /// A farm leaves no rubble: there is nothing standing to fall.
    #[test]
    fn a_farm_leaves_no_rubble() {
        let mut world = World::new();
        world.insert_resource(GameData::load(&crate::data::default_dir()).unwrap());
        fall(&mut world, Vec3::ZERO, "farm");
        assert_eq!(world.query::<&Breakable>().iter().count(), 0);
    }
}
