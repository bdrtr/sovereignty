//! The resource strip along the top: food, wood, gold, population (used / cap), idle villagers;
//! when the next raid comes; the age at the right.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::renderer::text::FontId;

use super::{label, node, place, set_icon, set_text, WOOD};
use crate::data::{GameData, Resource};
use crate::sim::{population, worker, SimClock, Stocks, HZ};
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
    raid: Entity,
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
        let raid = label(world, font, 18.0, TextAnchor::CenterLeft);
        let age = label(world, font, 18.0, TextAnchor::CenterRight);
        Self { panel, items, raid, age }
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
        // Between the items and the age; in a window too narrow for that, just under the strip at
        // the left.
        let next = next_raid(world);
        let between = 16.0 + ITEMS.len() as f32 * ITEM;
        let raid_at = if between + 200.0 < window.x - 216.0 { Vec2::new(between, 0.0) } else { Vec2::new(16.0, HEIGHT + 4.0) };
        let coming = next.is_some();
        place(world, self.raid, raid_at, Vec2::new(200.0, if raid_at.y > 0.0 { 24.0 } else { HEIGHT }), coming);
        set_text(world, self.raid, &next.unwrap_or_default());
        // At the right of the strip; in a window too narrow for the items and it, at the right
        // under the strip, below the controls hint.
        let items_end = 16.0 + ITEMS.len() as f32 * ITEM;
        if items_end < window.x - 216.0 {
            place(world, self.age, Vec2::new(window.x - 216.0, 0.0), Vec2::new(200.0, HEIGHT), true);
        } else {
            place(world, self.age, Vec2::new(window.x - 216.0, HEIGHT + 30.0), Vec2::new(200.0, 24.0), true);
        }
        let age = world.get_resource::<crate::view::Viewer>().map_or(crate::data::Age::Tribal, |v| crate::sim::age::of(world, v.player));
        set_text(world, self.age, &super::notice::age_name(age));
    }
}

/// "Raid in m:ss" until the next scripted wave (`match.ron`'s `waves`); `None` after the last.
fn next_raid(world: &World) -> Option<String> {
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step) as f32 / HZ as f32;
    let data = world.get_resource::<GameData>()?;
    let at = data.rules.waves.iter().map(|w| w.at).filter(|&at| at > now).min_by(f32::total_cmp)?;
    let left = (at - now).ceil() as u32;
    Some(format!("Raid in {}:{:02}", left / 60, left % 60))
}
