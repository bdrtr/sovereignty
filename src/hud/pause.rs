//! Pausing a match played (2026-12-09): Space, or the button at the strip's right end left of the
//! technology page's, stops it, and again goes on with it. Stopped, no step is taken — the
//! computer players think nothing, nothing moves, every unit holds its pose and smoke hangs where
//! it was (`app` stops the engine's clock with the match's) — while the camera, the selection and
//! the HUD go on: orders given wait, queued, and are carried out the moment the match goes on. A
//! plaque under the sovereignty bar says it is stopped, and how to go on.
//!
//! The settings menu stops the match too while it is open (`app`); a replay has its own pause
//! (`super::replay`); a match given up goes on until the surrender is carried out
//! (`control::surrender`). Only a match played on this machine stops: a networked one (phase 8)
//! will need everyone in it to agree.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{
    bare_button, clicked, label, panel, place, pointed_at, raise, set_fill, set_icon, set_text,
    BUTTON_FILL, HOVER, OVER, PRESSED,
};
use crate::lang;
use crate::sim::replay::Watching;
use crate::view::Pace;

const KEY: &str = "space";
/// The button's faces: what a press does — stop the match, or go on with it
/// (`tools/ui/pause.py`).
const PAUSE_ICON: &str = "pause";
const PLAY_ICON: &str = "play";
/// The plaque: its width, its title's band and its hint's, and the gap above it.
const WIDTH: f32 = 520.0;
const TITLE: f32 = 32.0;
const HINT: f32 = 22.0;
const GAP: f32 = 6.0;

pub(super) struct Pause {
    button: Entity,
    panel: Entity,
    title: Entity,
    hint: Entity,
}

impl Pause {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let button = bare_button(world);
        set_icon(world, button, Some(PAUSE_ICON));
        let panel = panel(world);
        let title = label(world, fonts.heading, 22.0, TextAnchor::Center);
        let hint = label(world, fonts.body, 15.0, TextAnchor::Center);
        raise(world, &[panel, title, hint], OVER);
        Self {
            button,
            panel,
            title,
            hint,
        }
    }

    /// The button, and the plaque `top` pixels down while the match is stopped. Returns the
    /// bottom of what it shows in the middle of the screen (`top` while nothing).
    pub(super) fn update(&mut self, world: &mut World, window: Vec2, top: f32) -> f32 {
        // A match played and not over: a replay has its own pause, a match over nothing to stop.
        let played =
            world.get_resource::<Watching>().is_none() && super::banner::end_for(world).is_none();
        let touch = super::touch_first(world);
        let (at, size) = super::strip::pause_box(window, touch);
        place(world, self.button, at, size, played);
        let mut pace = world.get_resource::<Pace>().map(|p| *p).unwrap_or_default();
        // (Space is the settings menu's to ignore while it is open: the match is stopped under it)
        let key = !super::settings::is_open(world)
            && world
                .get_resource::<Input>()
                .is_some_and(|i| code_from_name(KEY).is_some_and(|k| i.is_key_just_pressed(k)));
        if played && (key || clicked(world, self.button)) {
            pace.paused = !pace.paused;
            let step = world
                .get_resource::<crate::sim::SimClock>()
                .map_or(0, |c| c.step);
            tracing::debug!(step, paused = pace.paused, "the match is paused or goes on");
            world.insert_resource(pace);
        }
        let stopped = played && pace.paused;
        set_icon(
            world,
            self.button,
            Some(if stopped { PLAY_ICON } else { PAUSE_ICON }),
        );
        set_fill(
            world,
            self.button,
            if stopped {
                PRESSED
            } else if pointed_at(world, self.button) {
                HOVER
            } else {
                BUTTON_FILL
            },
        );

        let at = Vec2::new((window.x - WIDTH) / 2.0, top + GAP);
        let size = Vec2::new(WIDTH, TITLE + HINT + GAP);
        place(world, self.panel, at, size, stopped);
        place(
            world,
            self.title,
            at + Vec2::new(0.0, GAP / 2.0),
            Vec2::new(WIDTH, TITLE),
            stopped,
        );
        place(
            world,
            self.hint,
            at + Vec2::new(0.0, GAP / 2.0 + TITLE),
            Vec2::new(WIDTH, HINT),
            stopped,
        );
        let (title, hint) = (
            lang::text(world, "pause.paused"),
            lang::text(
                world,
                if touch {
                    "pause.go_on_touch"
                } else {
                    "pause.go_on_key"
                },
            ),
        );
        set_text(world, self.title, &title);
        set_text(world, self.hint, &hint);
        if stopped {
            at.y + size.y
        } else {
            top
        }
    }

    /// The button (for `--test`).
    pub(super) fn button(&self) -> Entity {
        self.button
    }
}
