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
//! letters are not shown. The look (`docs/art/ui.md`, "The glass look"; the owner's wish of
//! 2026-12-09 over the design document's wood and brass): panels of frosted glass — the scene
//! behind them blurred, a dark tint lighter at the top, a faint white hairline round them, rounded,
//! a soft shadow under them; what explains something on thicker glass; light text, a gold accent
//! for what is chosen or under way; icons of `assets/ui/icons/`; Noto Sans to read, in bold for
//! headings (`assets/fonts/`).
//!
//! Layers: what floats over the world where a thing stands — a store's counter, as the engine's
//! health bars — under the panels (-1), the panels and what is on them (0), what marks a picture on
//! them — a badge (1) — and what opens over the HUD — a tooltip, the controls, the match's end (2) —
//! with its marks (3).

mod artwork;
mod attack;
mod banner;
mod command_grid;
mod cursor;
mod describe;
mod haul_line;
mod help;
pub mod main_menu;
pub mod map_preview;
pub mod match_setup;
pub mod minimap;
mod notice;
mod pause;
mod placing;
mod quick;
mod replay;
mod selection;
pub mod settings;
mod sovereignty_bar;
mod statistics;
mod stores;
mod strip;
mod surrender;
mod techs;
mod tutorial;

use std::collections::BTreeMap;
use std::path::Path;

pub use artwork::Artworks;

use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, Text, TextAnchor};
use gizmo::renderer::sprite::{SpriteFilter, SpriteImageId};
use gizmo::renderer::text::FontId;
use gizmo::ui::{
    BackdropBlur, BackgroundColor, BackgroundGradient, BorderColor, BorderRadius, BoxShadow,
    Display, NodeBundle, PositionType, Style, UiRect, Val, ZIndex,
};

/// The least room the HUD is laid out in, layout pixels: on a screen of fewer logical pixels (a
/// phone held sideways has about 870 × 390) the whole interface is drawn smaller until this fits.
const ROOM: Vec2 = Vec2::new(1024.0, 600.0);

// The UI takes linear colours; these are sRGB hex values, converted.
/// A panel's glass, `#283040` at its top to `#141922` at its bottom: lit from above, the blurred
/// scene ([`BLUR`]) showing through.
const GLASS_TOP: Vec4 = Vec4::new(0.0212, 0.0296, 0.0513, 0.62);
const GLASS_BOTTOM: Vec4 = Vec4::new(0.0070, 0.0097, 0.0160, 0.74);
/// Thicker glass, `#1f2632` to `#11151c`, for what opens over the HUD and what explains something:
/// the HUD under it would read through the usual.
const THICK_TOP: Vec4 = Vec4::new(0.0137, 0.0194, 0.0319, 0.90);
const THICK_BOTTOM: Vec4 = Vec4::new(0.0056, 0.0075, 0.0116, 0.95);
/// How far the scene behind a panel is blurred, pixels (a Gaussian's deviation).
const BLUR: f32 = 14.0;
/// The faint white hairline round a panel and a button.
const EDGE: Vec4 = Vec4::new(1.0, 1.0, 1.0, 0.14);
/// The text, `#eef1f5`.
const TEXT: Vec4 = Vec4::new(0.8550, 0.8796, 0.9131, 1.0);
/// The accent, gold `#e2b85c`: what is chosen, lit or under way.
const ACCENT: Vec4 = Vec4::new(0.7605, 0.4793, 0.1070, 1.0);
/// A button's fill `#2a3242`; under the pointer `#3b4659`; pressed, or a setting that is on,
/// `#6b5426`, the accent darkened.
const BUTTON_FILL: Vec4 = Vec4::new(0.0232, 0.0319, 0.0545, 0.80);
const HOVER: Vec4 = Vec4::new(0.0437, 0.0612, 0.0999, 0.90);
const PRESSED: Vec4 = Vec4::new(0.1470, 0.0887, 0.0194, 0.92);
/// A recess in the glass: a bar's track, a portrait's box.
const WELL: Vec4 = Vec4::new(0.0, 0.0, 0.0, 0.30);
/// Under a panel.
const SHADOW: BoxShadow = BoxShadow {
    color: Vec4::new(0.0, 0.0, 0.0, 0.35),
    offset: Vec2::new(0.0, 6.0),
    blur: 24.0,
    spread: 0.0,
};
/// A panel's corners, and a button's, pixels.
const RADIUS: f32 = 10.0;
const BUTTON_RADIUS: f32 = 6.0;
/// The layers (module documentation); what opens over the HUD has its marks over it again.
const OVER_WORLD: ZIndex = ZIndex(-1);
const MARKS: ZIndex = ZIndex(1);
const OVER: ZIndex = ZIndex(2);
const OVER_MARKS: ZIndex = ZIndex(3);

/// The HUD's two faces: Noto Sans for what is read, and in bold for headings. Each falls back to the system's face, then to the engine's built-in one, so the
/// HUD always has letters.
#[derive(Clone, Copy, Debug)]
pub struct Fonts {
    pub body: FontId,
    pub heading: FontId,
}

impl Fonts {
    /// No faces: for a run that draws nothing.
    pub const NONE: Self = Self {
        body: FontId::UNRESOLVED,
        heading: FontId::UNRESOLVED,
    };

    /// `assets/fonts/NotoSans-Regular.ttf` and `NotoSans-Bold.ttf` from `dir`.
    pub fn load(renderer: &mut gizmo::renderer::Renderer, dir: &Path) -> Self {
        let mut fallback = None;
        let mut face = |renderer: &mut gizmo::renderer::Renderer, file: &str| match renderer
            .load_font_file(dir.join(file))
        {
            Ok(id) => id,
            Err(e) => {
                tracing::warn!(font = file, "font not loaded, the system's used: {e:?}");
                *fallback.get_or_insert_with(|| {
                    renderer.load_system_font().unwrap_or_else(|_| {
                        renderer
                            .load_font(gizmo::renderer::text::synthetic::synthetic_face())
                            .expect("the synthetic face always parses")
                    })
                })
            }
        };
        let body = face(renderer, "NotoSans-Regular.ttf");
        let heading = face(renderer, "NotoSans-Bold.ttf");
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

    fn load_from(
        renderer: &mut gizmo::renderer::Renderer,
        dir: &Path,
        names: &[String],
        icons: &mut BTreeMap<String, SpriteImageId>,
    ) {
        for file in names {
            let Some(name) = file.strip_suffix("@64.png") else {
                continue;
            };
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
    pause: pause::Pause,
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
    let data_error = world.spawn_bundle((Text::pinned(
        "",
        fonts.body,
        18.0,
        TextAnchor::TopLeft,
        Vec2::new(12.0, 52.0),
    )
    .with_color(TEXT),));
    let stores = stores::StoreCounters::spawn(fonts);
    let line_cost = placing::LineCost::spawn(world, fonts);
    let confirm = placing::Confirm::spawn(world, fonts);
    let haul_line = haul_line::HaulLine::spawn(world, fonts);
    let quick = quick::QuickButtons::spawn(world, fonts);
    let replay = replay::ReplayPanel::spawn(world, fonts);
    let attack = attack::AttackWarning::spawn(world, fonts);
    let tips = tutorial::Tips::spawn(world, fonts);
    let techs = techs::TechPage::spawn(world, fonts);
    let pause = pause::Pause::spawn(world, fonts);
    let window = room(world).size;
    minimap::spawn(world, window, map);
    world.insert_resource(Hud {
        strip,
        selection,
        grid,
        banner,
        stats,
        help,
        surrender,
        sovereignty,
        notice,
        cursor,
        stores,
        line_cost,
        confirm,
        haul_line,
        quick,
        replay,
        attack,
        tips,
        techs,
        pause,
        data_error,
    });
    // (over the HUD, so spawned after it; kept from the match settings screen if it was there)
    settings::spawn(world, fonts);
}

/// Brings the HUD up to date with the match and acts on its buttons. Does nothing without a HUD.
pub fn update(world: &mut World) {
    let Some(mut hud) = world.remove_resource::<Hud>() else {
        return;
    };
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
    let under = hud.pause.update(world, window, top + attack::ROW);
    let beside = (window.x - sovereignty_bar::WIDTH) / 2.0;
    if let Some(tutorial::Asked::Leave) = hud.tips.update(world, room, strip::HEIGHT, beside, under)
    {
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
    world.get_resource::<Hud>().map_or((None, None), |hud| {
        (hud.attack.saying(world), hud.attack.arrow(world))
    })
}

/// The button that pauses the match and goes on with it (for `--test`).
pub fn pause_button(world: &World) -> Option<Entity> {
    world.get_resource::<Hud>().map(|h| h.pause.button())
}

/// Whether the technology page is open (for `--test`).
pub fn techs_open(world: &World) -> bool {
    world
        .get_resource::<Hud>()
        .is_some_and(|h| h.techs.is_open())
}

/// The player asked to leave the match for the main menu (a resource, until the app does).
pub struct LeaveAsked;

/// Whether the match may be left for the main menu: a replay watched, a tutorial (nothing is at
/// stake), or a match over for the player (they won, lost or surrendered). A match still played is
/// left by surrendering.
pub fn may_leave(world: &World) -> bool {
    world
        .get_resource::<crate::sim::replay::Watching>()
        .is_some()
        || crate::tutorial::playing(world)
        || banner::end_for(world).is_some()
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
    hud.tips
        .showing(world)
        .map(|(words, arrow, ring)| TutorialTip {
            words,
            arrow,
            ring,
            next: hud.tips.next(),
        })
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
    let Some(entity) = world.get_resource::<Hud>().map(|h| h.data_error) else {
        return;
    };
    let text = error.map_or_else(String::new, |e| {
        crate::lang::text_with(world, "data.refused", &[("why", e)])
    });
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
    let window = world
        .get_resource::<WindowInfo>()
        .map_or(Vec2::new(1280.0, 720.0), |w| Vec2::new(w.width, w.height));
    let density = world
        .get_resource::<gizmo::core::window::DisplayScale>()
        .map_or(1.0, |d| d.get());
    let safe = world
        .get_resource::<gizmo::core::window::SafeArea>()
        .map(|a| *a)
        .unwrap_or_default();
    let (scale, room) = fit(window, density, &safe, touch_first(world));
    if world.get_resource::<gizmo::ui::UiScale>().as_deref() != Some(&scale) {
        tracing::info!(
            factor = scale.factor(),
            width = room.size.x,
            height = room.size.y,
            "interface scaled to the screen"
        );
        world.insert_resource(scale);
    }
    room
}

/// The interface's scale and the HUD's room on a `window` (frame pixels) of `density` frame pixels
/// per logical one, `safe` of it covered, on a touch screen or not.
fn fit(
    window: Vec2,
    density: f32,
    safe: &gizmo::core::window::SafeArea,
    touch: bool,
) -> (gizmo::ui::UiScale, Room) {
    let (near, far) = (
        Vec2::new(safe.left, safe.top).max(Vec2::ZERO),
        Vec2::new(safe.right, safe.bottom).max(Vec2::ZERO),
    );
    let uncovered = (window - near - far).max(Vec2::ONE);
    let logical = uncovered / density;
    let least = (logical.x / ROOM.x).min(logical.y / ROOM.y).min(1.0);
    let scale = gizmo::ui::UiScale::fixed(if touch { least.max(TOUCH_LEAST) } else { least });
    let px = scale.on_display(density);
    (
        scale,
        Room {
            size: uncovered / px,
            origin: near / px,
            px,
        },
    )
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

/// A node placed in window pixels, `fill` behind it, an optional `edge` of the hairline round it,
/// pixels wide.
fn node(world: &mut World, fill: Vec4, edge: f32) -> Entity {
    let e = world.spawn_bundle(NodeBundle {
        style: Style {
            position_type: PositionType::Absolute,
            border: UiRect::all(Val::Px(edge)),
            ..Default::default()
        },
        background_color: BackgroundColor(fill),
        ..Default::default()
    });
    if edge > 0.0 {
        world.add_component(e, BorderColor(EDGE));
    }
    world.add_component(e, gizmo::ui::SafeAreaRoot);
    e
}

/// A panel of frosted glass: the scene behind it blurred, tinted dark and lighter at the top, the
/// hairline round it, rounded, a shadow under it.
fn panel(world: &mut World) -> Entity {
    let e = node(world, GLASS_BOTTOM, 1.0);
    world.add_component(e, BackgroundGradient::vertical(GLASS_TOP, GLASS_BOTTOM));
    world.add_component(e, BackdropBlur(BLUR));
    world.add_component(e, BorderRadius::all(RADIUS));
    world.add_component(e, SHADOW);
    e
}

/// A panel of thicker glass: a page over the HUD, or a box that explains something.
fn thick_panel(world: &mut World) -> Entity {
    let e = panel(world);
    world.remove_component::<BackgroundGradient>(e);
    world.add_component(e, BackgroundGradient::vertical(THICK_TOP, THICK_BOTTOM));
    e
}

/// The screens before a match stand on: a deep slate, `#1d2635` a little above the middle
/// darkening to `#07090d` at the edges. Placed over the whole window by its screen.
fn backdrop(world: &mut World) -> Entity {
    let e = node(world, BACKDROP_EDGE, 0.0);
    world.add_component(
        e,
        BackgroundGradient::radial(Vec2::new(0.5, 0.42), BACKDROP_MIDDLE, BACKDROP_EDGE),
    );
    e
}

const BACKDROP_MIDDLE: Vec4 = Vec4::new(0.0123, 0.0194, 0.0356, 1.0);
const BACKDROP_EDGE: Vec4 = Vec4::new(0.0021, 0.0027, 0.0040, 1.0);

/// A recess in a panel, for a block of words on it (a nation's sheet): darker, the hairline
/// round it. Clear glass: frosted on its panel's layer, it would show the scene through the panel.
fn inset(world: &mut World) -> Entity {
    let e = node(world, WELL, 1.0);
    world.add_component(e, BorderRadius::all(BUTTON_RADIUS));
    e
}

/// A small dark badge with a number or a key on it, to sit on an icon's corner: over the icon (on
/// the marks' layer), so its letters read on any picture.
fn badge(world: &mut World, font: FontId, size: f32) -> Entity {
    let e = label(world, font, size, TextAnchor::Center);
    set_fill(world, e, BADGE);
    world.add_component(e, BorderRadius::all(4.0));
    world.add_component(e, MARKS);
    e
}

/// A badge's fill.
const BADGE: Vec4 = Vec4::new(0.0, 0.0, 0.0, 0.62);

/// Places badge `e`, showing `text`, in the bottom-right corner of the box at `at`, `size` across.
fn place_badge(world: &mut World, e: Entity, at: Vec2, size: Vec2, text: &str, shown: bool) {
    let across = Vec2::new(8.0 + 8.0 * text.chars().count() as f32, 17.0);
    place(
        world,
        e,
        at + size - across - Vec2::splat(3.0),
        across,
        shown && !text.is_empty(),
    );
    set_text(world, e, text);
}

/// Puts each of `nodes` on `layer` (module documentation).
fn raise(world: &mut World, nodes: &[Entity], layer: ZIndex) {
    for &e in nodes {
        world.add_component(e, layer);
    }
}

/// A button with a label on it: `(button, label)`.
type Button = (Entity, Entity);

fn button(world: &mut World, font: FontId, size: f32) -> Button {
    (
        bare_button(world),
        label(world, font, size, TextAnchor::Center),
    )
}

/// A button with nothing on it, for an icon: a lighter pane, the hairline round it.
fn bare_button(world: &mut World) -> Entity {
    let b = world.spawn_bundle(gizmo::ui::ButtonBundle {
        style: Style {
            position_type: PositionType::Absolute,
            border: UiRect::all(Val::Px(1.0)),
            ..Default::default()
        },
        background_color: BackgroundColor(BUTTON_FILL),
        ..Default::default()
    });
    world.add_component(b, BorderColor(EDGE));
    world.add_component(b, BorderRadius::all(BUTTON_RADIUS));
    world.add_component(b, gizmo::ui::SafeAreaRoot);
    b
}

/// Frosts button `b`, one that stands on the scene rather than on a panel: what is behind it
/// blurred, as behind a panel. (One on a panel stays clear: the blur of its layer is taken before
/// its first frosted box, so it would show the scene through the panel.)
fn frost(world: &mut World, b: Entity) {
    world.add_component(b, BackdropBlur(BLUR));
    world.add_component(b, SHADOW);
}

/// Whether the player is on the touch screen: the last pointer was a finger. Nothing hovers
/// under a finger, so what the HUD shows under the pointer it shows only while pressed there.
fn touching(world: &World) -> bool {
    world
        .get_resource::<gizmo::rts::RtsTouch>()
        .is_some_and(|t| t.active())
}

/// Whether the pointer is over button `e` — on a touch screen, pressing it ([`touch_first`]: where
/// a finger lifted, the pointer stays).
fn pointed_at(world: &World, e: Entity) -> bool {
    let wanted = if touch_first(world) {
        [gizmo::ui::Interaction::Pressed; 2]
    } else {
        [
            gizmo::ui::Interaction::Hovered,
            gizmo::ui::Interaction::Pressed,
        ]
    };
    world
        .query::<&gizmo::ui::Interaction>()
        .get(e)
        .is_some_and(|i| wanted.contains(i))
}

/// Whether button `e` was clicked (or tapped) this frame.
fn clicked(world: &World, e: Entity) -> bool {
    world
        .query::<&gizmo::ui::Clicked>()
        .get(e)
        .is_some_and(|c| c.0)
}

/// A text node: `size` pixel letters, anchored as `anchor` in its box.
fn label(world: &mut World, font: FontId, size: f32, anchor: TextAnchor) -> Entity {
    let e = node(world, Vec4::ZERO, 0.0);
    world.add_component(
        e,
        Text::screen("", font, size, Vec2::ZERO)
            .with_anchor(anchor)
            .with_color(TEXT),
    );
    e
}

/// Places `e` at `at` (window pixels, top-left), `size` across, shown or not.
fn place(world: &mut World, e: Entity, at: Vec2, size: Vec2, shown: bool) {
    if let Some(mut s) = world.query_mut::<&mut Style>().get_mut(e) {
        let inset = UiRect::new(Val::Px(at.x), Val::Auto, Val::Px(at.y), Val::Auto);
        let display = if shown { Display::Flex } else { Display::None };
        if s.inset != inset
            || s.width != Val::Px(size.x)
            || s.height != Val::Px(size.y)
            || s.display != display
        {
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

#[cfg(test)]
mod tests {
    use super::*;
    use gizmo::core::window::SafeArea;

    #[test]
    fn the_room_is_the_safe_area_and_a_finger_keeps_its_buttons_large_enough() {
        // A desktop window with room to spare: a layout pixel is a frame pixel, all of it the HUD's.
        let (scale, room) = fit(Vec2::new(1920.0, 1080.0), 1.0, &SafeArea::default(), false);
        assert_eq!(
            (scale.factor(), room),
            (
                1.0,
                Room {
                    size: Vec2::new(1920.0, 1080.0),
                    origin: Vec2::ZERO,
                    px: 1.0
                }
            )
        );

        // A phone held sideways, its camera hole covering 80 frame pixels at the left.
        let phone = Vec2::new(1428.0, 642.0);
        let hole = SafeArea {
            left: 80.0,
            ..Default::default()
        };
        let (mouse, _) = fit(phone, 1.636, &hole, false);
        let (finger, room) = fit(phone, 1.636, &hole, true);
        assert!(
            mouse.factor() < TOUCH_LEAST,
            "the room alone would make it smaller: {}",
            mouse.factor()
        );
        assert_eq!(finger.factor(), TOUCH_LEAST, "a 64 px button stays 48 dp");
        assert!((room.px - TOUCH_LEAST * 1.636).abs() < 1e-4);
        assert!(
            (room.origin.x * room.px - 80.0).abs() < 1e-3 && room.origin.y == 0.0,
            "clear of the hole: {:?}",
            room.origin
        );
        assert!(
            ((room.origin.x + room.size.x) * room.px - phone.x).abs() < 1e-3,
            "to the window's right edge"
        );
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
        assert!(
            command_grid::top(&world, window) > mouse_top,
            "the empty grid folded away"
        );
    }
}
