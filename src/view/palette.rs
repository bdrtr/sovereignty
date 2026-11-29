//! Placeholder look until the style guide's palette and the models arrive.

use gizmo::prelude::*;

use crate::sim::PlayerId;

/// Two stand-in player colours; the final eight come from the style guide.
pub fn player_colour(player: PlayerId) -> Vec4 {
    match player.0 % 2 {
        0 => Vec4::new(0.18, 0.38, 0.86, 1.0),
        _ => Vec4::new(0.84, 0.20, 0.17, 1.0),
    }
}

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
