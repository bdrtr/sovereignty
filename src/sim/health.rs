//! Hit points. Buildings have them from phase 1 (a foundation starts low and rises as it is built);
//! units join with combat.

/// What an object can take before it is destroyed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Health {
    pub hp: f32,
    pub max: f32,
}
gizmo::core::impl_component!(Health);

impl Health {
    pub fn full(max: f32) -> Self {
        Self { hp: max, max }
    }

    /// `hp / max`, for health bars; 0 for something that has no maximum.
    pub fn fraction(&self) -> f32 {
        if self.max > 0.0 {
            (self.hp / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}
