//! Stand-in shapes until the models arrive: every unit is a box sized by what it is.

use gizmo::prelude::*;

/// Half extents of a foot soldier's box: about 2.3 m tall (design document, section 10: units at
/// 1.3× real scale).
pub const INFANTRY_HALF_EXTENTS: Vec3 = Vec3::new(0.35, 1.15, 0.35);
/// A rider and horse, longer than tall.
const CAVALRY_HALF_EXTENTS: Vec3 = Vec3::new(0.45, 1.3, 1.0);

pub fn half_extents(tags: &[String]) -> Vec3 {
    if tags.iter().any(|t| t == "cavalry") {
        CAVALRY_HALF_EXTENTS
    } else {
        INFANTRY_HALF_EXTENTS
    }
}
