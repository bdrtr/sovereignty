//! The match's end, across the middle of the screen: "Victory" when the viewer is the last one
//! standing, "Defeat" when their last town center has fallen — and how long the match lasted.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::renderer::text::FontId;

use super::{label, node, place, set_text, WOOD};
use crate::sim::{Outcome, SimClock, HZ};
use crate::view::Viewer;

const WIDTH: f32 = 520.0;
const HEIGHT: f32 = 150.0;

pub(super) struct Banner {
    panel: Entity,
    title: Entity,
    line: Entity,
    /// The step the end was first seen at.
    ended: Option<u64>,
}

impl Banner {
    pub(super) fn spawn(world: &mut World, font: FontId) -> Self {
        Self {
            panel: node(world, WOOD, 3.0),
            title: label(world, font, 44.0, TextAnchor::Center),
            line: label(world, font, 18.0, TextAnchor::Center),
            ended: None,
        }
    }

    pub(super) fn update(&mut self, world: &mut World, window: Vec2) {
        let shown = end_for(world).map(|(won, why)| {
            let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
            let at = *self.ended.get_or_insert(step);
            let seconds = at / u64::from(HZ);
            (if won { "Victory" } else { "Defeat" }, format!("{why} after {}:{:02}.", seconds / 60, seconds % 60))
        });
        let at = Vec2::new((window.x - WIDTH) / 2.0, window.y * 0.28);
        let visible = shown.is_some();
        place(world, self.panel, at, Vec2::new(WIDTH, HEIGHT), visible);
        place(world, self.title, at + Vec2::new(0.0, 18.0), Vec2::new(WIDTH, 64.0), visible);
        place(world, self.line, at + Vec2::new(0.0, 92.0), Vec2::new(WIDTH, 32.0), visible);
        let (title, line) = shown.unwrap_or_default();
        set_text(world, self.title, title);
        set_text(world, self.line, &line);
    }
}

/// Whether the viewer has won (true) or lost (false), and why; `None` while the match goes on.
fn end_for(world: &World) -> Option<(bool, &'static str)> {
    let viewer = world.get_resource::<Viewer>()?.player;
    let outcome = world.get_resource::<Outcome>()?;
    if outcome.defeated.contains(&viewer) {
        Some((false, "Your town center has fallen"))
    } else if outcome.winner == Some(viewer) {
        Some((true, "The enemy's town center has fallen"))
    } else {
        None
    }
}
