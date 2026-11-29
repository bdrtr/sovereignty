//! Text over the game: for now, why a changed data file was refused.

use gizmo::prelude::*;
use gizmo::renderer::components::{Text, TextAnchor};
use gizmo::renderer::text::FontId;

/// The label that shows a refused data file (a resource; only a windowed game has one).
#[derive(Clone, Copy, Debug)]
pub struct DataErrorLabel(Entity);

/// Puts the label in the top-left corner, empty.
pub fn spawn_data_error_label(world: &mut World, font: FontId) {
    let label = world.spawn_bundle((Text::pinned("", font, 18.0, TextAnchor::TopLeft, Vec2::new(12.0, 12.0)),));
    world.insert_resource(DataErrorLabel(label));
}

/// Shows `error`, or nothing. Does nothing without the label (a headless run).
pub fn show_data_error(world: &mut World, error: Option<&str>) {
    let Some(DataErrorLabel(label)) = world.get_resource::<DataErrorLabel>().map(|l| *l) else { return };
    let text = error.map_or_else(String::new, |e| format!("Data file refused, the last good values stay:\n{e}"));
    if let Some(mut t) = world.query_mut::<&mut Text>().get_mut(label) {
        if t.content != text {
            t.content = text;
        }
    }
}
