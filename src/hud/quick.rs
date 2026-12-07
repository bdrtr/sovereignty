//! The quick buttons (design document, section 10; `docs/art/ui.md`): at the right edge in a row
//! over the command grid — the whole army, the next idle villager, the home base, the last alert,
//! the logistics view ([`crate::control::quick`]). One with nowhere to go is drawn dim; the
//! logistics view's is lit while it is on. The one under the pointer (on a touch screen, pressed)
//! says what it is above the row.

use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, TextAnchor};
use gizmo::ui::{BorderRadius, ButtonBundle, PositionType, Style, UiRect, Val};

use super::{clicked, ink_label, parchment, place, pointed_at, raise, set_fill, set_icon, set_text, BRASS, INK, OVER};
use crate::control::quick::{self, Quick};

/// A button's side, and the gap between two and above the grid.
pub(super) const BUTTON: f32 = 54.0;
const GAP: f32 = 6.0;
/// What the row takes above the command grid, for what stands over the grid.
pub(super) const ROW: f32 = BUTTON + GAP + 4.0;
const ON: Vec4 = Vec4::new(0.1714, 0.1070, 0.0331, 1.0);
const DIM: Vec4 = Vec4::new(0.3, 0.3, 0.3, 0.6);

const BUTTONS: [(Quick, &str, &str); 5] = [
    (Quick::Army, "swordsman", "Select the whole army"),
    (Quick::Idle, "idle_villager", "Next idle villager (.)"),
    (Quick::Home, "town_center", "Home base"),
    (Quick::Alert, "attack", "Last alert"),
    (Quick::Logistics, "logistics", "Logistics view (L)"),
];

pub(super) struct QuickButtons {
    buttons: Vec<Entity>,
    tip_panel: Entity,
    tip: Entity,
}

impl QuickButtons {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let buttons = BUTTONS
            .iter()
            .map(|(_, icon, _)| {
                let b = world.spawn_bundle(ButtonBundle {
                    style: Style { position_type: PositionType::Absolute, border: UiRect::all(Val::Px(1.5)), ..Default::default() },
                    background_color: gizmo::ui::BackgroundColor(INK),
                    ..Default::default()
                });
                world.add_component(b, gizmo::ui::BorderColor(BRASS));
                world.add_component(b, BorderRadius::all(3.0));
                set_icon(world, b, Some(icon));
                b
            })
            .collect();
        let tip_panel = parchment(world);
        let tip = ink_label(world, fonts.body, 16.0, TextAnchor::Center);
        raise(world, &[tip_panel, tip], OVER);
        Self { buttons, tip_panel, tip }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        let grid_top = window.y - super::command_grid::HEIGHT - super::command_grid::MARGIN;
        let y = grid_top - BUTTON - GAP;
        let right = window.x - super::command_grid::MARGIN;
        let mut tip: Option<(&str, f32)> = None;
        let mut pressed = None;
        for (i, (&b, &(what, _, label))) in self.buttons.iter().zip(BUTTONS.iter()).enumerate() {
            let x = right - (BUTTONS.len() - i) as f32 * (BUTTON + GAP) + GAP;
            place(world, b, Vec2::new(x, y), Vec2::splat(BUTTON), true);
            let available = quick::available(world, what);
            let shade = if available { Vec4::ONE } else { DIM };
            if let Some(mut sprite) = world.query_mut::<&mut Sprite>().get_mut(b) {
                if sprite.color != shade {
                    sprite.color = shade;
                }
            }
            let pointed = pointed_at(world, b);
            set_fill(world, b, if quick::on(world, what) || pointed { ON } else { INK });
            if pointed {
                tip = Some((label, x + BUTTON / 2.0));
            }
            if clicked(world, b) && available {
                pressed = Some(what);
            }
        }
        let size = Vec2::new(230.0, 28.0);
        let at = tip.map_or(Vec2::ZERO, |(_, centre)| Vec2::new((centre - size.x / 2.0).min(right - size.x), y - size.y - 6.0));
        place(world, self.tip_panel, at, size, tip.is_some());
        place(world, self.tip, at, size, tip.is_some());
        set_text(world, self.tip, tip.map_or("", |(t, _)| t));
        if let Some(what) = pressed {
            quick::perform(world, what);
        }
    }
}
