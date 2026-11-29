//! Text over the game: the viewer's stock line, and why a changed data file was refused.

use gizmo::prelude::*;
use gizmo::renderer::components::{Text, TextAnchor};
use gizmo::renderer::text::FontId;

use crate::data::Resource;
use crate::sim::{Population, Stock};

/// The labels over the game (a resource; only a windowed game has one).
#[derive(Clone, Copy, Debug)]
pub struct Hud {
    stock: Entity,
    data_error: Entity,
}

/// Puts the HUD's labels in the top-left corner: the viewer's stock line, and under it the data
/// error, if any.
pub fn spawn(world: &mut World, font: FontId) {
    let stock = world.spawn_bundle((Text::pinned("", font, 20.0, TextAnchor::TopLeft, Vec2::new(12.0, 12.0)),));
    let data_error = world.spawn_bundle((Text::pinned("", font, 18.0, TextAnchor::TopLeft, Vec2::new(12.0, 44.0)),));
    world.insert_resource(Hud { stock, data_error });
}

/// Shows the viewer's resources, population and idle villagers. Does nothing without the HUD.
pub fn show_stock(world: &mut World, stock: Stock, pop: Population, idle: usize) {
    let text = format!(
        "Food {}   Wood {}   Gold {}   Pop {}/{}   Idle villagers {idle}",
        stock.whole(Resource::Food),
        stock.whole(Resource::Wood),
        stock.whole(Resource::Gold),
        pop.used,
        pop.cap
    );
    set(world, |h| h.stock, &text);
}

fn set(world: &mut World, label: impl Fn(&Hud) -> Entity, text: &str) {
    let Some(entity) = world.get_resource::<Hud>().map(|h| label(&h)) else { return };
    if let Some(mut t) = world.query_mut::<&mut Text>().get_mut(entity) {
        if t.content != text {
            t.content = text.to_string();
        }
    }
}

/// Shows `error`, or nothing. Does nothing without the HUD (a headless run).
pub fn show_data_error(world: &mut World, error: Option<&str>) {
    let text = error.map_or_else(String::new, |e| format!("Data file refused, the last good values stay:\n{e}"));
    set(world, |h| h.data_error, &text);
}
