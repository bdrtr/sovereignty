//! HUD v0 (design document, section 10; the layout in `docs/art/ui.md`): the resource strip along
//! the top, the sovereignty bar under it ([`sovereignty_bar`]), the selection panel at the bottom centre, the command grid at the bottom right; the
//! match's end across the middle ([`banner`]), the controls on F1 ([`help`]), surrendering on F10
//! ([`surrender`]), a replay's speed and pause in the command grid's place while one is watched
//! (`replay`), why an order did
//! not happen ([`notice`]), an attack off the screen said under the sovereignty bar and pointed to
//! from the screen's edge (`attack`), a tutorial's tips and its gold arrow (`tutorial`), and what a
//! right click would do, beside the pointer ([`cursor`]).
//! Before a match, the main menu ([`main_menu`]) and the match's settings ([`match_setup`]); at
//! its end, its statistics ([`statistics`]), and a way back to the main menu ([`LeaveAsked`]).
//!
//! This layer sits over `view` and `control`: it reads the simulation and the selection to draw,
//! and its grid buttons do what the grid's keys do ([`crate::control::grid`]), so the two never
//! disagree. Only a windowed game has a HUD (a headless run has nothing to draw it with).
//!
//! Every node is placed in layout pixels each frame, from the room the window leaves ([`room`]),
//! with the wireframe's numbers. A layout pixel is a logical one (a phone's are about 2.75 of its
//! own), made smaller on a screen with less room than [`ROOM`] — but on a touch screen never so
//! small that a 64 px button is under the 48 dp a finger needs ([`TOUCH_LEAST`]). The room is the
//! screen's safe area: every panel is a `SafeAreaRoot`, clear of a phone's camera hole and rounded
//! corners. On a touch screen the command grid folds away while it has nothing in it, and its keys'
//! letters are not shown. The look (design document, section 10; `docs/art/ui.md`): panels of dark wood, lighter
//! at the top, edged in brass with a dark line inside it, a soft shadow under them and a brass
//! fitting on each corner (`assets/ui/frame/`, `tools/ui/frame.py`); what explains something on
//! parchment in ink; icons of `assets/ui/icons/`; Noto Sans to read, Noto Serif for headings
//! (`assets/fonts/`).
//!
//! Layers: the panels and what is on them (0), their fittings (1), and what opens over the HUD — a
//! tooltip, the controls, the match's end (2) — with its fittings (3).

mod attack;
mod banner;
mod command_grid;
mod cursor;
mod describe;
mod haul_line;
mod help;
pub mod main_menu;
pub mod match_setup;
pub mod minimap;
mod sovereignty_bar;
mod surrender;
mod tutorial;
mod notice;
mod placing;
mod quick;
mod replay;
mod selection;
pub mod settings;
mod statistics;
mod stores;
mod strip;
mod techs;

use std::collections::BTreeMap;
use std::path::Path;

use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, Text, TextAnchor};
use gizmo::renderer::sprite::{SpriteFilter, SpriteImageId};
use gizmo::renderer::text::FontId;
use gizmo::ui::{BackgroundColor, BackgroundGradient, BorderColor, BorderRadius, BoxShadow, Display, NodeBundle, Outline, PositionType, Style, UiRect, Val, ZIndex};

/// The least room the HUD is laid out in, layout pixels: on a screen of fewer logical pixels (a
/// phone held sideways has about 870 × 390) the whole interface is drawn smaller until this fits.
const ROOM: Vec2 = Vec2::new(1024.0, 600.0);

// The UI takes linear colours; these are the wireframe's sRGB hex values, converted.
/// Dark wood `#3a2a1c`, the panels' fill (design document, section 10).
const WOOD: Vec4 = Vec4::new(0.0423, 0.0232, 0.0116, 0.94);
/// Brass `#b08d57`, their edge.
const BRASS: Vec4 = Vec4::new(0.43415, 0.2664, 0.0953, 1.0);
/// Parchment `#e8dcc0`, the text.
const PARCHMENT: Vec4 = Vec4::new(0.8070, 0.7157, 0.5271, 1.0);
/// Ink `#2b2118`, a slot's fill, and the text on parchment.
const INK: Vec4 = Vec4::new(0.0242, 0.0152, 0.0091, 1.0);
/// A panel's wood at its top `#4a3524` and its bottom `#2a1d12`: lit from above.
const WOOD_TOP: Vec4 = Vec4::new(0.0685, 0.0356, 0.0185, 0.95);
const WOOD_BOTTOM: Vec4 = Vec4::new(0.0232, 0.0123, 0.0060, 0.95);
/// A button's ink under the pointer.
const HOVER: Vec4 = Vec4::new(0.0742, 0.0467, 0.0242, 1.0);
/// The dark line just inside a panel's brass.
const INLAY: Vec4 = Vec4::new(0.0090, 0.0050, 0.0025, 0.85);
/// Under a panel.
const SHADOW: BoxShadow = BoxShadow { color: Vec4::new(0.0, 0.0, 0.0, 0.5), offset: Vec2::new(0.0, 3.0), blur: 8.0, spread: 0.0 };
/// A fitting's size on screen, and how far it reaches out past its panel's corner, pixels.
const FITTING: f32 = 36.0;
const OVERHANG: f32 = 4.0;
/// The layers (module documentation); what opens over the HUD has its fittings over it again.
const FITTINGS: ZIndex = ZIndex(1);
const OVER: ZIndex = ZIndex(2);
const OVER_FITTINGS: ZIndex = ZIndex(3);

/// The HUD's two faces: Noto Sans for what is read, Noto Serif for headings (design document,
/// section 10). Each falls back to the system's face, then to the engine's built-in one, so the
/// HUD always has letters.
#[derive(Clone, Copy, Debug)]
pub struct Fonts {
    pub body: FontId,
    pub heading: FontId,
}

impl Fonts {
    /// No faces: for a run that draws nothing.
    pub const NONE: Self = Self { body: FontId::UNRESOLVED, heading: FontId::UNRESOLVED };

    /// `assets/fonts/NotoSans-Regular.ttf` and `NotoSerif-Bold.ttf` from `dir`.
    pub fn load(renderer: &mut gizmo::renderer::Renderer, dir: &Path) -> Self {
        let mut fallback = None;
        let mut face = |renderer: &mut gizmo::renderer::Renderer, file: &str| match renderer.load_font_file(dir.join(file)) {
            Ok(id) => id,
            Err(e) => {
                tracing::warn!(font = file, "font not loaded, the system's used: {e:?}");
                *fallback.get_or_insert_with(|| {
                    renderer.load_system_font().unwrap_or_else(|_| {
                        renderer.load_font(gizmo::renderer::text::synthetic::synthetic_face()).expect("the synthetic face always parses")
                    })
                })
            }
        };
        let body = face(renderer, "NotoSans-Regular.ttf");
        let heading = face(renderer, "NotoSerif-Bold.ttf");
        Self { body, heading }
    }
}

/// The icons, loaded by name (a resource).
#[derive(Default)]
pub struct Icons(BTreeMap<String, SpriteImageId>);

/// The icon a name with none of its own falls back to.
const RESEARCH: &str = "research";

impl Icons {
    /// Every `<name>@64.png` in each of `dirs` (on disk or in the mounted pack), by `<name>`. An
    /// icon that does not load is left out and warned about: the HUD draws an empty slot for it.
    pub fn load(renderer: &mut gizmo::renderer::Renderer, dirs: &[&Path]) -> Self {
        let mut icons = BTreeMap::new();
        for dir in dirs {
            let names = gizmo::core::vfs::list(dir);
            if names.is_empty() {
                tracing::warn!(dir = %dir.display(), "no icon directory; the HUD draws none of its icons");
                continue;
            }
            Self::load_from(renderer, dir, &names, &mut icons);
        }
        tracing::info!(icons = icons.len(), "HUD icons loaded");
        Self(icons)
    }

    fn load_from(renderer: &mut gizmo::renderer::Renderer, dir: &Path, names: &[String], icons: &mut BTreeMap<String, SpriteImageId>) {
        for file in names {
            let Some(name) = file.strip_suffix("@64.png") else { continue };
            let path = dir.join(file);
            match renderer.load_sprite_image_file(&path, SpriteFilter::Linear) {
                Ok(id) => {
                    icons.insert(name.to_string(), id);
                }
                Err(e) => tracing::warn!(icon = %path.display(), "icon not loaded: {e:?}"),
            }
        }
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
    stats: statistics::StatsPanel,
    help: help::Help,
    surrender: surrender::Surrender,
    sovereignty: sovereignty_bar::SovereigntyBar,
    notice: notice::NoticeLine,
    cursor: cursor::Cursor,
    stores: stores::StoreCounters,
    line_cost: placing::LineCost,
    confirm: placing::Confirm,
    haul_line: haul_line::HaulLine,
    quick: quick::QuickButtons,
    replay: replay::ReplayPanel,
    attack: attack::AttackWarning,
    tips: tutorial::Tips,
    techs: techs::TechPage,
    data_error: Entity,
}

/// Builds the HUD's nodes, its minimap showing `map`.
pub fn spawn(world: &mut World, fonts: Fonts, map: &crate::sim::map::MapSpec) {
    let strip = strip::Strip::spawn(world, fonts);
    let selection = selection::Panel::spawn(world, fonts);
    let grid = command_grid::Panel::spawn(world, fonts);
    let banner = banner::Banner::spawn(world, fonts);
    let stats = statistics::StatsPanel::spawn(world, fonts);
    let help = help::Help::spawn(world, fonts);
    let surrender = surrender::Surrender::spawn(world, fonts);
    let sovereignty = sovereignty_bar::SovereigntyBar::spawn(world, fonts);
    let notice = notice::NoticeLine::spawn(world, fonts);
    let cursor = cursor::Cursor::spawn(world);
    let data_error = world.spawn_bundle((Text::pinned("", fonts.body, 18.0, TextAnchor::TopLeft, Vec2::new(12.0, 52.0)).with_color(PARCHMENT),));
    let stores = stores::StoreCounters::spawn(fonts);
    let line_cost = placing::LineCost::spawn(world, fonts);
    let confirm = placing::Confirm::spawn(world, fonts);
    let haul_line = haul_line::HaulLine::spawn(world, fonts);
    let quick = quick::QuickButtons::spawn(world, fonts);
    let replay = replay::ReplayPanel::spawn(world, fonts);
    let attack = attack::AttackWarning::spawn(world, fonts);
    let tips = tutorial::Tips::spawn(world, fonts);
    let techs = techs::TechPage::spawn(world, fonts);
    let window = room(world).size;
    minimap::spawn(world, window, map);
    world.insert_resource(Hud { strip, selection, grid, banner, stats, help, surrender, sovereignty, notice, cursor, stores, line_cost, confirm, haul_line, quick, replay, attack, tips, techs, data_error });
    // (over the HUD, so spawned after it; kept from the match settings screen if it was there)
    settings::spawn(world, fonts);
}

/// Brings the HUD up to date with the match and acts on its buttons. Does nothing without a HUD.
pub fn update(world: &mut World) {
    let Some(mut hud) = world.remove_resource::<Hud>() else { return };
    let room = room(world);
    let window = room.size;
    hud.strip.update(world, window);
    hud.sovereignty.update(world, window);
    hud.selection.update(world, window);
    hud.grid.update(world, window);
    match hud.banner.update(world, window, hud.stats.open) {
        Some(banner::Asked::Statistics) => hud.stats.open = true,
        Some(banner::Asked::Leave) => world.insert_resource(LeaveAsked),
        None => {}
    }
    match hud.stats.update(world, window) {
        Some(statistics::Asked::Close) => hud.stats.open = false,
        Some(statistics::Asked::Leave) => world.insert_resource(LeaveAsked),
        None => {}
    }
    hud.notice.update(world, window);
    hud.help.update(world, window);
    hud.surrender.update(world, window);
    hud.cursor.update(world, room);
    hud.stores.update(world, room);
    hud.line_cost.update(world, room);
    hud.confirm.update(world, window);
    hud.haul_line.update(world, window);
    hud.quick.update(world, window);
    hud.replay.update(world, window);
    hud.techs.update(world, window);
    let top = hud.sovereignty.bottom;
    hud.attack.update(world, room, top);
    let beside = (window.x - sovereignty_bar::WIDTH) / 2.0;
    if let Some(tutorial::Asked::Leave) = hud.tips.update(world, room, strip::HEIGHT, beside, top + attack::ROW) {
        world.insert_resource(LeaveAsked);
    }
    world.insert_resource(hud);
    // Any of its buttons pressed: a click.
    if world.query::<&gizmo::ui::Clicked>().iter().any(|c| c.0) {
        crate::sound::cue(world, crate::sound::Cue::Click);
    }
    minimap::update(world);
}

/// What the HUD says of an attack off the screen, while it says it, and its edge arrow while that
/// shows (for `--test`).
pub fn attack_warning(world: &World) -> (Option<String>, Option<Entity>) {
    world.get_resource::<Hud>().map_or((None, None), |hud| (hud.attack.saying(world), hud.attack.arrow(world)))
}

/// Whether the technology page is open (for `--test`).
pub fn techs_open(world: &World) -> bool {
    world.get_resource::<Hud>().is_some_and(|h| h.techs.is_open())
}

/// The player asked to leave the match for the main menu (a resource, until the app does).
pub struct LeaveAsked;

/// Whether the match may be left for the main menu: a replay watched, a tutorial (nothing is at
/// stake), or a match over for the player (they won, lost or surrendered). A match still played is
/// left by surrendering.
pub fn may_leave(world: &World) -> bool {
    world.get_resource::<crate::sim::replay::Watching>().is_some() || crate::tutorial::playing(world) || banner::end_for(world).is_some()
}

/// The tutorial's tip as shown (for `--test`).
pub struct TutorialTip {
    /// The step's words.
    pub words: String,
    /// Its arrow points at something, and at a button of the command grid, ringed.
    pub arrow: bool,
    pub ring: bool,
    /// Its Next button (the main menu's, at the end).
    pub next: Entity,
}

/// The tutorial's tip while it shows (for `--test`).
pub fn tutorial_tip(world: &World) -> Option<TutorialTip> {
    let hud = world.get_resource::<Hud>()?;
    hud.tips.showing(world).map(|(words, arrow, ring)| TutorialTip { words, arrow, ring, next: hud.tips.next() })
}

/// The match's end's Statistics and Main menu buttons, and the statistics as shown, a line a row
/// (for `--test`).
pub fn match_end(world: &World) -> Option<((Entity, Entity), Vec<String>)> {
    let hud = world.get_resource::<Hud>()?;
    Some((hud.banner.buttons(), hud.stats.shown(world)))
}

/// Says, under the match's end, where its replay was kept (or that it could not be).
pub fn show_replay_kept(world: &mut World, text: &str) {
    if let Some(mut hud) = world.remove_resource::<Hud>() {
        hud.banner.kept = text.to_string();
        world.insert_resource(hud);
    }
}

/// Shows why a changed data file was refused, or nothing.
pub fn show_data_error(world: &mut World, error: Option<&str>) {
    let Some(entity) = world.get_resource::<Hud>().map(|h| h.data_error) else { return };
    let text = error.map_or_else(String::new, |e| crate::lang::text_with(world, "data.refused", &[("why", e)]));
    set_text(world, entity, &text);
}

/// On a touch screen the interface is not made smaller than this: a 64 px button is then 48 dp, the
/// design document's smallest touch target (section 10).
const TOUCH_LEAST: f32 = 0.75;

/// Where the HUD is laid out: the screen's safe area in layout pixels, and how many window pixels
/// one is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// The safe area's size, layout pixels: what the HUD's panels are placed in.
    pub size: Vec2,
    /// Its top-left corner in the window, layout pixels.
    pub origin: Vec2,
    /// Window pixels per layout pixel.
    pub px: f32,
}

impl Room {
    /// A point in window pixels (the pointer, a unit on screen) where a panel goes, in layout
    /// pixels from the safe area's corner.
    pub fn from_window(self, p: Vec2) -> Vec2 {
        p / self.px - self.origin
    }
}

/// Scales the interface to the screen — a layout pixel is a logical one, made smaller where the
/// safe area has less room than [`ROOM`], but on a touch screen not below [`TOUCH_LEAST`] — and
/// returns the room it leaves the HUD. Sets the engine's `UiScale`, so every node and every label
/// on one is drawn at that scale.
pub fn room(world: &mut World) -> Room {
    let window = world.get_resource::<WindowInfo>().map_or(Vec2::new(1280.0, 720.0), |w| Vec2::new(w.width, w.height));
    let density = world.get_resource::<gizmo::core::window::DisplayScale>().map_or(1.0, |d| d.get());
    let safe = world.get_resource::<gizmo::core::window::SafeArea>().map(|a| *a).unwrap_or_default();
    let (scale, room) = fit(window, density, &safe, touch_first(world));
    if world.get_resource::<gizmo::ui::UiScale>().as_deref() != Some(&scale) {
        tracing::info!(factor = scale.factor(), width = room.size.x, height = room.size.y, "interface scaled to the screen");
        world.insert_resource(scale);
    }
    room
}

/// The interface's scale and the HUD's room on a `window` (frame pixels) of `density` frame pixels
/// per logical one, `safe` of it covered, on a touch screen or not.
fn fit(window: Vec2, density: f32, safe: &gizmo::core::window::SafeArea, touch: bool) -> (gizmo::ui::UiScale, Room) {
    let (near, far) = (Vec2::new(safe.left, safe.top).max(Vec2::ZERO), Vec2::new(safe.right, safe.bottom).max(Vec2::ZERO));
    let uncovered = (window - near - far).max(Vec2::ONE);
    let logical = uncovered / density;
    let least = (logical.x / ROOM.x).min(logical.y / ROOM.y).min(1.0);
    let scale = gizmo::ui::UiScale::fixed(if touch { least.max(TOUCH_LEAST) } else { least });
    let px = scale.on_display(density);
    (scale, Room { size: uncovered / px, origin: near / px, px })
}

/// The screen is first of all a touch screen, whatever was used last (a resource): a phone's or a
/// tablet's. The game puts it in on Android ([`crate::app::build_scene`]) and in a browser whose
/// primary pointer is coarse ([`crate::app::Host`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct TouchScreen;

/// Whether the screen is first of all a touch screen: a phone's ([`TouchScreen`]), or a finger
/// used last. What the HUD lays out for fingers on: its buttons' size, no shortcut letters, the
/// empty grid folded, the confirm buttons of a placement — from the first frame on a phone, not
/// from its first touch of the map.
fn touch_first(world: &World) -> bool {
    world.get_resource::<TouchScreen>().is_some() || touching(world)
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
    world.add_component(e, gizmo::ui::SafeAreaRoot);
    e
}

/// A panel: dark wood lighter at the top, `edge` pixels of brass round it with a dark line inside
/// that, slightly rounded, a shadow under it.
fn panel(world: &mut World, edge: f32) -> Entity {
    let e = node(world, WOOD, edge);
    world.add_component(e, BackgroundGradient::vertical(WOOD_TOP, WOOD_BOTTOM));
    world.add_component(e, BorderRadius::all(3.0));
    world.add_component(e, SHADOW);
    if edge > 0.0 {
        world.add_component(e, Outline { color: INLAY, width: 1.0, offset: -edge - 1.0 });
    }
    e
}

/// A box of parchment edged in brass, for what explains something; its text is ink
/// ([`ink_label`]).
fn parchment(world: &mut World) -> Entity {
    let e = node(world, PARCHMENT_FILL, 1.5);
    world.add_component(e, BackgroundGradient::vertical(PARCHMENT_FILL, PARCHMENT_SHADE));
    world.add_component(e, BorderRadius::all(2.0));
    world.add_component(e, SHADOW);
    e
}

/// Parchment `#e8dcc0` a little lighter at the top, `#d6c6a0` at the bottom.
const PARCHMENT_FILL: Vec4 = Vec4::new(0.8070, 0.7157, 0.5271, 0.97);
const PARCHMENT_SHADE: Vec4 = Vec4::new(0.6724, 0.5647, 0.3515, 0.97);

/// A text node in ink, for parchment.
fn ink_label(world: &mut World, font: FontId, size: f32, anchor: TextAnchor) -> Entity {
    let e = label(world, font, size, anchor);
    if let Some(mut t) = world.query_mut::<&mut Text>().get_mut(e) {
        t.color = INK;
    }
    e
}

/// A small dark badge with a number or a key on it, to sit on an icon's corner: over the icon (on
/// the fittings' layer), so its letters read on any picture.
fn badge(world: &mut World, font: FontId, size: f32) -> Entity {
    let e = label(world, font, size, TextAnchor::Center);
    set_fill(world, e, BADGE);
    world.add_component(e, BorderRadius::all(3.0));
    world.add_component(e, FITTINGS);
    e
}

/// A badge's fill.
const BADGE: Vec4 = Vec4::new(0.0150, 0.0090, 0.0050, 0.85);

/// Places badge `e`, showing `text`, in the bottom-right corner of the box at `at`, `size` across.
fn place_badge(world: &mut World, e: Entity, at: Vec2, size: Vec2, text: &str, shown: bool) {
    let across = Vec2::new(8.0 + 8.0 * text.chars().count() as f32, 17.0);
    place(world, e, at + size - across - Vec2::splat(3.0), across, shown && !text.is_empty());
    set_text(world, e, text);
}

/// Puts each of `nodes` on `layer` (module documentation).
fn raise(world: &mut World, nodes: &[Entity], layer: ZIndex) {
    for &e in nodes {
        world.add_component(e, layer);
    }
}

/// The four brass fittings on a panel's corners, over it.
struct Fittings([Entity; 4]);

impl Fittings {
    /// For a panel of the HUD; `over`, for one that opens over it (module documentation).
    fn spawn(world: &mut World, over: bool) -> Self {
        Self(std::array::from_fn(|i| {
            let e = node(world, Vec4::ZERO, 0.0);
            set_icon(world, e, Some(CORNER));
            if let Some(mut s) = world.query_mut::<&mut Sprite>().get_mut(e) {
                // The drawing is the top-left corner's: mirrored for the others.
                s.flip_x = i % 2 == 1;
                s.flip_y = i >= 2;
            }
            world.add_component(e, if over { OVER_FITTINGS } else { FITTINGS });
            e
        }))
    }

    /// On the corners of the box at `at`, `size` across; smaller on a box too low or too narrow
    /// for two of them to keep apart.
    fn place(&self, world: &mut World, at: Vec2, size: Vec2, shown: bool) {
        let fitting = FITTING.min((size.min_element() + 2.0 * OVERHANG) / 2.0);
        let far = at + size - Vec2::splat(fitting - OVERHANG);
        let near = at - Vec2::splat(OVERHANG);
        let corners = [near, Vec2::new(far.x, near.y), Vec2::new(near.x, far.y), far];
        for (&e, corner) in self.0.iter().zip(corners) {
            place(world, e, corner, Vec2::splat(fitting), shown);
        }
    }
}

/// The fitting's drawing, `assets/ui/frame/corner@64.png`, among the icons.
const CORNER: &str = "corner";

/// A button with a label on it, brass-edged ink: `(button, label)`.
type Button = (Entity, Entity);

fn button(world: &mut World, font: FontId, size: f32) -> Button {
    (bare_button(world), label(world, font, size, TextAnchor::Center))
}

/// A button with nothing on it, brass-edged ink: for an icon.
fn bare_button(world: &mut World) -> Entity {
    let b = world.spawn_bundle(gizmo::ui::ButtonBundle {
        style: Style { position_type: PositionType::Absolute, border: UiRect::all(Val::Px(1.5)), ..Default::default() },
        background_color: BackgroundColor(INK),
        ..Default::default()
    });
    world.add_component(b, BorderColor(BRASS));
    world.add_component(b, BorderRadius::all(3.0));
    world.add_component(b, gizmo::ui::SafeAreaRoot);
    b
}

/// Whether the player is on the touch screen: the last pointer was a finger. Nothing hovers
/// under a finger, so what the HUD shows under the pointer it shows only while pressed there.
fn touching(world: &World) -> bool {
    world.get_resource::<gizmo::rts::RtsTouch>().is_some_and(|t| t.active())
}

/// Whether the pointer is over button `e` — on a touch screen, pressing it ([`touch_first`]: where
/// a finger lifted, the pointer stays).
fn pointed_at(world: &World, e: Entity) -> bool {
    let wanted = if touch_first(world) { [gizmo::ui::Interaction::Pressed; 2] } else { [gizmo::ui::Interaction::Hovered, gizmo::ui::Interaction::Pressed] };
    world.query::<&gizmo::ui::Interaction>().get(e).is_some_and(|i| wanted.contains(i))
}

/// Whether button `e` was clicked (or tapped) this frame.
fn clicked(world: &World, e: Entity) -> bool {
    world.query::<&gizmo::ui::Clicked>().get(e).is_some_and(|c| c.0)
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

/// The light behind an icon on a button, added to its fill at the centre and fading out to its
/// corners: the painted icons' dark outlines are lost on bare ink at a phone's size
/// (`docs/art/icons.md`, "On a phone"). The empty slots stay unlit.
const BACKLIGHT: Vec4 = Vec4::new(0.114, 0.065, 0.025, 0.0);

/// Fills button `e` with `fill`, lit behind its icon ([`BACKLIGHT`]) when it shows one.
fn set_button_fill(world: &mut World, e: Entity, fill: Vec4, icon: bool) {
    let want = icon.then(|| BackgroundGradient::radial(Vec2::splat(0.5), fill + BACKLIGHT, fill));
    if world.query::<&BackgroundGradient>().get(e).copied() != want {
        world.remove_component::<BackgroundGradient>(e);
        if let Some(lit) = want {
            world.add_component(e, lit);
        }
    }
    set_fill(world, e, fill);
}

fn set_fill(world: &mut World, e: Entity, fill: Vec4) {
    if let Some(mut b) = world.query_mut::<&mut BackgroundColor>().get_mut(e) {
        if b.0 != fill {
            b.0 = fill;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gizmo::core::window::SafeArea;

    #[test]
    fn the_room_is_the_safe_area_and_a_finger_keeps_its_buttons_large_enough() {
        // A desktop window with room to spare: a layout pixel is a frame pixel, all of it the HUD's.
        let (scale, room) = fit(Vec2::new(1920.0, 1080.0), 1.0, &SafeArea::default(), false);
        assert_eq!((scale.factor(), room), (1.0, Room { size: Vec2::new(1920.0, 1080.0), origin: Vec2::ZERO, px: 1.0 }));

        // A phone held sideways, its camera hole covering 80 frame pixels at the left.
        let phone = Vec2::new(1428.0, 642.0);
        let hole = SafeArea { left: 80.0, ..Default::default() };
        let (mouse, _) = fit(phone, 1.636, &hole, false);
        let (finger, room) = fit(phone, 1.636, &hole, true);
        assert!(mouse.factor() < TOUCH_LEAST, "the room alone would make it smaller: {}", mouse.factor());
        assert_eq!(finger.factor(), TOUCH_LEAST, "a 64 px button stays 48 dp");
        assert!((room.px - TOUCH_LEAST * 1.636).abs() < 1e-4);
        assert!((room.origin.x * room.px - 80.0).abs() < 1e-3 && room.origin.y == 0.0, "clear of the hole: {:?}", room.origin);
        assert!(((room.origin.x + room.size.x) * room.px - phone.x).abs() < 1e-3, "to the window's right edge");
        // A pointer at the hole's edge is at the room's left.
        assert!(room.from_window(Vec2::new(80.0, 0.0)).length() < 1e-3);
    }

    /// A phone's HUD is laid out for fingers from its first frame, not from its first touch of the
    /// map: before a finger had touched the ground the quick buttons were the mouse's 54 px — 40 dp
    /// at the touch screen's least scale — and the empty grid stood unfolded.
    #[test]
    fn a_touch_screen_is_laid_out_for_fingers_before_its_first_touch() {
        let window = Vec2::new(1164.0, 524.0);
        let mut world = World::new();
        let (mouse_row, mouse_top) = (quick::row(&world), command_grid::top(&world, window));
        world.insert_resource(TouchScreen);
        assert!(quick::row(&world) > mouse_row, "finger-sized quick buttons");
        assert!(command_grid::top(&world, window) > mouse_top, "the empty grid folded away");
    }
}
