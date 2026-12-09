//! The sovereignty bar (design document, section 8; `docs/art/ui.md`): top centre, under the
//! strip, each player's points as a line in their colour against the target, with a mark where
//! everyone is warned (75%); under them, on the same panel, the viewer's points, what they earn a
//! second, and a standing wonder's time left. With no target in the match's settings the lines
//! still run against the rules' own, without the warning's mark, and the caption says no one wins
//! on points.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{label, node, panel, place, set_fill, set_text, TEXT};
use crate::data::GameData;
use crate::lang;
use crate::sim::sovereignty::{rate, Sovereignty};
use crate::sim::{Outcome, PlayerId, SimClock, Stocks, HZ};
use crate::view::Viewer;

/// The bar's box, pixels (`tools/ui/wireframe.py`), and how far under the strip it sits.
pub(super) const WIDTH: f32 = 520.0;
const HEIGHT: f32 = 34.0;
const TOP: f32 = 52.0;
/// Each player's line: its thickness and the gap between two, and the inset from the box.
const LINE: f32 = 6.0;
const GAP: f32 = 4.0;
const INSET: f32 = 18.0;
/// The line of text under them, and the room above the lines.
const CAPTION: f32 = 20.0;
const PAD: f32 = 9.0;

pub(super) struct SovereigntyBar {
    panel: Entity,
    /// Per player: the line's track and its fill.
    lines: Vec<(Entity, Entity)>,
    /// The warning's mark across the lines: made after them, so it is drawn over them.
    warn: Option<Entity>,
    text: Entity,
    /// Its bottom edge as last placed, for what stands under it.
    pub(super) bottom: f32,
}

impl SovereigntyBar {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let panel = panel(world);
        let text = label(world, fonts.body, 14.0, TextAnchor::Center);
        Self {
            panel,
            lines: Vec::new(),
            warn: None,
            text,
            bottom: TOP,
        }
    }

    pub(super) fn update(&mut self, world: &mut World, window: Vec2) {
        let players: Vec<PlayerId> = world
            .get_resource::<Stocks>()
            .map(|s| s.0.keys().copied().collect())
            .unwrap_or_default();
        let viewer = world.get_resource::<Viewer>().map(|v| v.player);
        let shown = viewer.is_some() && !players.is_empty();
        while self.lines.len() < players.len() {
            // A faint track, so the target's length reads on the dark glass.
            let track = node(world, TEXT * Vec4::new(1.0, 1.0, 1.0, 0.2), 0.0);
            let fill = node(world, Vec4::ONE, 0.0);
            self.lines.push((track, fill));
            if let Some(old) = self.warn.take() {
                world.despawn(old);
            }
        }
        let warn = *self.warn.get_or_insert_with(|| node(world, TEXT, 0.0));
        let (target, warn_at, colours) = world
            .get_resource::<GameData>()
            .map(|d| {
                (
                    d.rules.sovereignty.target,
                    d.rules.sovereignty.warn_at,
                    d.palette
                        .players
                        .iter()
                        .map(|p| p.colour.linear())
                        .collect::<Vec<_>>(),
                )
            })
            .unwrap_or((1, 1.0, Vec::new()));
        let points: Vec<f64> = world
            .get_resource::<Sovereignty>()
            .map(|s| players.iter().map(|p| s.of(*p)).collect())
            .unwrap_or_default();
        let at = Vec2::new((window.x - WIDTH) / 2.0, TOP);
        // As tall as the lines need (the wireframe's height at the least), and the caption.
        let bars = (players.len() as f32 * (LINE + GAP) - GAP + 2.0 * PAD).max(HEIGHT - CAPTION);
        let tall = bars + CAPTION;
        self.bottom = if shown { at.y + tall } else { TOP };
        place(world, self.panel, at, Vec2::new(WIDTH, tall), shown);
        let length = WIDTH - 2.0 * INSET;
        let top = at.y + (bars - (players.len() as f32 * (LINE + GAP) - GAP)) / 2.0 + 2.0;
        for (i, (track, fill)) in self.lines.clone().into_iter().enumerate() {
            let here = shown && i < players.len();
            let y = top + i as f32 * (LINE + GAP);
            let share = points
                .get(i)
                .map_or(0.0, |p| (p / f64::from(target)).clamp(0.0, 1.0))
                as f32;
            place(
                world,
                track,
                Vec2::new(at.x + INSET, y),
                Vec2::new(length, LINE),
                here,
            );
            place(
                world,
                fill,
                Vec2::new(at.x + INSET, y),
                Vec2::new((length * share).max(1.0), LINE),
                here,
            );
            if let Some([r, g, b]) = players
                .get(i)
                .and_then(|p| colours.get(usize::from(p.0)))
                .copied()
            {
                set_fill(world, fill, Vec4::new(r, g, b, 1.0));
            }
        }
        let lines = players.len() as f32 * (LINE + GAP) - GAP;
        let aimed = world
            .get_resource::<crate::sim::settings::MatchSettings>()
            .is_none_or(|s| s.target.is_some());
        place(
            world,
            warn,
            Vec2::new(at.x + INSET + length * warn_at - 1.0, top - 3.0),
            Vec2::new(2.0, lines + 6.0),
            shown && aimed,
        );
        place(
            world,
            self.text,
            Vec2::new(at.x, at.y + bars - 2.0),
            Vec2::new(WIDTH, CAPTION),
            shown,
        );
        let Some(viewer) = viewer else { return };
        let mine = world
            .get_resource::<Sovereignty>()
            .map_or(0.0, |s| s.of(viewer));
        let (points, rate) = (
            lang::thousands(world, mine.floor() as u64),
            lang::number(world, format!("{:.1}", rate(world, viewer))),
        );
        let mut line = if aimed {
            lang::text_with(
                world,
                "sovereignty.aimed",
                &[
                    ("points", &points),
                    ("target", &lang::thousands(world, target.into())),
                    ("rate", &rate),
                ],
            )
        } else {
            lang::text_with(
                world,
                "sovereignty.unaimed",
                &[("points", &points), ("rate", &rate)],
            )
        };
        if let Some((who, left)) = wonder_left(world) {
            let seconds = left / u64::from(HZ);
            let time = format!("{}:{:02}", seconds / 60, seconds % 60);
            line.push_str(&super::notice::about(
                world,
                "sovereignty.wonder",
                who,
                Some(viewer),
                &[("time", &time)],
            ));
        }
        set_text(world, self.text, &line);
    }
}

/// The first standing wonder to win: whose, and the steps left.
fn wonder_left(world: &World) -> Option<(PlayerId, u64)> {
    let hold = world.get_resource::<GameData>()?.rules.victory.wonder_hold;
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    world.get_resource::<Outcome>()?.wonder_countdown(now, hold)
}
