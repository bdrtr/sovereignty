//! How much the graphics draw: the player's quality ([`Graphics`], the settings menu's) set on the
//! renderer at each sync point, when it changes.
//!
//! | quality | shadows | the scene drawn at |
//! |---|---|---|
//! | Low | none | 70 % of the frame's size each way (half the pixels) |
//! | Medium | yes | 85 % |
//! | High | yes | the frame's size |
//!
//! The interface is drawn at the frame's own size at every quality: only the scene is scaled.

use gizmo::prelude::*;
use gizmo::renderer::Renderer;

use crate::prefs::{Graphics, Prefs};

/// What a quality draws: shadows or not, and the scene's scale on each axis.
pub fn drawn(quality: Graphics) -> (bool, f32) {
    match quality {
        Graphics::Low => (false, 0.7),
        Graphics::Medium => (true, 0.85),
        Graphics::High => (true, 1.0),
    }
}

/// The renderer set from the world's settings, at each sync point (the render stage's
/// `with_settings`); only when the quality changes, the first time included.
pub fn follow() -> impl FnMut(&World, &mut Renderer) + Send + 'static {
    let mut set: Option<Graphics> = None;
    move |world, renderer| {
        let quality = world
            .get_resource::<Prefs>()
            .map_or_else(Graphics::default, |p| p.graphics);
        if set == Some(quality) {
            return;
        }
        let (shadows, scale) = drawn(quality);
        renderer.shadow_settings.enabled = shadows;
        renderer.set_render_scale(scale);
        tracing::info!(?quality, shadows, scale, "the graphics quality is set");
        set = Some(quality);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lower_quality_draws_no_more_than_a_higher_one() {
        let mut last = (false, 0.0);
        for quality in Graphics::ALL {
            let (shadows, scale) = drawn(quality);
            assert!(shadows >= last.0 && scale > last.1, "{quality:?}");
            last = (shadows, scale);
        }
        assert_eq!(
            drawn(Graphics::High),
            (true, 1.0),
            "the highest is the game as it was"
        );
    }
}
