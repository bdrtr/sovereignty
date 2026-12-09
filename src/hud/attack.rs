//! An attack the viewer does not see (design document, section 11: "ekran dışındaki saldırılar
//! 'üssüne saldırı var' uyarısıyla duyurulur"; "Saldırı uyarısı ekranın kenarında yön oku olarak
//! görünür; dokununca kamera oraya gider"):
//!
//! - a new alert (`view::alerts`) that begins off the screen is said for [`SAID_S`] seconds under
//!   the sovereignty bar — "Your base is under attack!" near one of the viewer's town centers,
//!   "You are under attack!" elsewhere;
//! - while the fight goes on out of sight (a hurt in the last [`LIVE_S`] seconds), an arrow on the
//!   screen's edge points to it. A click or a tap on it takes the camera there, as the quick
//!   buttons' Last alert does. The minimap rings it meanwhile, on or off the screen.
//!
//! Its sound comes with the audio channels.

use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, Text, TextAnchor};
use gizmo::ui::{ButtonBundle, PositionType, Style};

use super::{clicked, label, panel, place, raise, set_icon, set_text, Room, OVER};
use crate::control::quick::{self, Quick};
use crate::sim::{SimClock, HZ};
use crate::view::alerts::{Alert, Alerts};
use crate::view::camera::RtsCamera;

/// How long a new attack is said, seconds.
const SAID_S: u64 = 4;
/// How long after its latest hurt the arrow still points to a fight (and the minimap marks it),
/// seconds.
pub(super) const LIVE_S: u64 = 10;
const WIDTH: f32 = 380.0;
const HEIGHT: f32 = 44.0;
/// Its gap under the sovereignty bar.
const GAP: f32 = 8.0;
/// The room the words take under the sovereignty bar, said or not.
pub(super) const ROW: f32 = GAP + HEIGHT;
/// The arrow's side, and on a touch screen a finger's.
const ARROW: f32 = 56.0;
const TOUCH_ARROW: f32 = 72.0;
/// How far inside the screen's edge the arrow's box stands.
const INSET: f32 = 10.0;
/// The alarm's red: the panel's edge and its words.
const ALARM_EDGE: Vec4 = Vec4::new(0.578, 0.036, 0.023, 1.0);
const ALARM_TEXT: Vec4 = Vec4::new(1.0, 0.42, 0.33, 1.0);
/// The arrow's drawing, `assets/ui/frame/alert_arrow@64.png` (`tools/ui/alert_arrow.py`).
const ARROW_ICON: &str = "alert_arrow";

pub(super) struct AttackWarning {
    panel: Entity,
    text: Entity,
    arrow: Entity,
    /// The alerts seen so far, to tell a new one.
    seen: u32,
    /// The step a new attack off the screen was last seen at, and whether at the base.
    said: Option<(u64, bool)>,
}

impl AttackWarning {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let panel = panel(world);
        world.add_component(panel, gizmo::ui::BorderColor(ALARM_EDGE));
        let text = label(world, fonts.heading, 22.0, TextAnchor::Center);
        if let Some(mut t) = world.query_mut::<&mut Text>().get_mut(text) {
            t.color = ALARM_TEXT;
        }
        let arrow = world.spawn_bundle(ButtonBundle {
            style: Style {
                position_type: PositionType::Absolute,
                ..Default::default()
            },
            background_color: gizmo::ui::BackgroundColor(Vec4::ZERO),
            ..Default::default()
        });
        world.add_component(arrow, gizmo::ui::SafeAreaRoot);
        set_icon(world, arrow, Some(ARROW_ICON));
        if let Some(mut s) = world.query_mut::<&mut Sprite>().get_mut(arrow) {
            // Turned about its centre.
            s.anchor = Vec2::splat(0.5);
        }
        raise(world, &[panel, text, arrow], OVER);
        Self {
            panel,
            text,
            arrow,
            seen: 0,
            said: None,
        }
    }

    /// `top`: the bottom of what stands at the top of the screen (the sovereignty bar): the words
    /// go under it, and the arrow keeps below where they go, said or not (it does not jump when
    /// they go).
    pub(super) fn update(&mut self, world: &mut World, room: Room, top: f32) {
        let window = room.size;
        let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
        let (count, latest) = world
            .get_resource::<Alerts>()
            .map_or((0, None), |a| (a.count(), a.latest()));
        let away = latest.and_then(|a| off_screen(world, room, a).map(|toward| (a, toward)));
        if count != self.seen {
            self.seen = count;
            if let Some((a, _)) = away {
                tracing::debug!(
                    step = now,
                    base = a.base,
                    "the viewer is told of an attack off the screen"
                );
                self.said = Some((now, a.base));
                crate::sound::cue(world, crate::sound::Cue::Horn);
            }
        }

        // The words.
        let said = self
            .said
            .filter(|(at, _)| now < at + SAID_S * u64::from(HZ));
        let at = Vec2::new((window.x - WIDTH) / 2.0, top + GAP);
        let size = Vec2::new(WIDTH, HEIGHT);
        place(world, self.panel, at, size, said.is_some());
        place(world, self.text, at, size, said.is_some());
        let words = crate::lang::text(
            world,
            if said.is_some_and(|(_, base)| base) {
                "attack.base"
            } else {
                "attack.elsewhere"
            },
        );
        set_text(world, self.text, &words);

        // The arrow.
        let side = if super::touch_first(world) {
            TOUCH_ARROW
        } else {
            ARROW
        };
        let live = away.filter(|(a, _)| now.saturating_sub(a.last) <= LIVE_S * u64::from(HZ));
        let shown = live.and_then(|(_, toward)| edge(window, at.y + HEIGHT, side, toward));
        let (centre, turn) = shown.unwrap_or_default();
        place(
            world,
            self.arrow,
            centre - Vec2::splat(side / 2.0),
            Vec2::splat(side),
            shown.is_some(),
        );
        if let Some(mut s) = world.query_mut::<&mut Sprite>().get_mut(self.arrow) {
            if s.rotation != turn {
                s.rotation = turn;
            }
        }
        if shown.is_some() && clicked(world, self.arrow) {
            tracing::debug!(step = now, "the viewer follows the attack arrow");
            quick::perform(world, Quick::Alert);
        }
    }

    /// The words said of an attack off the screen, while they are; for `--test`.
    pub(super) fn saying(&self, world: &World) -> Option<String> {
        let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
        self.said
            .filter(|(at, _)| now < at + SAID_S * u64::from(HZ))
            .and_then(|_| {
                world
                    .query::<&Text>()
                    .get(self.text)
                    .map(|t| t.content.clone())
            })
    }

    /// The edge arrow, while it shows; for `--test`.
    pub(super) fn arrow(&self, world: &World) -> Option<Entity> {
        world
            .query::<&gizmo::ui::Node>()
            .get(self.arrow)
            .is_some_and(|n| n.visible && n.size.min_element() > 0.0)
            .then_some(self.arrow)
    }
}

/// Where `alert` lies, in the HUD's pixels, if off the screen. Behind the camera (no pixel shows
/// it), the way from the screen's middle is the ground's: north up.
fn off_screen(world: &World, room: Room, alert: Alert) -> Option<Vec2> {
    let window = room.size;
    let ground = Vec3::new(alert.at.x, 0.0, alert.at.y);
    let p = match gizmo::pointer::world_to_screen(world, ground) {
        Some(p) => room.from_window(p),
        None => {
            let focus = world.get_resource::<RtsCamera>()?.focus;
            window / 2.0 + (alert.at - focus) * window.max_element()
        }
    };
    let inside = p.x >= 0.0 && p.y >= 0.0 && p.x <= window.x && p.y <= window.y;
    (!inside).then_some(p)
}

/// The arrow's centre and its turn (radians, clockwise from pointing right) for a point `toward`
/// off a `window` whose top `top` pixels the HUD's panels hold: where the line from the middle of
/// the rest to it crosses a box `side / 2 + INSET` inside its edges.
pub(super) fn edge(window: Vec2, top: f32, side: f32, toward: Vec2) -> Option<(Vec2, f32)> {
    let half = side / 2.0 + INSET;
    let (low, high) = (
        Vec2::new(half, top + half),
        Vec2::new(window.x - half, window.y - half),
    );
    if low.x >= high.x || low.y >= high.y {
        return None;
    }
    let middle = (low + high) / 2.0;
    let way = toward - middle;
    if way.length_squared() < 1e-6 {
        return None;
    }
    let reach = |d: f32, lo: f32, hi: f32, from: f32| match d {
        d if d > 0.0 => (hi - from) / d,
        d if d < 0.0 => (lo - from) / d,
        _ => f32::INFINITY,
    };
    let scale = reach(way.x, low.x, high.x, middle.x).min(reach(way.y, low.y, high.y, middle.y));
    Some((middle + way * scale.min(1.0), way.y.atan2(way.x)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrow_stands_on_the_edge_toward_the_fight_and_points_at_it() {
        let window = Vec2::new(1000.0, 600.0);
        let (top, side) = (44.0, 56.0);
        let half = side / 2.0 + INSET;
        // Straight right of the middle: on the right edge, pointing right.
        let middle = Vec2::new(500.0, (top + half + 600.0 - half) / 2.0);
        let (at, turn) = edge(window, top, side, middle + Vec2::new(900.0, 0.0)).unwrap();
        assert!(
            (at - Vec2::new(1000.0 - half, middle.y)).length() < 0.01 && turn.abs() < 1e-6,
            "{at} {turn}"
        );
        // Far below: on the bottom edge, pointing down (a quarter turn clockwise).
        let (at, turn) = edge(window, top, side, middle + Vec2::new(0.0, 2000.0)).unwrap();
        assert!(
            (at.y - (600.0 - half)).abs() < 0.01
                && (turn - std::f32::consts::FRAC_PI_2).abs() < 1e-6,
            "{at} {turn}"
        );
        // Up and to the left, steeply: on the top edge under the strip.
        let (at, turn) = edge(window, top, side, Vec2::new(300.0, -900.0)).unwrap();
        assert!(
            (at.y - (top + half)).abs() < 0.01
                && at.x < 500.0
                && turn < -std::f32::consts::FRAC_PI_2,
            "{at} {turn}"
        );
        assert_eq!(
            edge(Vec2::new(60.0, 60.0), top, side, Vec2::new(900.0, 0.0)),
            None,
            "no room for it"
        );
    }
}
