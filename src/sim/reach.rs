//! Where a unit on foot can get to from where it stands: the land's areas — its cells joined by
//! open ground — labelled over the navigation grid. Water and buildings close the way; fords and
//! finished bridges open it, and so do gates (each opens for its owner, and who stands behind a
//! gate is a matter for a fight, not for the map).
//!
//! A worker whose node ran out is sent to a node it can walk to, not to one across the sea or the
//! river ([`super::gather`]); the computer players do not march an army to an island it has no
//! boat to (`crate::ai`). Without this both were sent, and their route failed every time it was
//! searched again.
//!
//! The step labels the areas itself, every [`EVERY_S`] seconds, so the labels are the same
//! wherever the match is played (a server, a replay): between two labellings they may lag a
//! bridge just finished or a wall just closed, which leaves a unit idle or sends it where it then
//! finds no route — as before, for at most that long.

use gizmo::ai::{NavGrid, Travel};
use gizmo::prelude::*;

use super::clock::HZ;

/// How often the areas are labelled again, seconds.
pub const EVERY_S: u64 = 5;
/// How far around a closed cell (a building's middle, a node) its area is looked for, cells.
const AROUND: i32 = 6;

/// The land's areas (a resource): a label for each cell, 0 for one no one walks on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Areas {
    labels: Vec<u32>,
    width: i32,
    height: i32,
    /// The layer of the ground's cells.
    layer: i32,
}

impl Areas {
    /// The areas of `grid`'s land.
    pub fn of(grid: &NavGrid) -> Self {
        let (width, height) = (grid.width.max(0), grid.height.max(0));
        let layer = grid.world_to_grid(Vec3::ZERO).y;
        let open = |x: i32, z: i32| {
            let cell = gizmo::ai::pathfinding::GridPos::new(x, layer, z);
            !grid.obstacles.contains(&cell) && Travel::Land.crosses(grid.surface_at(cell))
        };
        let mut labels = vec![0u32; (width * height) as usize];
        let mut next = 0u32;
        let mut stack = Vec::new();
        for z in 0..height {
            for x in 0..width {
                if labels[(z * width + x) as usize] != 0 || !open(x, z) {
                    continue;
                }
                next += 1;
                labels[(z * width + x) as usize] = next;
                stack.push((x, z));
                // Four ways are enough: a route never cuts a corner between two closed cells, so
                // whatever a diagonal joins, two straight steps join too.
                while let Some((cx, cz)) = stack.pop() {
                    for (nx, nz) in [(cx + 1, cz), (cx - 1, cz), (cx, cz + 1), (cx, cz - 1)] {
                        if nx < 0 || nz < 0 || nx >= width || nz >= height {
                            continue;
                        }
                        let i = (nz * width + nx) as usize;
                        if labels[i] == 0 && open(nx, nz) {
                            labels[i] = next;
                            stack.push((nx, nz));
                        }
                    }
                }
            }
        }
        Self {
            labels,
            width,
            height,
            layer,
        }
    }

    /// The area of the cell at `at` on `grid`: its own, or for a closed cell (a building, a node,
    /// the water by the shore) that of the open cell nearest it, ring by ring; `None` far from
    /// any land.
    fn at(&self, grid: &NavGrid, at: Vec3) -> Option<u32> {
        let cell = grid.world_to_grid(at);
        let label = |x: i32, z: i32| {
            (x >= 0 && z >= 0 && x < self.width && z < self.height)
                .then(|| self.labels[(z * self.width + x) as usize])
                .filter(|l| *l != 0)
        };
        (0..=AROUND).find_map(|ring| {
            // The ring's cells in a fixed order, the same everywhere.
            (-ring..=ring)
                .flat_map(|dz| (-ring..=ring).map(move |dx| (dx, dz)))
                .filter(|(dx, dz)| dx.abs().max(dz.abs()) == ring)
                .find_map(|(dx, dz)| label(cell.x + dx, cell.z + dz))
        })
    }
}

/// Labels the areas again when it is time (`super::step`).
pub(super) fn step(world: &mut World) {
    let now = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    if !now.is_multiple_of(EVERY_S * u64::from(HZ)) && world.get_resource::<Areas>().is_some() {
        return;
    }
    let Some(areas) = world.get_resource::<NavGrid>().map(|g| Areas::of(&g)) else {
        return;
    };
    world.insert_resource(areas);
}

/// Whether unit `unit` (an entity of the simulation's) can get to `to`: a ship always (its route
/// search says where the water ends), one on foot if [`walkable`].
pub fn can_get_to(world: &World, unit: Entity, to: Vec3) -> bool {
    if super::combat::afloat(world, unit) {
        return true;
    }
    world
        .query::<&Transform>()
        .get(unit)
        .is_none_or(|t| walkable(world, t.position, to))
}

/// Whether a unit on foot at `from` can walk to `to`: both on the same land. Yes where it cannot
/// be told (no areas yet, a place far from land): the route search then says.
pub fn walkable(world: &World, from: Vec3, to: Vec3) -> bool {
    let (Some(areas), Some(grid)) = (
        world.get_resource::<Areas>(),
        world.get_resource::<NavGrid>(),
    ) else {
        return true;
    };
    match (areas.at(&grid, from), areas.at(&grid, to)) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::map::MapSpec;

    #[test]
    fn the_river_without_its_ford_parts_the_land_and_the_ford_joins_it() {
        let grid = MapSpec::RIVER.nav_grid();
        let areas = Areas::of(&grid);
        let north = Vec3::new(40.0, 0.0, 40.0);
        let south = Vec3::new(40.0, 0.0, -40.0);
        let (n, s) = (areas.at(&grid, north), areas.at(&grid, south));
        assert!(n.is_some() && s.is_some());
        assert_eq!(n, s, "the test river's ford, in the west, joins its banks");
        // The ford closed: two lands.
        let mut forded = MapSpec::RIVER.nav_grid();
        let ford: Vec<_> = (0..forded.width)
            .flat_map(|x| (0..forded.height).map(move |z| (x, z)))
            .map(|(x, z)| gizmo::ai::pathfinding::GridPos::new(x, areas.layer, z))
            .filter(|c| forded.surface_at(*c) == gizmo::ai::Surface::Ford)
            .collect();
        assert!(!ford.is_empty(), "the test river has a ford");
        for c in ford {
            forded.obstacles.insert(c);
        }
        let parted = Areas::of(&forded);
        assert_ne!(
            parted.at(&forded, north),
            parted.at(&forded, south),
            "no ford, no way across"
        );
    }

    #[test]
    fn a_building_s_middle_belongs_to_the_ground_around_it() {
        let mut grid = MapSpec::DUEL.nav_grid();
        let middle = Vec3::new(10.0, 0.0, 10.0);
        for dx in -2..=2 {
            for dz in -2..=2 {
                grid.add_obstacle_world(middle + Vec3::new(dx as f32 * 2.0, 0.0, dz as f32 * 2.0));
            }
        }
        let areas = Areas::of(&grid);
        assert_eq!(
            areas.at(&grid, middle),
            areas.at(&grid, Vec3::new(-50.0, 0.0, -50.0)),
            "the land is one"
        );
    }

    #[test]
    fn every_island_of_the_archipelago_is_its_own() {
        let data = crate::data::GameData::load(&crate::data::default_dir())
            .expect("repository data loads");
        let scenario = crate::sim::MapChoice::Made {
            template: "archipelago".into(),
            size: "1v1".into(),
            seed: 3,
        }
        .scenario(&data)
        .expect("an archipelago");
        let grid = scenario.map.nav_grid();
        let areas = Areas::of(&grid);
        let bases: Vec<Option<u32>> = scenario
            .players
            .iter()
            .map(|p| areas.at(&grid, Vec3::new(p.base.x, 0.0, p.base.y)))
            .collect();
        assert!(bases.iter().all(Option::is_some));
        assert_ne!(bases[0], bases[1], "each player on their own island");
        // (the sea regions' flags are buoys out on the water, far from any land)
        let flags: Vec<Option<u32>> = scenario
            .map
            .regions
            .iter()
            .filter(|r| !r.sea)
            .map(|r| areas.at(&grid, Vec3::new(r.at.0, 0.0, r.at.1)))
            .collect();
        assert!(
            !flags.is_empty() && flags.iter().all(|f| f.is_some() && !bases.contains(f)),
            "every neutral flag on an islet of its own: {flags:?} {bases:?}"
        );
    }
}
