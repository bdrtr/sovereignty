//! The ground a match is played on: a square centred on the world origin, flat, and on a coast map a
//! sea along its east edge (design document, section 9's map types: "Kıyı: haritanın bir yanı
//! deniz").
//!
//! The sea is shallows along the shore, then deep water out to the edge (section 7: shallow water
//! for the fishing boat, the transport and the galley; deep water for the galleon and the siege
//! ship). Its shore wanders in and out along the coast. Which ground a cell is — land, shallows or
//! deep water — is decided once, at its centre, with nothing but adding and multiplying, so every
//! machine lays out the same map; pathfinding reads it ([`MapSpec::nav_grid`]: only boats cross
//! water) and so does placement ([`MapSpec::placement_grid`]: only sea buildings stand on water,
//! half on it).

use gizmo::ai::{NavGrid, Surface};
use gizmo::prelude::*;

use crate::grid::CELL_SIZE;

/// The ground a match is played on.
#[derive(Clone, Debug, PartialEq)]
pub struct MapSpec {
    /// Edge length, metres; a multiple of the grid cell.
    pub size: f32,
    /// A sea along the east edge, if the map has one.
    pub sea: Option<Sea>,
}

/// A sea along a map's east edge (+x): land to the west of its shore, then shallows, then deep
/// water out to the edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sea {
    /// Where the shore runs on average, world x, metres.
    pub shore: f32,
    /// How wide the shallows are, metres.
    pub shallows: f32,
    /// How far the shore wanders in and out of its line, metres.
    pub wander: f32,
    /// The length of coast over which it wanders out and back, metres.
    pub bay: f32,
}

impl Sea {
    /// The shore's x at `z`: its line, moved in and out by a smooth wave of period `bay`.
    pub fn shore_at(&self, z: f32) -> f32 {
        // A triangle wave smoothed to an S at each turn: no `sin`, whose last bit may differ
        // between machines.
        let t = (z / self.bay).rem_euclid(1.0);
        let tri = (2.0 * t - 1.0).abs();
        let s = tri * tri * (3.0 - 2.0 * tri);
        self.shore + self.wander * (2.0 * s - 1.0)
    }

    /// Where the shallows give way to deep water at `z`.
    pub fn deep_at(&self, z: f32) -> f32 {
        self.shore_at(z) + self.shallows
    }

    /// The x at `z` well out on the water `draught` names: three quarters across the shallows —
    /// clear of a harbour's piers on the shore — or halfway out from them to the map's edge at
    /// `edge`.
    pub fn middle_of(&self, draught: crate::data::Draught, z: f32, edge: f32) -> f32 {
        match draught {
            crate::data::Draught::Shallow => self.shore_at(z) + self.shallows * 0.75,
            crate::data::Draught::Deep => (self.deep_at(z) + edge) * 0.5,
        }
    }

    /// The ground at world `(x, z)`.
    pub fn surface_at(&self, x: f32, z: f32) -> Surface {
        if x < self.shore_at(z) {
            Surface::Land
        } else if x < self.deep_at(z) {
            Surface::Shallow
        } else {
            Surface::Deep
        }
    }
}

impl MapSpec {
    /// The 1v1 map: 160 × 160 m (design document, section 9), all land.
    pub const DUEL: MapSpec = MapSpec { size: 160.0, sea: None };

    /// The 1v1 coast test map: the duel's 160 m with a sea along the east edge. The document gives
    /// the map type, not its measures: the shore about 34 m east of the centre, wandering 4 m in
    /// and out every 70 m of coast, then 10 m of shallows and some 30 m of deep water (phase 4,
    /// 2026-12-03).
    pub const COAST: MapSpec = MapSpec { size: 160.0, sea: Some(Sea { shore: 34.0, shallows: 10.0, wander: 4.0, bay: 70.0 }) };

    pub fn half_extent(&self) -> f32 {
        self.size * 0.5
    }

    /// Cells along one edge.
    pub fn cells(&self) -> i32 {
        (self.size / CELL_SIZE).round() as i32
    }

    /// The ground at world `(x, z)`: land on a map without a sea.
    pub fn surface_at(&self, x: f32, z: f32) -> Surface {
        self.sea.map_or(Surface::Land, |s| s.surface_at(x, z))
    }

    /// Every cell's centre, world `(x, z)`.
    fn cell_centres(&self) -> impl Iterator<Item = Vec2> {
        let (n, half) = (self.cells(), self.half_extent());
        (0..n).flat_map(move |x| (0..n).map(move |z| Vec2::new(-half + (x as f32 + 0.5) * CELL_SIZE, -half + (z as f32 + 0.5) * CELL_SIZE)))
    }

    /// The water cells' centres, world `(x, z)`, with their ground.
    pub fn water(&self) -> impl Iterator<Item = (Vec2, Surface)> + '_ {
        self.cell_centres().map(|at| (at, self.surface_at(at.x, at.y))).filter(|(_, s)| *s != Surface::Land)
    }

    /// The placement grid over the whole map: where buildings and blocking resource nodes take
    /// room, its water marked — built on by sea buildings alone, half on it. It shares its cells
    /// with [`nav_grid`](Self::nav_grid).
    pub fn placement_grid(&self) -> gizmo::rts::PlacementGrid {
        let mut grid = gizmo::rts::PlacementGrid::centred(CELL_SIZE, self.cells() as u32, self.cells() as u32);
        for (at, _) in self.water() {
            let (x, z) = grid.cell_at(Vec3::new(at.x, 0.0, at.y));
            grid.set_water(gizmo::rts::CellRect { x, z, width: 1, depth: 1 }, true);
        }
        grid
    }

    /// The pathfinding grid over the whole map, empty of obstacles, its water marked: walked on by
    /// no one, sailed by boats.
    pub fn nav_grid(&self) -> NavGrid {
        let mut grid = NavGrid::centred_on(CELL_SIZE, self.cells(), self.cells(), Vec3::ZERO);
        // Obstacles are placed by the game, not rebuilt from physics colliders.
        grid.needs_rebuild = false;
        for (at, surface) in self.water().collect::<Vec<_>>() {
            grid.set_surface_world(Vec3::new(at.x, 0.0, at.y), surface);
        }
        grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gizmo::ai::{Mover, Travel};
    use gizmo::rts::CellRect;

    #[test]
    fn the_duel_map_is_an_80_by_80_grid_around_the_origin() {
        let grid = MapSpec::DUEL.nav_grid();
        assert_eq!((grid.width, grid.height), (80, 80));
        let walkable = |x: f32, z: f32| grid.is_walkable(grid.world_to_grid(Vec3::new(x, 0.0, z)));
        assert!(walkable(-79.0, 79.0));
        assert!(!walkable(81.0, 0.0));
        assert!(!grid.has_water());
    }

    #[test]
    fn the_coast_runs_land_shallows_deep_from_west_to_east() {
        let map = MapSpec::COAST;
        let sea = map.sea.unwrap();
        for z in [-79.0, -40.0, 0.0, 17.5, 35.0, 79.0] {
            let shore = sea.shore_at(z);
            assert!((30.0..=38.0).contains(&shore), "the shore wanders within its 4 m: {shore} at {z}");
            assert_eq!(map.surface_at(shore - 0.1, z), Surface::Land);
            assert_eq!(map.surface_at(shore + 0.1, z), Surface::Shallow);
            assert_eq!(map.surface_at(shore + 10.1, z), Surface::Deep);
            assert_eq!(map.surface_at(79.0, z), Surface::Deep, "deep water out to the edge");
        }
        // It wanders: out at one point of the bay, in at another.
        assert_eq!(sea.shore_at(0.0), 38.0);
        assert_eq!(sea.shore_at(35.0), 30.0);
    }

    #[test]
    fn soldiers_keep_to_the_land_boats_to_the_water_and_nothing_is_built_on_it() {
        let map = MapSpec::COAST;
        let (nav, place) = (map.nav_grid(), map.placement_grid());
        let cell = |x: f32| nav.world_to_grid(Vec3::new(x, 0.0, 0.0));
        let at = |travel: Travel, x: f32| nav.walkable_as(cell(x), Mover::new(travel, None));
        // Land, shallows (shore at 38 m by z = 0), deep water.
        for (x, land, boat, galleon) in [(0.0, true, false, false), (41.0, false, true, false), (60.0, false, true, true)] {
            assert_eq!(at(Travel::Land, x), land, "walking at {x}");
            assert_eq!(at(Travel::ShallowDraught, x), boat, "a boat at {x}");
            assert_eq!(at(Travel::DeepDraught, x), galleon, "a galleon at {x}");
            let (cx, cz) = place.cell_at(Vec3::new(x, 0.0, 0.0));
            assert_eq!(place.is_free(CellRect { x: cx, z: cz, width: 1, depth: 1 }), land, "building at {x}");
        }
        // A soldier sent across the sea goes no farther than the shore.
        let to = nav.find_path(Vec3::new(0.0, 0.0, 0.0), Vec3::new(60.0, 0.0, 0.0));
        assert!(to.is_none_or(|p| p.iter().all(|w| map.surface_at(w.x, w.z) == Surface::Land)), "a land path never wets its feet");
    }
}
