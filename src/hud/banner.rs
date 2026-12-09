//! The match's end, across the middle of the screen: "Victory" when the viewer is the last one
//! standing, "Defeat" when their last town center has fallen — how long the match lasted, and
//! where its replay was kept; then the match's statistics ([`super::statistics`]) and the main
//! menu, a button each.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{
    button, clicked, label, panel, place, pointed_at, raise, set_fill, set_text, Button,
    BUTTON_FILL, HOVER, OVER,
};
use crate::data::GameData;
use crate::lang;
use crate::sim::{Outcome, PlayerId, SimClock, Victory, HZ};
use crate::view::Viewer;

const WIDTH: f32 = 520.0;
/// What the panel grows by to say where the replay was kept: two lines.
const KEPT_HEIGHT: f32 = 54.0;
/// Its buttons: their width, the gap between them, their height with a mouse and with a finger.
const BUTTON: f32 = 200.0;
const BUTTON_GAP: f32 = 16.0;
const BUTTONS: (f32, f32) = (44.0, 64.0);
/// Where the words end, without the replay's line, and the room under the buttons.
const WORDS: f32 = 128.0;
const PAD: f32 = 18.0;

/// What the banner's buttons ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    Statistics,
    Leave,
}

pub(super) struct Banner {
    panel: Entity,
    title: Entity,
    line: Entity,
    kept_line: Entity,
    statistics: Button,
    leave: Button,
    /// Where the match's replay was kept ([`super::show_replay_kept`]).
    pub(super) kept: String,
    /// The step the end was first seen at.
    ended: Option<u64>,
}

impl Banner {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let panel = panel(world);
        let title = label(world, fonts.heading, 44.0, TextAnchor::Center);
        let line = label(world, fonts.body, 18.0, TextAnchor::Center);
        let kept_line = label(world, fonts.body, 15.0, TextAnchor::Center);
        let statistics = button(world, fonts.body, 18.0);
        let leave = button(world, fonts.body, 18.0);
        raise(
            world,
            &[
                panel,
                title,
                line,
                kept_line,
                statistics.0,
                statistics.1,
                leave.0,
                leave.1,
            ],
            OVER,
        );
        Self {
            panel,
            title,
            line,
            kept_line,
            statistics,
            leave,
            kept: String::new(),
            ended: None,
        }
    }

    /// Says the match's end, unless `hidden` (the statistics are open over it); what its buttons
    /// asked.
    pub(super) fn update(
        &mut self,
        world: &mut World,
        window: Vec2,
        hidden: bool,
    ) -> Option<Asked> {
        let shown = end_for(world).map(|(won, why)| {
            let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
            let at = *self.ended.get_or_insert(step);
            let seconds = at / u64::from(HZ);
            let time = format!("{}:{:02}", seconds / 60, seconds % 60);
            (
                lang::text(
                    world,
                    if won {
                        "banner.victory"
                    } else {
                        "banner.defeat"
                    },
                ),
                lang::text_with(world, "banner.after", &[("why", &why), ("time", &time)]),
            )
        });
        let visible = shown.is_some() && !hidden;
        let kept = !self.kept.is_empty();
        let buttons = if super::touch_first(world) {
            BUTTONS.1
        } else {
            BUTTONS.0
        };
        let row = WORDS + if kept { KEPT_HEIGHT } else { 0.0 };
        let size = Vec2::new(WIDTH, row + buttons + PAD);
        let at = Vec2::new(
            (window.x - WIDTH) / 2.0,
            (window.y * 0.28).min(window.y - size.y).max(0.0),
        );
        place(world, self.panel, at, size, visible);
        place(
            world,
            self.title,
            at + Vec2::new(0.0, 18.0),
            Vec2::new(WIDTH, 64.0),
            visible,
        );
        place(
            world,
            self.line,
            at + Vec2::new(0.0, 88.0),
            Vec2::new(WIDTH, 32.0),
            visible,
        );
        place(
            world,
            self.kept_line,
            at + Vec2::new(0.0, WORDS),
            Vec2::new(WIDTH, KEPT_HEIGHT - 10.0),
            visible && kept,
        );
        let (title, line) = shown.unwrap_or_default();
        set_text(world, self.title, &title);
        set_text(world, self.line, &line);
        set_text(world, self.kept_line, &self.kept);
        let left = at.x + (WIDTH - 2.0 * BUTTON - BUTTON_GAP) / 2.0;
        let mut asked = None;
        for ((b, text), x, key, what) in [
            (
                self.statistics,
                left,
                "banner.statistics",
                Asked::Statistics,
            ),
            (
                self.leave,
                left + BUTTON + BUTTON_GAP,
                "menu.main_menu",
                Asked::Leave,
            ),
        ] {
            place(
                world,
                b,
                Vec2::new(x, at.y + row),
                Vec2::new(BUTTON, buttons),
                visible,
            );
            place(
                world,
                text,
                Vec2::new(x, at.y + row),
                Vec2::new(BUTTON, buttons),
                visible,
            );
            set_fill(
                world,
                b,
                if pointed_at(world, b) {
                    HOVER
                } else {
                    BUTTON_FILL
                },
            );
            let words = lang::text(world, key);
            set_text(world, text, &words);
            if visible && clicked(world, b) {
                asked = Some(what);
            }
        }
        asked
    }

    /// Its Statistics and Main menu buttons (for `--test`).
    pub(super) fn buttons(&self) -> (Entity, Entity) {
        (self.statistics.0, self.leave.0)
    }
}

/// Whether the viewer has won (true) or lost (false), and why; `None` while the match goes on.
pub(super) fn end_for(world: &World) -> Option<(bool, String)> {
    let viewer = world.get_resource::<Viewer>()?.player;
    let outcome = world.get_resource::<Outcome>()?;
    let target = world
        .get_resource::<GameData>()
        .map_or(0, |d| d.rules.sovereignty.target)
        .to_string();
    let won = outcome.winner == Some(viewer);
    let t = |key: &str| lang::text(world, key);
    let by = |key: &str, who: PlayerId| {
        super::notice::about(world, key, who, Some(viewer), &[("target", &target)])
    };
    let why = match (outcome.winner, outcome.how) {
        _ if outcome.surrendered.contains(&viewer) => t("banner.you_surrendered"),
        (Some(_), Some(Victory::Surrender)) => t("banner.enemy_surrendered"),
        (Some(_), Some(Victory::Conquest)) | (None, _) if outcome.defeated.contains(&viewer) => {
            t("banner.conquered")
        }
        (Some(_), Some(Victory::Conquest)) => t("banner.conquest"),
        (Some(w), Some(Victory::Sovereignty)) => by("banner.sovereignty", w),
        (Some(w), Some(Victory::Wonder)) => by("banner.wonder", w),
        _ => return None,
    };
    Some((won, why))
}
