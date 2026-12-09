//! Watching a replay: in the command grid's place (nothing is ordered in a recorded match), how far
//! it has played of how long, and its speed — ×1, ×2, ×4 — and a pause (Space). A replay that
//! plays differently from its recording stops there, and says so; the end of the recording is said
//! too.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::command_grid::{MARGIN, WIDTH};
use super::{
    button, clicked, label, panel, place, pointed_at, set_fill, set_text, Button, BUTTON_FILL,
    HOVER, PRESSED,
};
use crate::lang;
use crate::sim::replay::Watching;
use crate::sim::{SimClock, HZ};
use crate::view::{Pace, PACES};

const PAUSE_KEY: &str = "space";
/// The panel's height: a title, two lines, a row of buttons.
pub(super) const HEIGHT: f32 = 140.0;
const PAD: f32 = 12.0;
const BUTTON_HEIGHT: f32 = 44.0;
const GAP: f32 = 6.0;

pub(super) struct ReplayPanel {
    panel: Entity,
    title: Entity,
    state: Entity,
    /// ×1, ×2, ×4, then the pause.
    buttons: Vec<Button>,
}

impl ReplayPanel {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let panel = panel(world);
        let title = label(world, fonts.heading, 20.0, TextAnchor::TopLeft);
        let state = label(world, fonts.body, 15.0, TextAnchor::TopLeft);
        let buttons = (0..=PACES.len())
            .map(|_| button(world, fonts.body, 18.0))
            .collect();
        Self {
            panel,
            title,
            state,
            buttons,
        }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        let watching = world
            .get_resource::<Watching>()
            .map(|w| (w.last_step(), w.diverged()));
        let shown = watching.is_some();
        let at = Vec2::new(window.x - WIDTH - MARGIN, window.y - HEIGHT - MARGIN);
        place(world, self.panel, at, Vec2::new(WIDTH, HEIGHT), shown);
        let inner = WIDTH - 2.0 * PAD;
        place(
            world,
            self.title,
            at + Vec2::splat(PAD),
            Vec2::new(inner, 28.0),
            shown,
        );
        place(
            world,
            self.state,
            at + Vec2::new(PAD, PAD + 32.0),
            Vec2::new(inner, 60.0),
            shown,
        );
        let width = (inner - GAP * PACES.len() as f32) / (PACES.len() + 1) as f32;
        let row = at.y + HEIGHT - PAD - BUTTON_HEIGHT;
        for (i, (b, l)) in self.buttons.iter().enumerate() {
            let b_at = Vec2::new(at.x + PAD + i as f32 * (width + GAP), row);
            place(world, *b, b_at, Vec2::new(width, BUTTON_HEIGHT), shown);
            place(world, *l, b_at, Vec2::new(width, BUTTON_HEIGHT), shown);
        }
        let Some((last, diverged)) = watching else {
            return;
        };

        let mut pace = world.get_resource::<Pace>().map(|p| *p).unwrap_or_default();
        let pause_key = world
            .get_resource::<Input>()
            .is_some_and(|i| code_from_name(PAUSE_KEY).is_some_and(|k| i.is_key_just_pressed(k)));
        if pause_key || clicked(world, self.buttons[PACES.len()].0) {
            pace.paused = !pace.paused;
        }
        for (i, &speed) in PACES.iter().enumerate() {
            if clicked(world, self.buttons[i].0) {
                pace = Pace {
                    speed,
                    paused: false,
                };
            }
        }
        if world.get_resource::<Pace>().map(|p| *p) != Some(pace) {
            tracing::debug!(speed = pace.speed, paused = pace.paused, "replay pace");
            world.insert_resource(pace);
        }

        let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
        let title = lang::text_with(
            world,
            "replay.title",
            &[("time", &clock(step)), ("last", &clock(last))],
        );
        set_text(world, self.title, &title);
        let state = match diverged {
            Some(wrong) => {
                lang::text_with(world, "replay.diverged", &[("time", &clock(wrong.step))])
            }
            None if step >= last => lang::text(world, "replay.end"),
            None if pace.paused => lang::text(world, "replay.paused"),
            None => lang::text_with(
                world,
                "replay.playing",
                &[("speed", &pace.speed.to_string())],
            ),
        };
        set_text(world, self.state, &state);
        for (i, (b, l)) in self.buttons.iter().enumerate() {
            let (text, on) = match PACES.get(i) {
                Some(&speed) => (format!("×{speed}"), !pace.paused && pace.speed == speed),
                None => (
                    lang::text(
                        world,
                        if pace.paused {
                            "replay.play"
                        } else {
                            "replay.pause"
                        },
                    ),
                    pace.paused,
                ),
            };
            set_text(world, *l, &text);
            let fill = if on {
                PRESSED
            } else if pointed_at(world, *b) {
                HOVER
            } else {
                BUTTON_FILL
            };
            set_fill(world, *b, fill);
        }
    }
}

/// `step` as the match's clock, minutes and seconds.
fn clock(step: u64) -> String {
    let seconds = step / u64::from(HZ);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
