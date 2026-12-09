//! While a haul line is being given ([`crate::control::line`]), what the next click or tap picks —
//! the store the carriers load at, then the one they unload at — on thick glass under the
//! sovereignty bar, with a Cancel button beside it.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{
    button, clicked, label, place, pointed_at, set_fill, set_text, thick_panel, touch_first,
    Button, BUTTON_FILL, OVER, PRESSED,
};
use crate::control::line;

const WIDTH: f32 = 420.0;
/// As tall as its Cancel button, which a finger presses (48 dp at the touch screen's least scale).
const HEIGHT: f32 = 64.0;
/// Below the sovereignty bar with four players in it.
const TOP: f32 = 136.0;
const CANCEL: Vec2 = Vec2::new(120.0, HEIGHT);
const GAP: f32 = 8.0;

pub(super) struct HaulLine {
    panel: Entity,
    text: Entity,
    cancel: Button,
}

impl HaulLine {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let panel = thick_panel(world);
        let text = label(world, fonts.body, 17.0, TextAnchor::Center);
        let cancel = button(world, fonts.heading, 18.0);
        super::raise(world, &[panel, text], OVER);
        Self {
            panel,
            text,
            cancel,
        }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        let stage = line::stage(world);
        let touch = if touch_first(world) { "tap" } else { "click" };
        let shown = stage.is_some();
        let words = match stage {
            Some(line::LOAD) => crate::lang::text(world, &format!("haul.load.{touch}")),
            Some(_) => crate::lang::text(world, &format!("haul.unload.{touch}")),
            None => String::new(),
        };
        let cancel = crate::lang::text(world, "button.cancel");
        set_text(world, self.cancel.1, &cancel);
        let left = (window.x - WIDTH - GAP - CANCEL.x) / 2.0;
        let at = Vec2::new(left, TOP);
        place(world, self.panel, at, Vec2::new(WIDTH, HEIGHT), shown);
        place(world, self.text, at, Vec2::new(WIDTH, HEIGHT), shown);
        set_text(world, self.text, &words);
        let cancel_at = Vec2::new(left + WIDTH + GAP, TOP);
        place(world, self.cancel.0, cancel_at, CANCEL, shown);
        place(world, self.cancel.1, cancel_at, CANCEL, shown);
        set_fill(
            world,
            self.cancel.0,
            if pointed_at(world, self.cancel.0) {
                PRESSED
            } else {
                BUTTON_FILL
            },
        );
        if shown && clicked(world, self.cancel.0) {
            line::cancel(world);
        }
    }
}
