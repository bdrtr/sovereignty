//! The resource strip along the top: food, wood, gold, population (used / cap), idle villagers;
//! the age at the right.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::renderer::text::FontId;

use super::{label, node, place, set_icon, set_text, WOOD};
use crate::data::Resource;
use crate::sim::{population, worker, Stocks};
use crate::view::Viewer;

/// The strip's height, pixels (`tools/ui/wireframe.py`).
const HEIGHT: f32 = 44.0;
/// Each item's width: a 32 px icon and its number.
const ITEM: f32 = 150.0;
const ICON: f32 = 32.0;
/// What the strip shows, in order, by icon.
const ITEMS: [&str; 5] = ["food", "wood", "gold", "population", "idle_villager"];

pub(super) struct Strip {
    panel: Entity,
    items: Vec<(Entity, Entity)>,
    age: Entity,
}

impl Strip {
    pub(super) fn spawn(world: &mut World, font: FontId) -> Self {
        let panel = node(world, WOOD, 2.0);
        let items = ITEMS
            .iter()
            .map(|name| {
                let icon = node(world, Vec4::ZERO, 0.0);
                set_icon(world, icon, Some(name));
                (icon, label(world, font, 18.0, TextAnchor::CenterLeft))
            })
            .collect();
        let age = label(world, font, 18.0, TextAnchor::CenterRight);
        Self { panel, items, age }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        place(world, self.panel, Vec2::ZERO, Vec2::new(window.x, HEIGHT), true);
        let Some(player) = world.get_resource::<Viewer>().map(|v| v.player) else { return };
        let stock = world.get_resource::<Stocks>().and_then(|s| s.0.get(&player).copied()).unwrap_or_default();
        let pop = population(world, player);
        let idle = worker::idle_count(world, player);
        let values = [
            stock.whole(Resource::Food).to_string(),
            stock.whole(Resource::Wood).to_string(),
            stock.whole(Resource::Gold).to_string(),
            format!("{}/{}", pop.used, pop.cap),
            idle.to_string(),
        ];
        for (i, ((icon, text), value)) in self.items.iter().zip(values).enumerate() {
            let x = 16.0 + i as f32 * ITEM;
            place(world, *icon, Vec2::new(x, (HEIGHT - ICON) / 2.0), Vec2::splat(ICON), true);
            place(world, *text, Vec2::new(x + ICON + 8.0, 0.0), Vec2::new(ITEM - ICON - 16.0, HEIGHT), true);
            set_text(world, *text, &value);
        }
        place(world, self.age, Vec2::new(window.x - 216.0, 0.0), Vec2::new(200.0, HEIGHT), true);
        set_text(world, self.age, "Tribal Age");
    }
}
