use gizmo::ai::NavGrid;
use gizmo::prelude::*;

use crate::grid::CELL_SIZE;

/// The ground a match is played on: a square centred on the world origin.
#[derive(Clone, Debug, PartialEq)]
pub struct MapSpec {
    /// Edge length, metres; a multiple of the grid cell.
    pub size: f32,
}

impl MapSpec {
    /// The 1v1 map: 160 × 160 m (design document, section 9).
    pub const DUEL: MapSpec = MapSpec { size: 160.0 };

    pub fn half_extent(&self) -> f32 {
        self.size * 0.5
    }

    /// Cells along one edge.
    pub fn cells(&self) -> i32 {
        (self.size / CELL_SIZE).round() as i32
    }

    /// The placement grid over the whole map, every cell free: where buildings and blocking
    /// resource nodes take room. It shares its cells with [`nav_grid`](Self::nav_grid).
    pub fn placement_grid(&self) -> gizmo::rts::PlacementGrid {
        gizmo::rts::PlacementGrid::centred(CELL_SIZE, self.cells() as u32, self.cells() as u32)
    }

    /// The pathfinding grid over the whole map, empty of obstacles.
    pub fn nav_grid(&self) -> NavGrid {
        let mut grid = NavGrid::centred_on(CELL_SIZE, self.cells(), self.cells(), Vec3::ZERO);
        // Obstacles are placed by the game, not rebuilt from physics colliders.
        grid.needs_rebuild = false;
        grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_duel_map_is_an_80_by_80_grid_around_the_origin() {
        let grid = MapSpec::DUEL.nav_grid();
        assert_eq!((grid.width, grid.height), (80, 80));
        let walkable = |x: f32, z: f32| grid.is_walkable(grid.world_to_grid(Vec3::new(x, 0.0, z)));
        assert!(walkable(-79.0, 79.0));
        assert!(!walkable(81.0, 0.0));
    }
}
