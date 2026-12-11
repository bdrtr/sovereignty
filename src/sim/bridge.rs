//! Bridges (design document, section 2: "Köprü … Nehri geçer, yol ağının parçasıdır; 1.200 can").
//! A bridge is one building laid across the water from one bank to the other
//! (`gizmo::rts::Footing::Across`), as long as its crossing. Finished, its cells over the water
//! become a ford: walked across, and a boat still sails under it. It joins its owner's road
//! network ([`super::roads`]). Destroyed, the water is water again, and whoever stood on it steps
//! back onto the nearer bank.

use gizmo::ai::{NavGrid, Surface};
use gizmo::prelude::*;
use gizmo::rts::PlacementGrid;

use super::building::SimBuilding;
use super::unit::{PrevPosition, SimUnit};
use crate::data::GameData;
use crate::grid::CELL_SIZE;

/// The water a finished bridge stands over (on it): each cell's centre and its ground, given back
/// when the bridge goes.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Bridge {
    under: Vec<(Vec3, Surface)>,
}
gizmo::core::impl_component!(Bridge);

/// A finished building that spans water opens the way over it.
pub(super) fn open(world: &mut World, building: Entity) {
    let Some((b, at)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return;
    };
    if !world
        .get_resource::<GameData>()
        .is_some_and(|d| d.buildings.get(&b.kind).is_some_and(|d| d.span.is_some()))
    {
        return;
    }
    let centres = cell_centres(world, &b, at);
    let under: Vec<(Vec3, Surface)> = {
        let Some(nav) = world.get_resource::<NavGrid>() else {
            return;
        };
        centres
            .into_iter()
            .map(|c| (c, nav.surface_at_world(c)))
            .filter(|(_, s)| *s != Surface::Land)
            .collect()
    };
    if let Some(mut nav) = world.get_resource_mut::<NavGrid>() {
        for &(c, _) in &under {
            nav.set_surface_world(c, Surface::Ford);
        }
    }
    super::reach::ground_changed(world);
    tracing::debug!(
        id = b.id.0,
        owner = b.owner.0,
        cells = under.len(),
        "bridge open"
    );
    world.add_component(building, Bridge { under });
}

/// A bridge going: the water under it is given back, and the units on it step onto the nearer bank.
pub(super) fn close(world: &mut World, building: Entity) {
    let Some(bridge) = world.query::<&Bridge>().get(building).cloned() else {
        return;
    };
    let Some((b, at)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return;
    };
    if let Some(mut nav) = world.get_resource_mut::<NavGrid>() {
        for &(c, s) in &bridge.under {
            nav.set_surface_world(c, s);
        }
    }
    super::reach::ground_changed(world);
    world.remove_component::<Bridge>(building);
    let on: Vec<(Entity, Vec3)> = world
        .query::<(Entity, &SimUnit, &Transform)>()
        .iter()
        .filter(|(_, _, t)| b.distance_to(at, t.position) == 0.0)
        .map(|(e, _, t)| (e, t.position))
        .collect();
    let mut stepped = 0;
    for (unit, from) in on {
        if super::combat::afloat(world, unit) {
            continue;
        }
        let to = bank(&b, at, from);
        if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(unit) {
            t.position = to;
        }
        if let Some(mut prev) = world.query_mut::<&mut PrevPosition>().get_mut(unit) {
            prev.0 = to;
        }
        stepped += 1;
    }
    tracing::debug!(
        id = b.id.0,
        owner = b.owner.0,
        stepped,
        "bridge gone, the water back"
    );
}

/// The bank nearer `from` at the end of bridge `b` centred `at`: the middle of its end cell, across
/// from where `from` was.
fn bank(b: &SimBuilding, at: Vec3, from: Vec3) -> Vec3 {
    let to_end = |half: f32, d: f32| (half - CELL_SIZE * 0.5).copysign(d);
    if b.footprint.x >= b.footprint.y {
        Vec3::new(
            at.x + to_end(b.footprint.x * 0.5, from.x - at.x),
            from.y,
            from.z,
        )
    } else {
        Vec3::new(
            from.x,
            from.y,
            at.z + to_end(b.footprint.y * 0.5, from.z - at.z),
        )
    }
}

fn cell_centres(world: &World, b: &SimBuilding, at: Vec3) -> Vec<Vec3> {
    let Some(grid) = world.get_resource::<PlacementGrid>() else {
        return Vec::new();
    };
    let size = (
        (b.footprint.x / CELL_SIZE).round() as u32,
        (b.footprint.y / CELL_SIZE).round() as u32,
    );
    grid.footprint_at(at, size)
        .cells()
        .map(|(x, z)| {
            grid.centre_of(gizmo::rts::CellRect {
                x,
                z,
                width: 1,
                depth: 1,
            })
        })
        .collect()
}
