//! The tutorial's tips (roadmap, phase 7: "Eğitim görevi" and "Eğitim için vurgu oku ve ipucu kutusu
//! görselleri"). While a tutorial is played (`crate::tutorial`):
//!
//! - a card of thick glass at the top left says the chapter ("Chapter 2 of 6", its title) and the step: what
//!   to do and why, how far along it is ("40 / 100"), and Next on a step that is only read; in a
//!   window too narrow to hold it beside the sovereignty bar it stands under the bar;
//! - a gold arrow points at what the step is about, bobbing: down at a button of the command grid,
//!   which a gold ring marks, or at a place on the map, its tip over the top of what stands there
//!   (the arrow is in the way of a click, so it keeps clear of the thing); from the screen's edge
//!   toward a place off the screen, where a click or a tap takes the camera to it. A step points at the first of its
//!   points the screen has: the button it is about, and failing that (nothing selected that has
//!   it) what to select.
//!
//! A step done is heard as a chime, the last as the brass call of a new age (`crate::sound`). At
//! the end the card says so and offers the main menu, or staying to play on.

use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, Text, TextAnchor};
use gizmo::ui::{BorderColor, ButtonBundle, PositionType, Style};

use super::{
    button, clicked, command_grid, label, node, place, pointed_at, raise, set_fill, set_icon,
    set_text, thick_panel, Button, Fonts, Room, BUTTON_FILL, HOVER, OVER,
};
use crate::control::grid::Action;
use crate::data::tutorial::Button as GridButton;
use crate::lang;
use crate::sim::{SimClock, HZ};
use crate::tutorial::{self, Target};
use crate::view::camera::RtsCamera;

/// The card's width, its padding, and its gap from the window's left and the strip.
const WIDTH: f32 = 360.0;
const TOUCH_WIDTH: f32 = 400.0;
const PAD: f32 = 16.0;
const MARGIN: f32 = 8.0;
/// The lines' heights: the chapter's number, its title, the progress.
const CHAPTER_LINE: f32 = 18.0;
const TITLE_LINE: f32 = 28.0;
const PROGRESS_LINE: f32 = 24.0;
/// The words' size, and how tall a line of them is (when nothing can measure them: headless).
const WORDS_PX: f32 = 16.0;
const WORDS_LINE: f32 = 22.0;
/// About how wide a letter of the words is, a share of their size (for the same).
const LETTER: f32 = 0.5;
/// The buttons: width, height (a finger's), and the gap above them.
const BUTTON: f32 = 132.0;
const BUTTON_HEIGHT: (f32, f32) = (34.0, 48.0);
const BUTTON_GAP: f32 = 10.0;
/// The arrow's side, and on a touch screen; how far it bobs, and how often a second.
const ARROW: f32 = 48.0;
const TOUCH_ARROW: f32 = 64.0;
const BOB: f32 = 8.0;
const BOBS: f32 = 1.25;
/// Its gap from what it points at.
const ARROW_GAP: f32 = 4.0;
/// How far over the top of what stands at a place on the map its tip is held, metres: clear of the
/// thing, which is still to be seen and clicked.
const HEAD_ROOM: f32 = 0.5;
/// The ring round a button: its width, its gap.
const RING: f32 = 3.0;
const RING_GAP: f32 = 3.0;
/// The guide's gold (the arrow's middle tone), for the ring.
const GOLD: Vec4 = Vec4::new(0.7991, 0.4508, 0.0612, 1.0);
/// The arrow's drawing, `assets/ui/frame/guide_arrow@64.png` (`tools/ui/guide_arrow.py`).
const ARROW_ICON: &str = "guide_arrow";

/// What the tips' buttons asked.
pub(super) enum Asked {
    /// The main menu, the tutorial done.
    Leave,
}

pub(super) struct Tips {
    panel: Entity,
    chapter: Entity,
    title: Entity,
    words: Entity,
    progress: Entity,
    /// Next on a step that is only read; the main menu at the end.
    next: Button,
    /// Staying to play on, at the end.
    stay: Button,
    /// The arrow over what is pointed at, and the one on the screen's edge (a button: a click
    /// there looks).
    arrow: Entity,
    edge: Entity,
    ring: Entity,
    /// The learner stayed after the end: nothing more is shown.
    stayed: bool,
    /// The steps passed when last shown, and whether that step was only read: a step done is
    /// heard (not one read and gone on from, which its button's click says).
    passed: Option<(usize, bool)>,
}

impl Tips {
    pub(super) fn spawn(world: &mut World, fonts: Fonts) -> Self {
        let panel = thick_panel(world);
        let chapter = label(world, fonts.body, 13.0, TextAnchor::TopLeft);
        let title = label(world, fonts.heading, 21.0, TextAnchor::TopLeft);
        let words = label(world, fonts.body, WORDS_PX, TextAnchor::TopLeft);
        let progress = label(world, fonts.heading, 15.0, TextAnchor::TopLeft);
        let next = button(world, fonts.body, 15.0);
        let stay = button(world, fonts.body, 15.0);
        let arrow = node(world, Vec4::ZERO, 0.0);
        let edge = world.spawn_bundle(ButtonBundle {
            style: Style {
                position_type: PositionType::Absolute,
                ..Default::default()
            },
            background_color: gizmo::ui::BackgroundColor(Vec4::ZERO),
            ..Default::default()
        });
        world.add_component(edge, gizmo::ui::SafeAreaRoot);
        for e in [arrow, edge] {
            set_icon(world, e, Some(ARROW_ICON));
            if let Some(mut s) = world.query_mut::<&mut Sprite>().get_mut(e) {
                // Turned about its centre.
                s.anchor = Vec2::splat(0.5);
            }
        }
        let ring = node(world, Vec4::ZERO, RING);
        world.add_component(ring, BorderColor(GOLD));
        world.add_component(ring, gizmo::ui::BorderRadius::all(5.0));
        raise(world, &[arrow, edge, ring], OVER);
        Self {
            panel,
            chapter,
            title,
            words,
            progress,
            next,
            stay,
            arrow,
            edge,
            ring,
            stayed: false,
            passed: None,
        }
    }

    /// Shows the step in a `room` whose top `top` pixels the strip holds: the card at the
    /// left under the strip where the `beside` pixels left of the sovereignty bar hold it, else
    /// under what stands in the middle (`under`: the bar and the attack's words). What its buttons
    /// asked.
    pub(super) fn update(
        &mut self,
        world: &mut World,
        room: Room,
        top: f32,
        beside: f32,
        under: f32,
    ) -> Option<Asked> {
        // A step done: a chime; the last: the brass call.
        let passed = tutorial::passed(world).map(|(n, _)| n);
        let waits = tutorial::shown(world).is_some_and(|s| s.waits);
        if let (Some(now), Some((before, read))) = (passed, self.passed) {
            if now > before && !read {
                let done = tutorial::shown(world).is_some_and(|s| s.done);
                crate::sound::cue(
                    world,
                    if done {
                        crate::sound::Cue::Fanfare
                    } else {
                        crate::sound::Cue::Chime
                    },
                );
            }
        }
        self.passed = passed.map(|n| (n, waits));
        let shown = tutorial::shown(world).filter(|s| !(s.done && self.stayed));
        let visible = shown.is_some();
        let s = shown.clone();
        let touch = super::touch_first(world);
        let width = if touch { TOUCH_WIDTH } else { WIDTH };
        let inner = width - 2.0 * PAD;

        // The words, wrapped, and how tall they stand.
        let words = s
            .as_ref()
            .map_or(String::new(), |s| lang::text(world, &s.words));
        set_text(world, self.words, &words);
        if let Some(mut t) = world.query_mut::<&mut Text>().get_mut(self.words) {
            if t.max_width != Some(inner) {
                t.max_width = Some(inner);
            }
        }
        let measured = world
            .get_resource::<gizmo::ui::ContentMeasure>()
            .map(|m| m.0.clone())
            .and_then(|m| m(world, self.words))
            .map(|size| size.y);
        let words_height = measured.unwrap_or_else(|| guessed_height(&words, inner));
        let progress = s.as_ref().and_then(|s| s.progress);
        let buttons = s.as_ref().is_some_and(|s| s.waits || s.done);
        let button_height = if touch {
            BUTTON_HEIGHT.1
        } else {
            BUTTON_HEIGHT.0
        };
        let height = PAD
            + CHAPTER_LINE
            + TITLE_LINE
            + words_height
            + if progress.is_some() {
                PROGRESS_LINE
            } else {
                0.0
            }
            + if buttons {
                BUTTON_GAP + button_height
            } else {
                0.0
            }
            + PAD;

        // The card.
        let fits = beside - 2.0 * MARGIN >= width;
        let at = Vec2::new(MARGIN, if fits { top } else { under } + MARGIN);
        let size = Vec2::new(width, height);
        place(world, self.panel, at, size, visible);
        let mut y = at.y + PAD;
        place(
            world,
            self.chapter,
            Vec2::new(at.x + PAD, y),
            Vec2::new(inner, CHAPTER_LINE),
            visible,
        );
        let (number, of) = s.as_ref().map_or((0, 0), |s| s.chapter);
        let chapter = if s.as_ref().is_some_and(|s| s.done) {
            String::new()
        } else {
            lang::text_with(
                world,
                "tutorial.chapter",
                &[("n", &number.to_string()), ("of", &of.to_string())],
            )
        };
        set_text(world, self.chapter, &chapter);
        y += CHAPTER_LINE;
        place(
            world,
            self.title,
            Vec2::new(at.x + PAD, y),
            Vec2::new(inner, TITLE_LINE),
            visible,
        );
        let title = s
            .as_ref()
            .map_or(String::new(), |s| lang::text(world, &s.title));
        set_text(world, self.title, &title);
        y += TITLE_LINE;
        place(
            world,
            self.words,
            Vec2::new(at.x + PAD, y),
            Vec2::new(inner, words_height),
            visible,
        );
        y += words_height;
        place(
            world,
            self.progress,
            Vec2::new(at.x + PAD, y + 4.0),
            Vec2::new(inner, PROGRESS_LINE - 4.0),
            visible && progress.is_some(),
        );
        let (have, need) = progress.unwrap_or_default();
        let counted = lang::text_with(
            world,
            "tutorial.progress",
            &[
                ("have", &lang::thousands(world, have.min(need))),
                ("need", &lang::thousands(world, need)),
            ],
        );
        set_text(world, self.progress, &counted);

        // Next, or at the end the main menu and staying.
        let done = s.as_ref().is_some_and(|s| s.done);
        let row = at.y + height - PAD - button_height;
        let right = at.x + width - PAD - BUTTON;
        let next_at = Vec2::new(right, row);
        let stay_at = Vec2::new(right - BUTTON - BUTTON_GAP, row);
        let mut asked = None;
        for ((b, text), place_at, shown_here, key) in [
            (
                self.next,
                next_at,
                visible && buttons,
                if done {
                    "menu.main_menu"
                } else {
                    "tutorial.next"
                },
            ),
            (self.stay, stay_at, visible && done, "tutorial.stay"),
        ] {
            place(
                world,
                b,
                place_at,
                Vec2::new(BUTTON, button_height),
                shown_here,
            );
            place(
                world,
                text,
                place_at,
                Vec2::new(BUTTON, button_height),
                shown_here,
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
        }
        if visible && buttons && clicked(world, self.next.0) {
            if done {
                tracing::info!("the learner leaves the finished tutorial for the main menu");
                asked = Some(Asked::Leave);
            } else {
                tutorial::go_on(world);
            }
        }
        if visible && done && clicked(world, self.stay.0) {
            tracing::info!("the learner stays on after the tutorial");
            self.stayed = true;
        }

        // The arrow.
        let side = if touch { TOUCH_ARROW } else { ARROW };
        let clock = world
            .get_resource::<SimClock>()
            .map_or(0.0, |c| c.step as f32 + c.alpha())
            / HZ as f32;
        let wave = (clock * BOBS * std::f32::consts::TAU).sin() * 0.5 + 0.5;
        let bob = wave * BOB;
        let targets = s.map(|s| s.targets).unwrap_or_default();
        let pointing = targets.iter().find_map(|t| aim(world, room, top, side, t));
        let (over, ring, edge) = match pointing {
            Some(Aim::Over(p)) => (
                Some((
                    p - Vec2::new(0.0, side / 2.0 + ARROW_GAP + bob),
                    std::f32::consts::FRAC_PI_2,
                )),
                None,
                None,
            ),
            Some(Aim::Under(p)) => (
                Some((
                    p + Vec2::new(0.0, side / 2.0 + ARROW_GAP + bob),
                    -std::f32::consts::FRAC_PI_2,
                )),
                None,
                None,
            ),
            Some(Aim::Button(b_at, b_size)) => (
                Some((
                    Vec2::new(
                        b_at.x + b_size.x / 2.0,
                        b_at.y - side / 2.0 - ARROW_GAP - bob,
                    ),
                    std::f32::consts::FRAC_PI_2,
                )),
                Some((b_at, b_size)),
                None,
            ),
            Some(Aim::Edge(centre, turn, ground)) => (None, None, Some((centre, turn, ground))),
            None => (None, None, None),
        };
        let shown_arrow = visible && !done;
        let (centre, turn) = over.unwrap_or_default();
        place(
            world,
            self.arrow,
            centre - Vec2::splat(side / 2.0),
            Vec2::splat(side),
            shown_arrow && over.is_some(),
        );
        turn_to(world, self.arrow, turn);
        let (edge_at, edge_turn, ground) = edge.unwrap_or((Vec2::ZERO, 0.0, Vec2::ZERO));
        place(
            world,
            self.edge,
            edge_at - Vec2::splat(side / 2.0),
            Vec2::splat(side),
            shown_arrow && edge.is_some(),
        );
        turn_to(world, self.edge, edge_turn);
        let (ring_at, ring_size) = ring.unwrap_or_default();
        let around = Vec2::splat(RING + RING_GAP);
        place(
            world,
            self.ring,
            ring_at - around,
            ring_size + 2.0 * around,
            shown_arrow && ring.is_some(),
        );
        if let Some(mut b) = world.query_mut::<&mut BorderColor>().get_mut(self.ring) {
            let glow = GOLD.truncate().extend(0.55 + 0.45 * wave);
            if b.0 != glow {
                b.0 = glow;
            }
        }
        if shown_arrow && edge.is_some() && clicked(world, self.edge) {
            tracing::debug!(
                x = ground.x,
                z = ground.y,
                "the learner follows the tutorial's arrow"
            );
            if let Some(mut camera) = world.get_resource_mut::<RtsCamera>() {
                camera.look_at(ground);
            }
        }
        asked
    }

    /// The step's words while they show, whether the arrow points, and whether at a button of the
    /// command grid, ringed (for `--test`).
    pub(super) fn showing(&self, world: &World) -> Option<(String, bool, bool)> {
        let shows = |e: Entity| {
            world
                .query::<&gizmo::ui::Node>()
                .get(e)
                .is_some_and(|n| n.visible && n.size.min_element() > 0.0)
        };
        if !shows(self.panel) {
            return None;
        }
        let words = world
            .query::<&Text>()
            .get(self.words)
            .map(|t| t.content.clone())
            .unwrap_or_default();
        Some((
            words,
            shows(self.arrow) || shows(self.edge),
            shows(self.ring),
        ))
    }

    /// The Next button, while it shows (for `--test`).
    pub(super) fn next(&self) -> Entity {
        self.next.0
    }
}

/// Where the arrow goes for a target.
enum Aim {
    /// Over a point on the screen, pointing down at it.
    Over(Vec2),
    /// Under one too near the top, pointing up.
    Under(Vec2),
    /// Over a button of the command grid, its box.
    Button(Vec2, Vec2),
    /// On the screen's edge toward a place off it: the arrow's centre, its turn, the place on the
    /// ground.
    Edge(Vec2, f32, Vec2),
}

/// Where the arrow goes for `target`, if the screen has it: a button only while it shows.
fn aim(world: &World, room: Room, top: f32, side: f32, target: &Target) -> Option<Aim> {
    let window = room.size;
    match target {
        Target::Button(b) => command_grid::button_box(world, window, |a| does(b, a))
            .map(|(at, size)| Aim::Button(at, size)),
        Target::Ground(ground) => {
            let point = Vec3::new(ground.x, top_at(world, *ground) + HEAD_ROOM, ground.y);
            let p = match gizmo::pointer::world_to_screen(world, point) {
                Some(p) => room.from_window(p),
                None => {
                    let focus = world.get_resource::<RtsCamera>()?.focus;
                    window / 2.0 + (*ground - focus) * window.max_element()
                }
            };
            let inside = p.x >= 0.0 && p.x <= window.x && p.y >= top && p.y <= window.y;
            if inside {
                return Some(if p.y - side - ARROW_GAP - BOB < top {
                    Aim::Under(p)
                } else {
                    Aim::Over(p)
                });
            }
            super::attack::edge(window, top, side, p)
                .map(|(centre, turn)| Aim::Edge(centre, turn, *ground))
        }
    }
}

/// How tall what stands at `ground` is, metres: twice the height of its view's centre, where a
/// click on it is aimed (`gizmo::rts::Selectable`); nothing where nothing stands.
fn top_at(world: &World, ground: Vec2) -> f32 {
    let views = world.query::<(&gizmo::rts::Selectable, &Transform)>();
    let top = views
        .iter()
        .map(|(s, t)| {
            (
                s.height * 2.0,
                s.radius,
                Vec2::new(t.position.x, t.position.z).distance(ground),
            )
        })
        .filter(|(_, radius, away)| *away <= radius.max(1.0))
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map_or(0.0, |(top, _, _)| top);
    top
}

/// Whether a grid button doing `action` is the tutorial's `button`.
fn does(button: &GridButton, action: &Action) -> bool {
    match (button, action) {
        (GridButton::Page(page), Action::Page(Some(p))) => page == p,
        (GridButton::Build(kind), Action::Place(k)) => kind == k,
        (GridButton::Train(unit), Action::Train(u)) => unit == u,
        (GridButton::Advance, Action::Advance) | (GridButton::Line, Action::Line) => true,
        _ => false,
    }
}

/// Turns sprite `e` to `turn` radians, clockwise from pointing right.
fn turn_to(world: &mut World, e: Entity, turn: f32) {
    if let Some(mut s) = world.query_mut::<&mut Sprite>().get_mut(e) {
        if s.rotation != turn {
            s.rotation = turn;
        }
    }
}

/// How tall `words` stand wrapped at `width`, guessed from their letters (where nothing can lay
/// them out: headless).
fn guessed_height(words: &str, width: f32) -> f32 {
    let per_line = (width / (WORDS_PX * LETTER)).max(1.0);
    let lines: f32 = words
        .split('\n')
        .map(|l| (l.chars().count() as f32 / per_line).ceil().max(1.0))
        .sum();
    lines * WORDS_LINE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_of_the_grid_is_the_tutorials_by_what_it_does() {
        assert!(does(
            &GridButton::Build("house".into()),
            &Action::Place("house".into())
        ));
        assert!(!does(
            &GridButton::Build("house".into()),
            &Action::Place("mill".into())
        ));
        assert!(does(
            &GridButton::Page(crate::data::BuildMenu::Economy),
            &Action::Page(Some(crate::data::BuildMenu::Economy))
        ));
        assert!(
            !does(
                &GridButton::Page(crate::data::BuildMenu::Economy),
                &Action::Page(None)
            ),
            "back to the pages is not a page"
        );
        assert!(
            does(&GridButton::Advance, &Action::Advance)
                && !does(&GridButton::Line, &Action::Advance)
        );
    }

    #[test]
    fn words_guessed_wrap_into_as_many_lines_as_their_letters_take() {
        let one = guessed_height("Short.", 300.0);
        assert_eq!(one, WORDS_LINE);
        let long = "word ".repeat(40);
        assert!(
            guessed_height(&long, 300.0) >= 4.0 * WORDS_LINE,
            "200 letters at about 37 a line"
        );
        assert_eq!(
            guessed_height("a\nb", 300.0),
            2.0 * WORDS_LINE,
            "a line break is a line"
        );
    }
}
