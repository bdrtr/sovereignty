//! The one grid everything snaps to: building placement, pathfinding and sight share its cells
//! (design document, section 4). Depends on nothing, so every layer may use it.

/// Edge of one cell, metres.
pub const CELL_SIZE: f32 = 2.0;
