//! The ground's heights (design document, section 9: sight from high ground, a bonus for striking
//! from it). The simulation stays on the plane — every position, distance and path is `(x, z)` —
//! and the heights are a field beside it, which the rules that care read: a unit's height is the
//! ground's under it. The field is the engine's [`HeightField`], kept as a resource: the view draws
//! that same surface, and the pointer picks on it (`gizmo::rts`).
//!
//! A map's hills ([`Hill`]) are laid once at setup from nothing but adding and multiplying, so
//! every machine has the same heights. A building that stands on the ground (not a road, a farm or
//! anything else walked over) levels its footprint to the mean of the ground under it, sloping back
//! to the ground around over [`FALLOFF`]; the changed heights are in the state's hash.

use std::hash::{Hash, Hasher};

use gizmo::prelude::*;
use gizmo::terrain::{Flatten, HeightField, Level, TerrainGrid};

use super::map::MapSpec;
use crate::grid::CELL_SIZE;

/// How far, metres, a levelled footprint slopes back to the ground around it.
pub const FALLOFF: f32 = 4.0;

/// A round hill: its top at `at`, `(x, z)` metres, `height` metres high, reaching the plain
/// `radius` metres out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hill {
    pub at: (f32, f32),
    pub radius: f32,
    pub height: f32,
}

impl Hill {
    /// Its height at `p`: `height × (1 − d²/r²)²` within the radius — smooth at the top and at the
    /// foot, and no root or cosine, which could round differently on another machine.
    pub fn at(&self, p: Vec2) -> f32 {
        let d = p - Vec2::new(self.at.0, self.at.1);
        let t = 1.0 - (d.x * d.x + d.y * d.y) / (self.radius * self.radius);
        if t <= 0.0 { 0.0 } else { self.height * t * t }
    }
}

/// The map's ground: its hills on a field of the grid's cells, centred on the origin.
pub fn field(map: &MapSpec) -> HeightField {
    let grid = TerrainGrid::spanning(map.size, map.size, CELL_SIZE).expect("a map is a whole number of cells");
    HeightField::from_fn(grid, |p| map.hills.iter().map(|h| h.at(p)).sum()).expect("the field has its grid's samples")
}

/// The ground's height at `at`, `(x, z)`; 0 without a field.
pub fn height(world: &World, at: Vec2) -> f32 {
    world.get_resource::<HeightField>().map_or(0.0, |f| f.height_at(at.x, at.y))
}

/// Levels a building's footprint, `size` metres about `centre`, to the mean of the ground under it.
pub(super) fn level(world: &mut World, centre: Vec2, size: Vec2) {
    let Some(mut field) = world.get_resource_mut::<HeightField>() else { return };
    if let Some(done) = field.flatten(&Flatten::footprint(centre, size).to(Level::Mean).falloff(FALLOFF)) {
        tracing::trace!(x = centre.x, z = centre.y, level = done.level, "footprint levelled");
    }
}

pub(super) fn hash_into<H: Hasher>(world: &World, h: &mut H) {
    if let Some(field) = world.get_resource::<HeightField>() {
        for height in field.heights() {
            height.to_bits().hash(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use crate::sim::{building, setup, Scenario};

    #[test]
    fn the_duels_hills_are_mirrored_and_its_bases_flat() {
        let field = field(&MapSpec::DUEL);
        for p in [Vec2::new(20.0, 24.0), Vec2::new(14.0, 30.0), Vec2::new(26.0, 18.0)] {
            assert_eq!(field.height_at(p.x, p.y), field.height_at(-p.x, -p.y), "{p}");
        }
        assert!((field.height_at(20.0, 24.0) - 5.0).abs() < 1e-4);
        for base in Scenario::test_duel().players.iter().map(|p| p.base) {
            assert_eq!(field.height_at(base.x, base.y), 0.0);
        }
    }

    #[test]
    fn a_building_on_a_hill_levels_its_site_and_the_hash_sees_it() {
        let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        let mut world = World::new();
        setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
        let before = crate::sim::state_hash(&world);
        let def = world.get_resource::<GameData>().unwrap().buildings["house"].clone();
        let at = Vec2::new(16.0, 24.0);
        let sloped = height(&world, at + Vec2::new(-1.5, 0.0)) - height(&world, at + Vec2::new(1.5, 0.0));
        assert!(sloped.abs() > 0.3, "on the hill's side: {sloped}");
        let (_, house) = building::spawn(&mut world, &def, crate::sim::PlayerId(0), Vec3::new(at.x, 0.0, at.y)).expect("open ground");
        let centre = world.query::<&Transform>().get(house).unwrap().position;
        let level = height(&world, Vec2::new(centre.x, centre.z));
        let size = def.footprint.unwrap();
        for (dx, dz) in [(-0.45, -0.45), (0.45, -0.45), (0.45, 0.45), (-0.45, 0.45)] {
            let p = Vec2::new(centre.x + dx * size.0, centre.z + dz * size.1);
            assert!((height(&world, p) - level).abs() < 1e-4, "level under the house at {p}");
        }
        assert_ne!(crate::sim::state_hash(&world), before);
    }
}
