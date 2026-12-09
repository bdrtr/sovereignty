//! The counter over each of the viewer's local stores (design document, section 2: "it shows a
//! counter above it"): how much it holds, and of how much, floating over the building while it is
//! on screen. A store that writes to the main stock has none.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{label, panel, place, set_text};
use crate::data::GameData;
use crate::sim::{depot, SimBuilding, Store};
use crate::view::{SimView, Viewer};

const WIDTH: f32 = 96.0;
const HEIGHT: f32 = 22.0;
/// How far over the building's ground the counter floats, metres.
const ABOVE: f32 = 5.0;

/// A pool of counters, one panel and label each, shown as many as there are stores on screen.
pub(super) struct StoreCounters {
    fonts: super::Fonts,
    shown: Vec<(Entity, Entity)>,
}

impl StoreCounters {
    pub(super) fn spawn(fonts: super::Fonts) -> Self {
        Self {
            fonts,
            shown: Vec::new(),
        }
    }

    pub(super) fn update(&mut self, world: &mut World, room: super::Room) {
        let window = room.size;
        let viewer = world.get_resource::<Viewer>().map(|v| v.player);
        let stores: Vec<(Vec3, String)> = {
            let views = world.query::<(&SimView, &Transform)>();
            let buildings = world.query::<&SimBuilding>();
            let held = world.query::<&Store>();
            let data = world.get_resource::<GameData>();
            views
                .iter()
                .filter_map(|(v, t)| {
                    let b = buildings.get(v.sim)?;
                    if Some(b.owner) != viewer
                        || b.accepts.is_empty()
                        || depot::is_main(world, v.sim)
                    {
                        return None;
                    }
                    let total = held.get(v.sim).map_or(0, |s| s.total());
                    let of = data
                        .as_ref()
                        .and_then(|d| d.buildings.get(&b.kind).and_then(|d| d.capacity))
                        .map(|c| format!(" / {c}"))
                        .unwrap_or_default();
                    Some((t.position + Vec3::Y * ABOVE, format!("{total}{of}")))
                })
                .collect()
        };
        let on_screen: Vec<(Vec2, String)> = stores
            .into_iter()
            .filter_map(|(at, text)| {
                gizmo::pointer::world_to_screen(world, at).map(|p| (room.from_window(p), text))
            })
            .filter(|(p, _)| p.x > 0.0 && p.y > 0.0 && p.x < window.x && p.y < window.y)
            .collect();
        while self.shown.len() < on_screen.len() {
            let pair = (
                panel(world),
                label(world, self.fonts.body, 15.0, TextAnchor::Center),
            );
            // Under the panels: a store behind the strip must not show its counter over it.
            super::raise(world, &[pair.0, pair.1], super::OVER_WORLD);
            self.shown.push(pair);
        }
        for (i, &(panel, text)) in self.shown.iter().enumerate() {
            match on_screen.get(i) {
                Some((p, words)) => {
                    let at = Vec2::new(p.x - WIDTH / 2.0, p.y - HEIGHT / 2.0);
                    place(world, panel, at, Vec2::new(WIDTH, HEIGHT), true);
                    place(world, text, at, Vec2::new(WIDTH, HEIGHT), true);
                    set_text(world, text, words);
                }
                None => {
                    place(world, panel, Vec2::ZERO, Vec2::ZERO, false);
                    place(world, text, Vec2::ZERO, Vec2::ZERO, false);
                }
            }
        }
    }
}
