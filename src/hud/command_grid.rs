//! The command grid at the bottom right: the selection's commands as 64 px buttons, each with its
//! icon and its key. A click does what the key does (`control::grid`).

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::renderer::text::FontId;
use gizmo::ui::{BackgroundColor, BorderColor, ButtonBundle, Clicked, Interaction, PositionType, Style, UiRect, Val};

use super::{label, node, place, set_fill, set_icon, set_text, BRASS, INK, WOOD};
use crate::control::grid::{self, Grid, Slot};

const BUTTON: f32 = 64.0;
const GAP: f32 = 6.0;
const PAD: f32 = 12.0;
/// The panel's size: four buttons across, three down.
pub(super) const WIDTH: f32 = 4.0 * BUTTON + 3.0 * GAP + 2.0 * PAD;
const HEIGHT: f32 = 3.0 * BUTTON + 2.0 * GAP + 2.0 * PAD;
const HOVER: Vec4 = Vec4::new(0.0742, 0.0467, 0.0242, 1.0);
/// The fill of a slot whose setting is on (repeat mode, the stance in force).
const ON: Vec4 = Vec4::new(0.1714, 0.1070, 0.0331, 1.0);

pub(super) struct Panel {
    panel: Entity,
    buttons: Vec<(Entity, Entity)>,
}

impl Panel {
    pub(super) fn spawn(world: &mut World, font: FontId) -> Self {
        let panel = node(world, WOOD, 2.0);
        let buttons = (0..12)
            .map(|_| {
                let b = world.spawn_bundle(ButtonBundle {
                    style: Style { position_type: PositionType::Absolute, border: UiRect::all(Val::Px(1.5)), ..Default::default() },
                    background_color: BackgroundColor(INK),
                    ..Default::default()
                });
                world.add_component(b, BorderColor(BRASS));
                (b, label(world, font, 14.0, TextAnchor::BottomRight))
            })
            .collect();
        Self { panel, buttons }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        let g: Grid = grid::grid(world);
        let at = Vec2::new(window.x - WIDTH, window.y - HEIGHT);
        place(world, self.panel, at, Vec2::new(WIDTH, HEIGHT), true);
        let mut clicked: Option<Slot> = None;
        for (i, (button, key)) in self.buttons.iter().enumerate() {
            let (row, col) = (i / 4, i % 4);
            let slot = g[row][col].clone();
            let b_at = at + Vec2::new(PAD + col as f32 * (BUTTON + GAP), PAD + row as f32 * (BUTTON + GAP));
            place(world, *button, b_at, Vec2::splat(BUTTON), true);
            set_icon(world, *button, slot.as_ref().map(|s| s.icon.as_str()));
            place(world, *key, b_at, Vec2::splat(BUTTON - 4.0), slot.is_some());
            set_text(world, *key, &slot.as_ref().map_or(String::new(), |s| s.key.to_uppercase()));
            let hovered = world.query::<&Interaction>().get(*button).is_some_and(|i| *i != Interaction::None);
            let fill = match &slot {
                Some(s) if s.on => ON,
                Some(_) if hovered => HOVER,
                _ => INK,
            };
            set_fill(world, *button, fill);
            if world.query::<&Clicked>().get(*button).is_some_and(|c| c.0) {
                clicked = slot;
            }
        }
        if let Some(slot) = clicked {
            let shift = world.get_resource::<Input>().is_some_and(|i| {
                ["lshift", "rshift"].iter().any(|k| code_from_name(k).is_some_and(|c| i.is_key_pressed(c)))
            });
            tracing::debug!(key = slot.key, action = ?slot.action, "grid button");
            grid::perform(world, &slot.action, shift);
        }
    }
}
