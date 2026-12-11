//! Where a unit can get to from where it stands: the areas of the ground it crosses — its cells
//! joined by open ones — labelled over the navigation grid, for those on foot and for the ships of
//! each draught. Water and buildings close the way on foot; fords and finished bridges open it, and
//! so do gates (each opens for its owner, and who stands behind a gate is a matter for a fight, not
//! for the map). A ship keeps to the water its draught allows, and to the body of it that it is on.
//!
//! A worker whose node ran out is sent to a node it can get to, not to one across the sea or the
//! river, nor a fishing boat to a lake's fish ([`super::gather`]); the computer players do not march an army to an island it has no
//! boat to (`crate::ai`). Without this both were sent, and their route failed every time it was
//! searched again. An order past what can be reached goes as near as can be ([`nearest`]), and a
//! transport lands on a shore of its own water ([`landing`]).
//!
//! The step labels the areas itself, before the commands due in it are applied and only when the
//! ground has changed since ([`ground_changed`]: a building up or gone, a node cleared, a bridge
//! open or gone), so an order given onto a bridge just finished or through a breach just made is
//! read by the ground as it is, and the labels are the same wherever the match is played.

use gizmo::ai::pathfinding::GridPos;
use gizmo::ai::{Mover, NavAgent, NavGrid, Surface, Travel};
use gizmo::prelude::*;

/// How far around a closed cell (a building's middle, a node) its area is looked for, cells.
const AROUND: i32 = 6;
/// The eight cells beside one, the straight ones first.
const BESIDE: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (-1, -1),
    (-1, 1),
    (1, -1),
];

/// The areas of the land and the water (a resource): for each way of travelling a label for each
/// cell, 0 for one it does not cross.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Areas {
    land: Vec<u32>,
    /// Of the water a boat of shallow draught is on, and of that a deep one is; empty on a map
    /// without water.
    shallow: Vec<u32>,
    deep: Vec<u32>,
    width: i32,
    height: i32,
    /// The layer of the ground's cells.
    layer: i32,
    /// Whether the ground has changed since they were labelled.
    stale: bool,
}

impl Areas {
    /// The areas of `grid`.
    pub fn of(grid: &NavGrid) -> Self {
        let (width, height) = (grid.width.max(0), grid.height.max(0));
        let layer = grid.world_to_grid(Vec3::ZERO).y;
        // The ground of each cell, `None` where something stands on it: asked once, read by each.
        let ground: Vec<Option<Surface>> = (0..height)
            .flat_map(|z| (0..width).map(move |x| GridPos::new(x, layer, z)))
            .map(|c| (!grid.obstacles.contains(&c)).then(|| grid.surface_at(c)))
            .collect();
        let label = |travel: Travel| {
            let open: Vec<bool> = ground
                .iter()
                .map(|g| g.is_some_and(|s| travel.crosses(s)))
                .collect();
            labels(&open, width, height)
        };
        let water = |travel: Travel| {
            if grid.has_water() {
                label(travel)
            } else {
                Vec::new()
            }
        };
        Self {
            land: label(Travel::Land),
            shallow: water(Travel::ShallowDraught),
            deep: water(Travel::DeepDraught),
            width,
            height,
            layer,
            stale: false,
        }
    }

    /// The label of cell `(x, z)` for `travel`; `None` off the map or where it does not cross.
    fn label(&self, travel: Travel, x: i32, z: i32) -> Option<u32> {
        let labels = match travel {
            Travel::Land => &self.land,
            Travel::ShallowDraught => &self.shallow,
            Travel::DeepDraught => &self.deep,
        };
        (x >= 0 && z >= 0 && x < self.width && z < self.height)
            .then(|| labels.get((z * self.width + x) as usize).copied())
            .flatten()
            .filter(|l| *l != 0)
    }

    /// The area `travel` is in at `at` on `grid`: the cell's own, or for a closed cell (a building,
    /// a node, for one on foot the water by the shore) that of the open cell nearest it, ring by
    /// ring; `None` far from any ground it crosses.
    fn at(&self, grid: &NavGrid, travel: Travel, at: Vec3) -> Option<u32> {
        let cell = grid.world_to_grid(at);
        (0..=AROUND).find_map(|ring| {
            // The ring's cells in a fixed order, the same everywhere.
            (-ring..=ring)
                .flat_map(|dz| (-ring..=ring).map(move |dx| (dx, dz)))
                .filter(|(dx, dz)| dx.abs().max(dz.abs()) == ring)
                .find_map(|(dx, dz)| self.label(travel, cell.x + dx, cell.z + dz))
        })
    }
}

/// The areas of a `width` × `height` grid's `open` cells, numbered from 1; 0 for a closed one.
fn labels(open: &[bool], width: i32, height: i32) -> Vec<u32> {
    let mut labels = vec![0u32; open.len()];
    let mut next = 0u32;
    let mut stack = Vec::new();
    for z in 0..height {
        for x in 0..width {
            let i = (z * width + x) as usize;
            if labels[i] != 0 || !open[i] {
                continue;
            }
            next += 1;
            labels[i] = next;
            stack.push((x, z));
            // Four ways are enough: a route never cuts a corner between two closed cells, so
            // whatever a diagonal joins, two straight steps join too.
            while let Some((cx, cz)) = stack.pop() {
                for (nx, nz) in [(cx + 1, cz), (cx - 1, cz), (cx, cz + 1), (cx, cz - 1)] {
                    if nx < 0 || nz < 0 || nx >= width || nz >= height {
                        continue;
                    }
                    let i = (nz * width + nx) as usize;
                    if labels[i] == 0 && open[i] {
                        labels[i] = next;
                        stack.push((nx, nz));
                    }
                }
            }
        }
    }
    labels
}

/// The ground units cross has changed: the areas are labelled again at the next step.
pub(super) fn ground_changed(world: &mut World) {
    if let Some(mut areas) = world.get_resource_mut::<Areas>() {
        areas.stale = true;
    }
}

/// Labels the areas again if the ground has changed (`super::step`).
pub(super) fn step(world: &mut World) {
    if world.get_resource::<Areas>().is_some_and(|a| !a.stale) {
        return;
    }
    let Some(areas) = world.get_resource::<NavGrid>().map(|g| Areas::of(&g)) else {
        return;
    };
    world.insert_resource(areas);
}

/// Whether `unit` can get to `to`: on foot over the same land, a ship on the same body of the water
/// its draught allows ([`Areas::at`]: to the shore beside it, for a place on land). Yes where it
/// cannot be told (no areas yet, a place far from any ground it crosses): the route search then
/// says.
pub fn can_get_to(world: &World, unit: Entity, to: Vec3) -> bool {
    let Some(travel) = world.query::<&NavAgent>().get(unit).map(|a| a.travel) else {
        return true;
    };
    world
        .query::<&Transform>()
        .get(unit)
        .is_none_or(|t| joined(world, travel, t.position, to))
}

/// Whether a unit on foot at `from` can walk to `to`: [`can_get_to`] for one that is not there.
pub fn walkable(world: &World, from: Vec3, to: Vec3) -> bool {
    joined(world, Travel::Land, from, to)
}

/// Whether `from` and `to` are in one area of the ground `travel` crosses, or it cannot be told.
fn joined(world: &World, travel: Travel, from: Vec3, to: Vec3) -> bool {
    let (Some(areas), Some(grid)) = (
        world.get_resource::<Areas>(),
        world.get_resource::<NavGrid>(),
    ) else {
        return true;
    };
    match (areas.at(&grid, travel, from), areas.at(&grid, travel, to)) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    }
}

/// Which area of the ground it crosses `unit` is in: those in one march together, those on another
/// island or body of water apart. `None` where it cannot be told.
pub(super) fn area_of(world: &World, unit: Entity) -> Option<u32> {
    let travel = world.query::<&NavAgent>().get(unit).map(|a| a.travel)?;
    let at = world.query::<&Transform>().get(unit).map(|t| t.position)?;
    let areas = world.get_resource::<Areas>()?;
    let grid = world.get_resource::<NavGrid>()?;
    areas.at(&grid, travel, at)
}

/// The place nearest `to`, in a straight line, that `who`, now at `from`, gets to: `to` itself if
/// it lies in the same area; else the middle of the nearest open cell that does. `None` where it
/// cannot be told (no areas yet, `from` far from any ground it crosses): the route search then says.
pub(super) fn nearest(world: &World, who: Mover, from: Vec3, to: Vec3) -> Option<Vec3> {
    let areas = world.get_resource::<Areas>()?;
    let grid = world.get_resource::<NavGrid>()?;
    let own = areas.at(&grid, who.travel, from)?;
    let cell = grid.world_to_grid(to);
    if areas.label(who.travel, cell.x, cell.z) == Some(own) {
        return Some(to);
    }
    let reached =
        |c: GridPos| areas.label(who.travel, c.x, c.z) == Some(own) && grid.walkable_as(c, who);
    let rings = grid.width.max(grid.height);
    super::march::nearest_cell(&grid, cell, rings, reached).map(|c| grid.grid_to_world(c))
}

/// Where a ship — `travel`, now at `from` — puts its units ashore near `at`: the water it comes to
/// and the shore beside it, the nearest within `rings` cells whose water is the ship's own.
pub(super) fn landing(
    world: &World,
    travel: Travel,
    from: Vec3,
    at: Vec3,
    rings: i32,
) -> Option<(Vec3, Vec3)> {
    let areas = world.get_resource::<Areas>();
    let grid = world.get_resource::<NavGrid>()?;
    let own = areas
        .as_ref()
        .and_then(|a| Some((a, a.at(&grid, travel, from)?)));
    let Some((areas, own)) = own else {
        let (water, shore) = grid.landing_near(at, travel, rings)?;
        return Some((grid.grid_to_world(water), grid.grid_to_world(shore)));
    };
    let target = grid.world_to_grid(at);
    // The ship's own water beside a shore cell, the nearest the point.
    let beside = |shore: GridPos| {
        BESIDE
            .iter()
            .map(|(dx, dz)| GridPos::new(shore.x + dx, shore.y, shore.z + dz))
            .filter(|c| areas.label(travel, c.x, c.z) == Some(own))
            .min_by_key(|c| (c.x - target.x).pow(2) + (c.z - target.z).pow(2))
    };
    let shore = super::march::nearest_cell(&grid, target, rings, |c| {
        grid.is_shore(c) && beside(c).is_some()
    })?;
    Some((
        grid.grid_to_world(beside(shore)?),
        grid.grid_to_world(shore),
    ))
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
        let (n, s) = (
            areas.at(&grid, Travel::Land, north),
            areas.at(&grid, Travel::Land, south),
        );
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
            parted.at(&forded, Travel::Land, north),
            parted.at(&forded, Travel::Land, south),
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
            areas.at(&grid, Travel::Land, middle),
            areas.at(&grid, Travel::Land, Vec3::new(-50.0, 0.0, -50.0)),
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
            .map(|p| areas.at(&grid, Travel::Land, Vec3::new(p.base.x, 0.0, p.base.y)))
            .collect();
        assert!(bases.iter().all(Option::is_some));
        assert_ne!(bases[0], bases[1], "each player on their own island");
        // (the sea regions' flags are buoys out on the water, far from any land)
        let flags: Vec<Option<u32>> = scenario
            .map
            .regions
            .iter()
            .filter(|r| !r.sea)
            .map(|r| areas.at(&grid, Travel::Land, Vec3::new(r.at.0, 0.0, r.at.1)))
            .collect();
        assert!(
            !flags.is_empty() && flags.iter().all(|f| f.is_some() && !bases.contains(f)),
            "every neutral flag on an islet of its own: {flags:?} {bases:?}"
        );
    }
}
