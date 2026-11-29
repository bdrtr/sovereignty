//! Text over the game: the viewer's stock line, what the selected building is training, and why a
//! changed data file was refused. (The real HUD — resource strip, selection panel, command grid —
//! is phase 1's weeks 5–6.)

use gizmo::prelude::*;
use gizmo::renderer::components::{Text, TextAnchor};
use gizmo::renderer::text::FontId;

use gizmo::rts::Selection;

use super::{SimView, Viewer};
use crate::data::{GameData, Resource};
use crate::sim::{Population, ProductionQueue, SimBuilding, Stock};

/// The labels over the game (a resource; only a windowed game has one).
#[derive(Clone, Copy, Debug)]
pub struct Hud {
    stock: Entity,
    selection: Entity,
    data_error: Entity,
}

/// Puts the HUD's labels in the top-left corner: the viewer's stock line, under it the selected
/// building's queue, and under that the data error, if any.
pub fn spawn(world: &mut World, font: FontId) {
    let stock = world.spawn_bundle((Text::pinned("", font, 20.0, TextAnchor::TopLeft, Vec2::new(12.0, 12.0)),));
    let selection = world.spawn_bundle((Text::pinned("", font, 18.0, TextAnchor::TopLeft, Vec2::new(12.0, 40.0)),));
    let data_error = world.spawn_bundle((Text::pinned("", font, 18.0, TextAnchor::TopLeft, Vec2::new(12.0, 68.0)),));
    world.insert_resource(Hud { stock, selection, data_error });
}

/// Shows what the viewer's selected building is doing, if one that trains is selected.
pub fn show_selection(world: &mut World) {
    let line = selection_line(world);
    set(world, |h| h.selection, line.as_deref().unwrap_or(""));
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

/// A line about the viewer's first selected building that trains: its queue, the first item's
/// progress, whether it waits for room under the population cap, and repeat mode. With it, the keys.
fn selection_line(world: &World) -> Option<String> {
    let player = world.get_resource::<Viewer>()?.player;
    let data = world.get_resource::<GameData>()?;
    let views = world.query::<&SimView>();
    let sims = world.query::<(&SimBuilding, &ProductionQueue)>();
    let (b, q) = world
        .get_resource::<Selection>()?
        .entities()
        .iter()
        .filter_map(|&e| views.get(e))
        .find_map(|v| sims.get(v.sim).filter(|(b, _)| b.owner == player))?;
    let name = |id: &str| data.unit(id).map_or(id.to_string(), |u| u.name.clone());
    let building = data.buildings.get(&b.kind).map_or(b.kind.clone(), |d| d.name.clone());
    let doing = match q.items.front() {
        Some(first) => {
            let total = crate::sim::production::train_steps(&data, first).unwrap_or(1);
            let state = if q.housed { "needs a house".to_string() } else { format!("{:.0}%", q.fraction(total) * 100.0) };
            let more = if q.items.len() > 1 { format!(" (+{})", q.items.len() - 1) } else { String::new() };
            format!("{} {state}{more}", name(first))
        }
        None => "idle".to_string(),
    };
    let repeat = if q.repeat { "   repeat on" } else { "" };
    Some(format!("{building}: {doing}{repeat}   [Q train, Shift+Q ×5, R repeat, right click rally]"))
}
