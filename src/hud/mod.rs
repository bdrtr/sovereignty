//! HUD v0 (design document, section 10; the layout in `docs/art/ui.md`): the resource strip along
//! the top, the sovereignty bar under it ([`sovereignty_bar`]), the selection panel at the bottom centre, the command grid at the bottom right; the
//! match's end across the middle ([`banner`]), the controls on F1 ([`help`]), surrendering on F10
//! ([`surrender`]), why an order did
//! not happen ([`notice`]), and what a right click would do, beside the pointer ([`cursor`]).
//! Before a match, the nations are chosen ([`nation_choice`]).
//!
//! This layer sits over `view` and `control`: it reads the simulation and the selection to draw,
//! and its grid buttons do what the grid's keys do ([`crate::control::grid`]), so the two never
//! disagree. Only a windowed game has a HUD (a headless run has nothing to draw it with).
//!
//! Every node is placed in window pixels each frame, from the window's size, with the wireframe's
//! numbers: panels of dark wood edged in brass, icons of `assets/ui/icons/`.

mod banner;
mod command_grid;
mod cursor;
mod describe;
mod help;
pub mod minimap;
mod sovereignty_bar;
mod surrender;
pub mod nation_choice;
mod notice;
mod placing;
mod selection;
mod stores;
mod strip;

use std::collections::BTreeMap;
use std::path::Path;

use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, Text, TextAnchor};
use gizmo::renderer::sprite::{SpriteFilter, SpriteImageId};
use gizmo::renderer::text::FontId;
use gizmo::ui::{BackgroundColor, BorderColor, Display, NodeBundle, PositionType, Style, UiRect, Val};

// The UI takes linear colours; these are the wireframe's sRGB hex values, converted.
/// Dark wood `#3a2a1c`, the panels' fill (design document, section 10).
const WOOD: Vec4 = Vec4::new(0.0423, 0.0232, 0.0116, 0.94);
/// Brass `#b08d57`, their edge.
const BRASS: Vec4 = Vec4::new(0.43415, 0.2664, 0.0953, 1.0);
/// Parchment `#e8dcc0`, the text.
const PARCHMENT: Vec4 = Vec4::new(0.8070, 0.7157, 0.5271, 1.0);
/// Ink `#2b2118`, a slot's fill.
const INK: Vec4 = Vec4::new(0.0242, 0.0152, 0.0091, 1.0);

/// The icons, loaded by name (a resource).
#[derive(Default)]
pub struct Icons(BTreeMap<String, SpriteImageId>);

/// The icon a name with none of its own falls back to.
const RESEARCH: &str = "research";

impl Icons {
    /// Every `<name>@64.png` in `dir`, by `<name>`. An icon that does not load is left out and
    /// warned about: the HUD draws an empty slot for it.
    pub fn load(renderer: &mut gizmo::renderer::Renderer, dir: &Path) -> Self {
        let mut icons = BTreeMap::new();
        let Ok(entries) = std::fs::read_dir(dir) else {
            tracing::warn!(dir = %dir.display(), "no icon directory; the HUD draws no icons");
            return Self(icons);
        };
        for path in entries.flatten().map(|e| e.path()) {
            let Some(name) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix("@64.png")) else { continue };
            match renderer.load_sprite_image_file(&path, SpriteFilter::Linear) {
                Ok(id) => {
                    icons.insert(name.to_string(), id);
                }
                Err(e) => tracing::warn!(icon = %path.display(), "icon not loaded: {e:?}"),
            }
        }
        tracing::info!(icons = icons.len(), "HUD icons loaded");
        Self(icons)
    }

    /// The icon `name`; for a technology, an age or an upgrade without one of its own (named by
    /// its id), the research icon.
    fn get(&self, name: &str) -> Option<SpriteImageId> {
        self.0.get(name).or_else(|| self.0.get(RESEARCH)).copied()
    }
}

/// The HUD's nodes (a resource; only a windowed game has one).
pub struct Hud {
    strip: strip::Strip,
    selection: selection::Panel,
    grid: command_grid::Panel,
    banner: banner::Banner,
    help: help::Help,
    surrender: surrender::Surrender,
    sovereignty: sovereignty_bar::SovereigntyBar,
    notice: notice::NoticeLine,
    cursor: cursor::Cursor,
    stores: stores::StoreCounters,
    line_cost: placing::LineCost,
    data_error: Entity,
}

/// Builds the HUD's nodes.
pub fn spawn(world: &mut World, font: FontId) {
    let strip = strip::Strip::spawn(world, font);
    let selection = selection::Panel::spawn(world, font);
    let grid = command_grid::Panel::spawn(world, font);
    let banner = banner::Banner::spawn(world, font);
    let help = help::Help::spawn(world, font);
    let surrender = surrender::Surrender::spawn(world, font);
    let sovereignty = sovereignty_bar::SovereigntyBar::spawn(world, font);
    let notice = notice::NoticeLine::spawn(world, font);
    let cursor = cursor::Cursor::spawn(world);
    let data_error = world.spawn_bundle((Text::pinned("", font, 18.0, TextAnchor::TopLeft, Vec2::new(12.0, 52.0)).with_color(PARCHMENT),));
    let stores = stores::StoreCounters::spawn(font);
    let line_cost = placing::LineCost::spawn(world, font);
    let window = world.get_resource::<WindowInfo>().map_or(Vec2::new(1280.0, 720.0), |w| Vec2::new(w.width, w.height));
    minimap::spawn(world, window);
    world.insert_resource(Hud { strip, selection, grid, banner, help, surrender, sovereignty, notice, cursor, stores, line_cost, data_error });
}

/// Brings the HUD up to date with the match and acts on its buttons. Does nothing without a HUD.
pub fn update(world: &mut World) {
    let Some(mut hud) = world.remove_resource::<Hud>() else { return };
    let window = world.get_resource::<WindowInfo>().map_or(Vec2::new(1280.0, 720.0), |w| Vec2::new(w.width, w.height));
    hud.strip.update(world, window);
    hud.sovereignty.update(world, window);
    hud.selection.update(world, window);
    hud.grid.update(world, window);
    hud.banner.update(world, window);
    hud.notice.update(world, window);
    hud.help.update(world, window);
    hud.surrender.update(world, window);
    hud.cursor.update(world);
    hud.stores.update(world, window);
    hud.line_cost.update(world);
    world.insert_resource(hud);
    minimap::update(world);
}

/// Shows why a changed data file was refused, or nothing.
pub fn show_data_error(world: &mut World, error: Option<&str>) {
    let Some(entity) = world.get_resource::<Hud>().map(|h| h.data_error) else { return };
    let text = error.map_or_else(String::new, |e| format!("Data file refused, the last good values stay:\n{e}"));
    set_text(world, entity, &text);
}

// --- building blocks ------------------------------------------------------------------------------

/// A node placed in window pixels, `fill` behind it, an optional brass `edge` width around it.
fn node(world: &mut World, fill: Vec4, edge: f32) -> Entity {
    let e = world.spawn_bundle(NodeBundle {
        style: Style { position_type: PositionType::Absolute, border: UiRect::all(Val::Px(edge)), ..Default::default() },
        background_color: BackgroundColor(fill),
        ..Default::default()
    });
    if edge > 0.0 {
        world.add_component(e, BorderColor(BRASS));
    }
    e
}

/// A text node: `size` pixel letters, anchored as `anchor` in its box.
fn label(world: &mut World, font: FontId, size: f32, anchor: TextAnchor) -> Entity {
    let e = node(world, Vec4::ZERO, 0.0);
    world.add_component(e, Text::screen("", font, size, Vec2::ZERO).with_anchor(anchor).with_color(PARCHMENT));
    e
}

/// Places `e` at `at` (window pixels, top-left), `size` across, shown or not.
fn place(world: &mut World, e: Entity, at: Vec2, size: Vec2, shown: bool) {
    if let Some(mut s) = world.query_mut::<&mut Style>().get_mut(e) {
        let inset = UiRect::new(Val::Px(at.x), Val::Auto, Val::Px(at.y), Val::Auto);
        let display = if shown { Display::Flex } else { Display::None };
        if s.inset != inset || s.width != Val::Px(size.x) || s.height != Val::Px(size.y) || s.display != display {
            s.inset = inset;
            s.width = Val::Px(size.x);
            s.height = Val::Px(size.y);
            s.display = display;
        }
    }
}

fn set_text(world: &mut World, e: Entity, text: &str) {
    if let Some(mut t) = world.query_mut::<&mut Text>().get_mut(e) {
        if t.content != text {
            t.content = text.to_string();
        }
    }
}

/// Shows the icon `name` on node `e`, or none.
fn set_icon(world: &mut World, e: Entity, name: Option<&str>) {
    let image = name.and_then(|n| world.get_resource::<Icons>().and_then(|i| i.get(n)));
    let current = world.query::<&Sprite>().get(e).map(|s| s.image);
    match (image, current) {
        (Some(image), Some(now)) if image == now => {}
        (Some(image), _) => {
            world.remove_component::<Sprite>(e);
            world.add_component(e, Sprite::screen(image, Vec2::splat(64.0), Vec2::ZERO));
        }
        (None, Some(_)) => world.remove_component::<Sprite>(e),
        (None, None) => {}
    }
}

fn set_fill(world: &mut World, e: Entity, fill: Vec4) {
    if let Some(mut b) = world.query_mut::<&mut BackgroundColor>().get_mut(e) {
        if b.0 != fill {
            b.0 = fill;
        }
    }
}
