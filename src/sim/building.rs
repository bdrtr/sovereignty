//! Buildings in the simulation. Phase 1 starts with finished ones; construction comes next.

use gizmo::ai::NavGrid;
use gizmo::prelude::*;

use gizmo::rts::{CellRect, PlacementGrid};

use super::ids::{SimId, SimIndex};
use super::PlayerId;
use crate::data::{BuildingDef, Resource};
use crate::grid::CELL_SIZE;

/// A building in the simulation, standing on its footprint's centre.
#[derive(Clone, Debug)]
pub struct SimBuilding {
    pub id: SimId,
    pub owner: PlayerId,
    /// Id in `data/buildings.ron`.
    pub kind: String,
    /// Footprint `(x, z)`, metres.
    pub footprint: Vec2,
    /// Resources villagers may drop off here.
    pub accepts: Vec<Resource>,
}
gizmo::core::impl_component!(SimBuilding);

impl SimBuilding {
    /// How far `point` is from the footprint's edge, metres (0 inside it).
    pub fn distance_to(&self, centre: Vec3, point: Vec3) -> f32 {
        let half = self.footprint * 0.5;
        let d = (Vec2::new(point.x - centre.x, point.z - centre.z).abs() - half).max(Vec2::ZERO);
        d.length()
    }
}

/// Puts a finished building of `def` on the ground as near `at` as the grid allows — a footprint
/// covers whole cells, so it snaps (`gizmo_rts::PlacementGrid::footprint_at`) — marks its cells
/// taken and blocks them for pathfinding. `None` when it has no footprint or its cells are not free.
pub(super) fn spawn_finished(world: &mut World, def: &BuildingDef, owner: PlayerId, at: Vec3) -> Option<SimId> {
    let (w, d) = def.footprint?;
    let size = ((w / CELL_SIZE).round() as u32, (d / CELL_SIZE).round() as u32);
    let (cells, centre) = {
        let grid = world.get_resource::<PlacementGrid>()?;
        let cells = grid.footprint_at(at, size);
        if !grid.is_free(cells) {
            tracing::warn!(building = %def.id, owner = owner.0, "its cells are taken; not built");
            return None;
        }
        (cells, grid.centre_of(cells))
    };
    let id = world.get_resource::<SimIndex>().expect("sim::setup inserts the SimIndex").peek();
    let entity = world.spawn_bundle((
        Transform::new(centre),
        GlobalTransform::default(),
        SimBuilding { id, owner, kind: def.id.clone(), footprint: Vec2::new(w, d), accepts: def.accepts.clone() },
    ));
    occupy(world, cells, true);
    Some(world.get_resource_mut::<SimIndex>().expect("checked above").insert(entity))
}

/// Marks `cells` taken (or free) on the placement grid and blocks (or frees) them for pathfinding —
/// the one place both grids change together.
pub(super) fn occupy(world: &mut World, cells: CellRect, taken: bool) {
    let centres: Vec<Vec3> = {
        let Some(mut grid) = world.get_resource_mut::<PlacementGrid>() else { return };
        grid.set(cells, taken);
        cells.cells().map(|(x, z)| grid.centre_of(CellRect { x, z, width: 1, depth: 1 })).collect()
    };
    if let Some(mut nav) = world.get_resource_mut::<NavGrid>() {
        for c in centres {
            if taken {
                nav.add_obstacle_world(c);
            } else {
                nav.remove_obstacle_world(c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_to_the_footprints_edge() {
        let b = SimBuilding { id: SimId(0), owner: PlayerId(0), kind: "house".into(), footprint: Vec2::new(4.0, 4.0), accepts: vec![] };
        assert_eq!(b.distance_to(Vec3::ZERO, Vec3::new(1.0, 0.0, 1.0)), 0.0);
        assert!((b.distance_to(Vec3::ZERO, Vec3::new(5.0, 0.0, 0.0)) - 3.0).abs() < 1e-6);
    }
}
