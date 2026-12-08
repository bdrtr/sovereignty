//! The match's end, across the middle of the screen: "Victory" when the viewer is the last one
//! standing, "Defeat" when their last town center has fallen — how long the match lasted, and
//! where its replay was kept.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{label, panel, place, raise, set_text, Fittings, OVER};
use crate::data::GameData;
use crate::lang;
use crate::sim::{Outcome, PlayerId, SimClock, Victory, HZ};
use crate::view::Viewer;

const WIDTH: f32 = 520.0;
const HEIGHT: f32 = 150.0;
/// What the panel grows by to say where the replay was kept: two lines.
const KEPT_HEIGHT: f32 = 44.0;

pub(super) struct Banner {
    panel: Entity,
    fittings: Fittings,
    title: Entity,
    line: Entity,
    kept_line: Entity,
    /// Where the match's replay was kept ([`super::show_replay_kept`]).
    pub(super) kept: String,
    /// The step the end was first seen at.
    ended: Option<u64>,
}

impl Banner {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let panel = panel(world, 3.0);
        let title = label(world, fonts.heading, 44.0, TextAnchor::Center);
        let line = label(world, fonts.body, 18.0, TextAnchor::Center);
        let kept_line = label(world, fonts.body, 15.0, TextAnchor::Center);
        raise(world, &[panel, title, line, kept_line], OVER);
        Self { panel, fittings: Fittings::spawn(world, true), title, line, kept_line, kept: String::new(), ended: None }
    }

    pub(super) fn update(&mut self, world: &mut World, window: Vec2) {
        let shown = end_for(world).map(|(won, why)| {
            let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
            let at = *self.ended.get_or_insert(step);
            let seconds = at / u64::from(HZ);
            let time = format!("{}:{:02}", seconds / 60, seconds % 60);
            (lang::text(world, if won { "banner.victory" } else { "banner.defeat" }), lang::text_with(world, "banner.after", &[("why", &why), ("time", &time)]))
        });
        let at = Vec2::new((window.x - WIDTH) / 2.0, window.y * 0.28);
        let visible = shown.is_some();
        let kept = !self.kept.is_empty();
        let size = Vec2::new(WIDTH, HEIGHT + if kept { KEPT_HEIGHT } else { 0.0 });
        place(world, self.panel, at, size, visible);
        self.fittings.place(world, at, size, visible);
        place(world, self.title, at + Vec2::new(0.0, 18.0), Vec2::new(WIDTH, 64.0), visible);
        place(world, self.line, at + Vec2::new(0.0, 92.0), Vec2::new(WIDTH, 32.0), visible);
        place(world, self.kept_line, at + Vec2::new(0.0, HEIGHT - 16.0), Vec2::new(WIDTH, KEPT_HEIGHT), visible && kept);
        let (title, line) = shown.unwrap_or_default();
        set_text(world, self.title, &title);
        set_text(world, self.line, &line);
        set_text(world, self.kept_line, &self.kept);
    }
}

/// Whether the viewer has won (true) or lost (false), and why; `None` while the match goes on.
fn end_for(world: &World) -> Option<(bool, String)> {
    let viewer = world.get_resource::<Viewer>()?.player;
    let outcome = world.get_resource::<Outcome>()?;
    let target = world.get_resource::<GameData>().map_or(0, |d| d.rules.sovereignty.target).to_string();
    let won = outcome.winner == Some(viewer);
    let t = |key: &str| lang::text(world, key);
    let by = |key: &str, who: PlayerId| super::notice::about(world, key, who, Some(viewer), &[("target", &target)]);
    let why = match (outcome.winner, outcome.how) {
        _ if outcome.surrendered.contains(&viewer) => t("banner.you_surrendered"),
        (Some(_), Some(Victory::Surrender)) => t("banner.enemy_surrendered"),
        (Some(_), Some(Victory::Conquest)) | (None, _) if outcome.defeated.contains(&viewer) => t("banner.conquered"),
        (Some(_), Some(Victory::Conquest)) => t("banner.conquest"),
        (Some(w), Some(Victory::Sovereignty)) => by("banner.sovereignty", w),
        (Some(w), Some(Victory::Wonder)) => by("banner.wonder", w),
        _ => return None,
    };
    Some((won, why))
}
