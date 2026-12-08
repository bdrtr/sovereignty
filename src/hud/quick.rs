//! The quick buttons (design document, section 10; `docs/art/ui.md`): at the right edge in a row
//! over the command grid — the whole army, the next idle villager, the home base, the last alert,
//! the logistics view ([`crate::control::quick`]). One with nowhere to go is drawn dim; the
//! logistics view's is lit while it is on. The one under the pointer (on a touch screen, pressed)
//! says what it is above the row.

use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, TextAnchor};
use gizmo::ui::{BorderRadius, ButtonBundle, PositionType, Style, UiRect, Val};

use super::{clicked, ink_label, parchment, place, pointed_at, raise, set_button_fill, set_icon, set_text, BRASS, INK, OVER};
use crate::control::quick::{self, Quick};

/// A button's side — on a touch screen the grid's, a finger's 48 dp — and the gap between two and
/// above the grid.
const BUTTON: f32 = 54.0;
const TOUCH_BUTTON: f32 = 64.0;
const GAP: f32 = 6.0;

fn side(world: &World) -> f32 {
    if super::touch_first(world) { TOUCH_BUTTON } else { BUTTON }
}

/// What the row takes above the command grid, for what stands over it.
pub(super) fn row(world: &World) -> f32 {
    side(world) + GAP + 4.0
}
const ON: Vec4 = Vec4::new(0.1714, 0.1070, 0.0331, 1.0);
const DIM: Vec4 = Vec4::new(0.3, 0.3, 0.3, 0.6);

/// Each button: what it does, its icon and its tip's key.
const BUTTONS: [(Quick, &str, &str); 5] = [
    (Quick::Army, "swordsman", "quick.army"),
    (Quick::Idle, "idle_villager", "quick.idle"),
    (Quick::Home, "town_center", "quick.home"),
    (Quick::Alert, "attack", "quick.alert"),
    (Quick::Logistics, "logistics", "quick.logistics"),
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
                world.add_component(b, gizmo::ui::SafeAreaRoot);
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
        let grid_top = super::command_grid::top(world, window);
        let button = side(world);
        let y = grid_top - button - GAP;
        let right = window.x - super::command_grid::MARGIN;
        let mut tip: Option<(&str, f32)> = None;
        let mut pressed = None;
        for (i, (&b, &(what, _, label))) in self.buttons.iter().zip(BUTTONS.iter()).enumerate() {
            let x = right - (BUTTONS.len() - i) as f32 * (button + GAP) + GAP;
            place(world, b, Vec2::new(x, y), Vec2::splat(button), true);
            let available = quick::available(world, what);
            let shade = if available { Vec4::ONE } else { DIM };
            if let Some(mut sprite) = world.query_mut::<&mut Sprite>().get_mut(b) {
                if sprite.color != shade {
                    sprite.color = shade;
                }
            }
            let pointed = pointed_at(world, b);
            set_button_fill(world, b, if quick::on(world, what) || pointed { ON } else { INK }, true);
            if pointed {
                tip = Some((label, x + button / 2.0));
            }
            if clicked(world, b) && available {
                pressed = Some(what);
            }
        }
        let size = Vec2::new(230.0, 28.0);
        let at = tip.map_or(Vec2::ZERO, |(_, centre)| Vec2::new((centre - size.x / 2.0).min(right - size.x), y - size.y - 6.0));
        place(world, self.tip_panel, at, size, tip.is_some());
        place(world, self.tip, at, size, tip.is_some());
        let words = tip.map_or(String::new(), |(key, _)| crate::lang::text(world, key));
        set_text(world, self.tip, &words);
        if let Some(what) = pressed {
            quick::perform(world, what);
        }
    }
}
