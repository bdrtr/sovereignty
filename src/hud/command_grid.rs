//! The command grid at the bottom right: the selection's commands as 64 px buttons, each with its
//! icon and its key. A click does what the key does (`control::grid`). What the stock cannot pay
//! for is drawn dim; the button under the pointer says above the panel, on thick glass, what it is —
//! name, cost, what it is for and what it does ([`super::describe`]). A slot with nothing in it is
//! a faint recess, so the buttons stand out.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, TextAnchor};
use gizmo::ui::BorderColor;

use super::describe;
use super::{
    badge, bare_button, label, panel, place, place_badge, raise, set_fill, set_icon, set_text,
    thick_panel, BUTTON_FILL, EDGE, HOVER, OVER, PRESSED,
};
use crate::control::grid::{self, Action, Grid, Slot};
use crate::data::GameData;

const BUTTON: f32 = 64.0;
const GAP: f32 = 6.0;
const PAD: f32 = 12.0;
/// The panel's size: four buttons across, three down.
pub(super) const WIDTH: f32 = 4.0 * BUTTON + 3.0 * GAP + 2.0 * PAD;
/// Its gap from the window's right and bottom edges.
pub(super) const MARGIN: f32 = 8.0;
pub(super) const HEIGHT: f32 = 3.0 * BUTTON + 2.0 * GAP + 2.0 * PAD;
/// An icon the stock cannot pay for is drawn at this brightness.
const DIM: Vec4 = Vec4::new(0.25, 0.25, 0.25, 0.6);
/// An empty slot: a faint recess in the glass, its hairline fainter.
const EMPTY: Vec4 = Vec4::new(0.0, 0.0, 0.0, 0.20);
const EMPTY_EDGE: Vec4 = Vec4::new(1.0, 1.0, 1.0, 0.05);
/// A tooltip line's height and the tooltip's width, pixels.
const TIP_LINE: f32 = 21.0;
const TIP_WIDTH: f32 = 460.0;
/// How many characters of the 16 px font fit across the tooltip, about.
const TIP_CHARS: usize = 50;

pub(super) struct Panel {
    panel: Entity,
    buttons: Vec<(Entity, Entity)>,
    tip_panel: Entity,
    tip: Entity,
}

impl Panel {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let panel = panel(world);
        let buttons = (0..12)
            .map(|_| {
                // (the setting in force is lit as a pressed button is)
                (bare_button(world), badge(world, fonts.body, 13.0))
            })
            .collect();
        let tip_panel = thick_panel(world);
        let tip = label(world, fonts.body, 16.0, TextAnchor::TopLeft);
        raise(world, &[tip_panel, tip], OVER);
        Self {
            panel,
            buttons,
            tip_panel,
            tip,
        }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        let g: Grid = grid::grid(world);
        let shown = !folded(world, &g);
        // (a finger presses no keys)
        let letters = !super::touch_first(world);
        let at = Vec2::new(window.x - WIDTH - MARGIN, window.y - HEIGHT - MARGIN);
        place(world, self.panel, at, Vec2::new(WIDTH, HEIGHT), shown);
        let mut clicked: Option<Slot> = None;
        let mut tip: Option<String> = None;
        // The price of what the pointer is on, for the strip to show what it lacks.
        let mut asked = None;
        for (i, (button, key)) in self.buttons.iter().enumerate() {
            let (row, col) = (i / 4, i % 4);
            let slot = g[row][col].clone();
            let b_at = at
                + Vec2::new(
                    PAD + col as f32 * (BUTTON + GAP),
                    PAD + row as f32 * (BUTTON + GAP),
                );
            place(world, *button, b_at, Vec2::splat(BUTTON), shown);
            set_icon(world, *button, slot.as_ref().map(|s| s.icon.as_str()));
            let shade = if slot.as_ref().is_none_or(|s| s.available) {
                Vec4::ONE
            } else {
                DIM
            };
            if let Some(mut sprite) = world.query_mut::<&mut Sprite>().get_mut(*button) {
                if sprite.color != shade {
                    sprite.color = shade;
                }
            }
            place_badge(
                world,
                *key,
                b_at,
                Vec2::splat(BUTTON),
                &slot
                    .as_ref()
                    .map_or(String::new(), |s| s.key.to_uppercase()),
                shown && letters && slot.is_some(),
            );
            // (under a finger, only while pressed: nothing hovers there)
            let hovered = super::pointed_at(world, *button);
            let fill = match &slot {
                Some(s) if s.on => PRESSED,
                Some(_) if hovered => HOVER,
                Some(_) => BUTTON_FILL,
                None => EMPTY,
            };
            set_fill(world, *button, fill);
            let edge = if slot.is_some() { EDGE } else { EMPTY_EDGE };
            if let Some(mut b) = world.query_mut::<&mut BorderColor>().get_mut(*button) {
                if b.0 != edge {
                    b.0 = edge;
                }
            }
            if hovered {
                tip = slot.as_ref().map(|s| tooltip(world, s));
                asked = slot.as_ref().and_then(|s| s.cost);
            }
            if super::clicked(world, *button) {
                clicked = slot;
            }
        }
        // Above the panel, right-aligned with it; as tall as its lines.
        let lines = tip.as_ref().map_or(1, |t| t.lines().count().max(1));
        let size = Vec2::new(TIP_WIDTH.min(window.x), lines as f32 * TIP_LINE + 12.0);
        // (above the quick buttons' row)
        let tip_at = Vec2::new(
            window.x - size.x - MARGIN,
            at.y - super::quick::row(world) - size.y - 6.0,
        );
        place(world, self.tip_panel, tip_at, size, tip.is_some());
        place(
            world,
            self.tip,
            tip_at + Vec2::new(10.0, 6.0),
            size - Vec2::new(20.0, 12.0),
            tip.is_some(),
        );
        set_text(world, self.tip, &tip.unwrap_or_default());
        world.insert_resource(super::strip::Asking(asked));
        if let Some(slot) = clicked {
            let shift = world.get_resource::<Input>().is_some_and(|i| {
                ["lshift", "rshift"]
                    .iter()
                    .any(|k| code_from_name(k).is_some_and(|c| i.is_key_pressed(c)))
            });
            tracing::debug!(key = slot.key, action = ?slot.action, "grid button");
            grid::perform(world, &slot.action, shift);
        }
    }
}

/// Whether the grid is folded away: on a touch screen, while it has nothing in it
/// (`docs/art/ui.md`: the phone's bottom panels take too much of its height to stand empty); and
/// while a replay is watched, nothing to order in it ([`super::replay`] stands there).
fn folded(world: &World, g: &Grid) -> bool {
    world
        .get_resource::<crate::sim::replay::Watching>()
        .is_some()
        || (super::touch_first(world) && g.iter().flatten().all(Option::is_none))
}

/// The box `(at, size)` of the button that does what `wanted` says, while it shows (the tutorial
/// points at it).
pub(super) fn button_box(
    world: &World,
    window: Vec2,
    wanted: impl Fn(&Action) -> bool,
) -> Option<(Vec2, Vec2)> {
    let g = grid::grid(world);
    if folded(world, &g) {
        return None;
    }
    let at = Vec2::new(window.x - WIDTH - MARGIN, window.y - HEIGHT - MARGIN);
    let i = (0..12).find(|i| g[i / 4][i % 4].as_ref().is_some_and(|s| wanted(&s.action)))?;
    let (row, col) = (i / 4, i % 4);
    Some((
        at + Vec2::new(
            PAD + col as f32 * (BUTTON + GAP),
            PAD + row as f32 * (BUTTON + GAP),
        ),
        Vec2::splat(BUTTON),
    ))
}

/// The top of what stands at the bottom right: the grid's, a replay's panel in its place, or with
/// the grid folded away the window's bottom less the margin — for what stands over it (the quick
/// buttons).
pub(super) fn top(world: &World, window: Vec2) -> f32 {
    if world
        .get_resource::<crate::sim::replay::Watching>()
        .is_some()
    {
        window.y - super::replay::HEIGHT - MARGIN
    } else if folded(world, &grid::grid(world)) {
        window.y - MARGIN
    } else {
        window.y - HEIGHT - MARGIN
    }
}

/// What a slot is: a building or a unit described from the data, anything else by its name. The
/// first line is the slot's own — its name with what limits it, at the viewer's price.
fn tooltip(world: &World, slot: &Slot) -> String {
    let title = slot.cost.map_or(slot.label.clone(), |c| {
        crate::lang::text_with(
            world,
            "describe.title",
            &[("name", &slot.label), ("cost", &describe::price(world, c))],
        )
    });
    let lines = world
        .get_resource::<GameData>()
        .map(|data| match &slot.action {
            Action::Place(building) => describe::building(world, &data, building),
            Action::Train(unit) => describe::unit(world, &data, unit),
            Action::Research(tech) => describe::tech(world, &data, tech),
            _ => Vec::new(),
        });
    let mut lines = lines.unwrap_or_default();
    match lines.first_mut() {
        Some(first) => *first = title,
        None => lines.push(title),
    }
    lines
        .iter()
        .flat_map(|l| wrap(l, TIP_CHARS))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `text` cut into lines of at most `width` characters, between words (a longer word stands alone).
pub(super) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let line = lines.last_mut().expect("never empty");
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(word.to_string());
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_long_line_wraps_between_words() {
        assert_eq!(
            super::wrap("a home for more of your people", 12),
            ["a home for", "more of your", "people"]
        );
    }
}
