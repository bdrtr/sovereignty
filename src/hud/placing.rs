//! Placing a building or laying a line.
//!
//! While a line is being dragged — a road, a wall, a fence — what it will cost, beside the pointer
//! (design document, section 2: "the game shows the cost as you drag"): how many pieces go on free
//! ground, and their price together.
//!
//! On a touch screen a finger cannot click where it means without covering it, so the building's
//! ghost stays where the finger left it and is put down by a button ([`Confirm`]), and a line drawn
//! by a drag is laid by it too; the other button gives up placing.

use gizmo::core::input::Input;
use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::rts::{PlacementGrid, Placing, RtsTouch};

use super::{
    button, clicked, describe, label, panel, place, pointed_at, set_fill, set_text, touch_first,
    Button, BUTTON_FILL, PRESSED,
};
use crate::data::{Cost, GameData};

const WIDTH: f32 = 230.0;
const HEIGHT: f32 = 26.0;

pub(super) struct LineCost {
    panel: Entity,
    text: Entity,
}

impl LineCost {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        Self {
            panel: panel(world),
            text: label(world, fonts.body, 15.0, TextAnchor::Center),
        }
    }

    pub(super) fn update(&self, world: &mut World, room: super::Room) {
        let shown = line_cost(world);
        let pointer = world.get_resource::<Input>().map_or(Vec2::ZERO, |i| {
            let (x, y) = i.mouse_position();
            Vec2::new(x, y)
        });
        let at = room.from_window(pointer) + Vec2::new(18.0, 18.0);
        place(
            world,
            self.panel,
            at,
            Vec2::new(WIDTH, HEIGHT),
            shown.is_some(),
        );
        place(
            world,
            self.text,
            at,
            Vec2::new(WIDTH, HEIGHT),
            shown.is_some(),
        );
        set_text(world, self.text, &shown.unwrap_or_default());
    }
}

/// "12 pieces: 12 wood" for the line being dragged; `None` when none is.
fn line_cost(world: &World) -> Option<String> {
    let placing = *world.get_resource::<Placing>()?;
    if !placing.line || placing.anchor.is_none() {
        return None;
    }
    let grid = world.get_resource::<PlacementGrid>()?;
    // (on a touch screen, where the finger left the line's end)
    let ground = placing
        .held_at(&grid)
        .or_else(|| gizmo::pointer::cursor_on_plane(world, Vec3::ZERO, Vec3::Y))?;
    let pieces = placing
        .cells(&grid, ground)
        .into_iter()
        .filter(|c| grid.is_free(*c))
        .count() as u32;
    let data = world.get_resource::<GameData>()?;
    let kind = data.buildings.keys().nth(placing.kind as usize)?;
    let viewer = world
        .get_resource::<crate::view::Viewer>()
        .map_or(crate::sim::PlayerId(0), |v| v.player);
    // Each piece paid exactly; the whole line shown to the nearest whole.
    let one = crate::sim::modifiers::exact_price(world, viewer, kind);
    let whole = |micro: u64| {
        ((micro * u64::from(pieces)) as f64 / crate::sim::economy::MICRO as f64).round() as u32
    };
    let all = Cost {
        food: whole(one.food),
        wood: whole(one.wood),
        gold: whole(one.gold),
    };
    Some(crate::lang::count(
        world,
        "placing.pieces",
        i64::from(pieces),
        &[("cost", &describe::price(world, all))],
    ))
}

/// A button's size and the gap between the two, and above the command grid.
const BUTTON: Vec2 = Vec2::new(150.0, 64.0);
const GAP: f32 = 10.0;

/// The touch screen's two buttons while placing: put it down (or lay the line), and give up.
pub(super) struct Confirm {
    yes: Button,
    no: Button,
}

impl Confirm {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let yes = button(world, fonts.heading, 20.0);
        let no = button(world, fonts.heading, 20.0);
        Self { yes, no }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        let placing = world.get_resource::<Placing>().map(|p| *p);
        let shown = placing.filter(|_| touch_first(world));
        // Until a finger has shown where, there is nothing to confirm.
        let ready = shown.is_some_and(|p| p.held.is_some() && (!p.line || p.anchor.is_some()));
        let right = window.x - super::command_grid::MARGIN;
        let y = super::command_grid::top(world, window) - super::quick::row(world) - BUTTON.y - GAP;
        let (no_at, yes_at) = (
            Vec2::new(right - BUTTON.x, y),
            Vec2::new(right - 2.0 * BUTTON.x - GAP, y),
        );
        let yes = crate::lang::text(
            world,
            if shown.is_some_and(|p| p.line) {
                "placing.lay"
            } else {
                "placing.build"
            },
        );
        set_text(world, self.yes.1, &yes);
        let cancel = crate::lang::text(world, "button.cancel");
        set_text(world, self.no.1, &cancel);
        for ((b, text), at, on) in [(self.yes, yes_at, ready), (self.no, no_at, shown.is_some())] {
            place(world, b, at, BUTTON, on);
            place(world, text, at, BUTTON, on);
            set_fill(
                world,
                b,
                if pointed_at(world, b) {
                    PRESSED
                } else {
                    BUTTON_FILL
                },
            );
        }
        if ready && clicked(world, self.yes.0) {
            if let Some(mut touch) = world.get_resource_mut::<RtsTouch>() {
                touch.confirm = true;
            }
        }
        if shown.is_some() && clicked(world, self.no.0) {
            world.remove_resource::<Placing>();
            tracing::debug!("placing given up");
        }
    }
}
