//! The controls, on F1: a panel listing every key and click the game answers to, opened and closed
//! with F1. A hint in the strip, beside the age, says it is there.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{label, panel, place, raise, set_text, OVER};

const KEY: &str = "f1";
const WIDTH: f32 = 700.0;
/// A line of the 16 px face, and the room above and below the text, pixels.
const LINE: f32 = 16.5;
const PAD: f32 = 18.0;

pub(super) struct Help {
    hint: Entity,
    panel: Entity,
    text: Entity,
    open: bool,
}

impl Help {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let hint = label(world, fonts.body, 15.0, TextAnchor::CenterRight);
        let panel = panel(world);
        let text = label(world, fonts.body, 16.0, TextAnchor::TopLeft);
        raise(world, &[panel, text], OVER);
        Self {
            hint,
            panel,
            text,
            open: false,
        }
    }

    /// Opens the panel, as F1 would: the settings menu's "Controls".
    pub(super) fn show(&mut self) {
        self.open = true;
    }

    pub(super) fn update(&mut self, world: &mut World, window: Vec2) {
        let pressed = world
            .get_resource::<Input>()
            .is_some_and(|i| code_from_name(KEY).is_some_and(|k| i.is_key_just_pressed(k)));
        if pressed {
            self.open = !self.open;
            tracing::debug!(open = self.open, "controls panel");
        }
        let (hint_at, hint_size) = super::strip::hint_box(window);
        // (a key's hint, so not on a touch screen)
        place(
            world,
            self.hint,
            hint_at,
            hint_size,
            !super::touch_first(world),
        );
        let hint = crate::lang::text(world, "help.hint");
        set_text(world, self.hint, &hint);
        // What the panel says: the bindings of `view::camera`, `gizmo::rts` and `control`; as tall
        // as its lines.
        let controls = crate::lang::text(world, "help.controls");
        set_text(world, self.text, &controls);
        let size = Vec2::new(WIDTH, controls.lines().count() as f32 * LINE + 2.0 * PAD);
        let at = ((window - size) / 2.0).max(Vec2::ZERO);
        place(world, self.panel, at, size, self.open);
        place(
            world,
            self.text,
            at + Vec2::new(20.0, PAD),
            size - Vec2::new(40.0, 2.0 * PAD),
            self.open,
        );
    }
}
