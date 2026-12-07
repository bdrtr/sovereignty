//! While a line is being dragged — a road, a wall, a fence — what it will cost, beside the pointer
//! (design document, section 2: "the game shows the cost as you drag"): how many pieces go on free
//! ground, and their price together.

use gizmo::core::input::Input;
use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::rts::{PlacementGrid, Placing};

use super::{describe, label, panel, place, set_text};
use crate::data::{Cost, GameData};

const WIDTH: f32 = 230.0;
const HEIGHT: f32 = 26.0;

pub(super) struct LineCost {
    panel: Entity,
    text: Entity,
}

impl LineCost {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        Self { panel: panel(world, 1.0), text: label(world, fonts.body, 15.0, TextAnchor::Center) }
    }

    pub(super) fn update(&self, world: &mut World, room: super::Room) {
        let shown = line_cost(world);
        let pointer = world.get_resource::<Input>().map_or(Vec2::ZERO, |i| {
            let (x, y) = i.mouse_position();
            Vec2::new(x, y)
        });
        let at = room.from_window(pointer) + Vec2::new(18.0, 18.0);
        place(world, self.panel, at, Vec2::new(WIDTH, HEIGHT), shown.is_some());
        place(world, self.text, at, Vec2::new(WIDTH, HEIGHT), shown.is_some());
        set_text(world, self.text, &shown.unwrap_or_default());
    }
}

/// "12 pieces: 12 wood" for the line being dragged; `None` when none is.
fn line_cost(world: &World) -> Option<String> {
    let placing = *world.get_resource::<Placing>()?;
    if !placing.line || placing.anchor.is_none() {
        return None;
    }
    let ground = gizmo::pointer::cursor_on_plane(world, Vec3::ZERO, Vec3::Y)?;
    let grid = world.get_resource::<PlacementGrid>()?;
    let pieces = placing.cells(&grid, ground).into_iter().filter(|c| grid.is_free(*c)).count() as u32;
    let data = world.get_resource::<GameData>()?;
    let kind = data.buildings.keys().nth(placing.kind as usize)?;
    let viewer = world.get_resource::<crate::view::Viewer>().map_or(crate::sim::PlayerId(0), |v| v.player);
    // Each piece paid exactly; the whole line shown to the nearest whole.
    let one = crate::sim::modifiers::exact_price(world, viewer, kind);
    let whole = |micro: u64| ((micro * u64::from(pieces)) as f64 / crate::sim::economy::MICRO as f64).round() as u32;
    let all = Cost { food: whole(one.food), wood: whole(one.wood), gold: whole(one.gold) };
    Some(format!("{pieces} {}: {}", if pieces == 1 { "piece" } else { "pieces" }, describe::price(all)))
}
