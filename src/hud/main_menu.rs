//! The main menu, the window's first screen (roadmap, phase 7: "Ana menü"; the design document's
//! title: "Sovereignty" alone, no subtitle): the title in the heading face over the four nations'
//! banner motifs in the accent's gold, on a deep slate lit at the middle — the nations' artworks
//! on it in turn, darkened ([`super::artwork`]) — and a column of buttons: Play (the match
//! settings), Replays (the matches kept on this computer, newest first, one to watch), Settings
//! (the settings menu), Credits (the music, pictures, voices and type of others the game uses, as
//! their licences ask: `CREDITS.md`) and, on the desktop, Quit. The browser and the phone keep no
//! replays, and a page or an app is not quit from inside it.
//!
//! What a button asks for is the app's to do ([`Choice`]): this layer only says it.

use std::path::PathBuf;

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, TextAnchor};

use super::artwork::{Artworks, Backdrop};
use super::{
    button, clicked, label, node, panel, place, pointed_at, set_fill, set_icon, set_text, Button,
    Fonts, ACCENT, BUTTON_FILL, HOVER, TEXT,
};
use crate::data::GameData;
use crate::lang::{self, Kind};
use crate::sim::HZ;

/// The title's band and the motifs' size and the gap between them, under it.
const TITLE: f32 = 96.0;
const MOTIF: f32 = 52.0;
const MOTIF_GAP: f32 = 28.0;
/// The column of buttons: its width, a button's height and the gap under it — with a mouse, and
/// with a finger (64 px is 48 dp at the touch screen's least scale).
const COLUMN: f32 = 320.0;
const ROW: (f32, f32) = (50.0, 12.0);
const ROW_TOUCH: (f32, f32) = (64.0, 10.0);
/// Between the motifs and the buttons.
const BELOW_MOTIFS: f32 = 44.0;
/// The replays' panel: its widest, the padding inside, the title's band; a replay's row, with a
/// mouse; the most replays listed.
const LIST: f32 = 760.0;
const PAD: f32 = 20.0;
const LIST_TITLE: f32 = 58.0;
const LIST_ROW: f32 = 40.0;
pub const MOST_REPLAYS: usize = 8;
/// The credits' panel, and the size of its words.
const CREDITS: Vec2 = Vec2::new(880.0, 480.0);
const CREDITS_TEXT: f32 = 15.5;
/// Seconds each nation's artwork stays behind the menu before the next.
const HOLD: f64 = 12.0;
/// The key that goes back from the replays.
const BACK_KEY: &str = "escape";

/// What the player asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// To choose a match's settings.
    Play,
    /// To play the tutorial.
    Tutorial,
    /// To watch the replay kept at this path.
    Watch(PathBuf),
    /// To close the game.
    Quit,
}

/// A replay kept on this computer, as the list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptReplay {
    pub path: PathBuf,
    /// When its match ended, as its file is named: `2026-12-08 14:30 UTC`.
    pub when: String,
    /// The template its map was made from; `None` for a test map.
    pub map: Option<String>,
    /// Each player's nation, by id.
    pub nations: Vec<String>,
    /// How long it is, simulation steps.
    pub steps: u64,
}

/// The menu's buttons, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Play,
    Tutorial,
    Replays,
    Settings,
    Credits,
    Quit,
}

impl Item {
    fn key(self) -> &'static str {
        match self {
            Item::Play => "menu.play",
            Item::Tutorial => "menu.tutorial",
            Item::Replays => "menu.replays",
            Item::Settings => "menu.settings",
            Item::Credits => "menu.credits",
            Item::Quit => "menu.quit",
        }
    }
}

/// The menu (a resource while it is on screen).
pub struct MainMenu {
    backdrop: Backdrop,
    /// When the menu was shown: the artworks take their turns from then.
    shown: f64,
    title: Entity,
    /// Each nation's motif, by its id.
    motifs: Vec<Entity>,
    items: Vec<(Item, Button)>,
    /// The data has a tutorial.
    tutorial: bool,
    version: Entity,
    list: ReplayList,
    /// The replays are listed in the column's place.
    listing: bool,
    credits: Credits,
    /// The credits are shown in the column's place.
    crediting: bool,
}

/// The credits' panel: its title, its words and Back.
struct Credits {
    panel: Entity,
    title: Entity,
    text: Entity,
    back: Button,
}

/// The replays' panel.
struct ReplayList {
    panel: Entity,
    title: Entity,
    rows: Vec<Button>,
    /// "None kept yet", or why the one clicked could not be watched.
    said: Entity,
    back: Button,
    /// The replays kept, newest first; `None` where this computer keeps none.
    kept: Option<Vec<KeptReplay>>,
    refused: Option<String>,
}

impl MainMenu {
    /// The button of `item`, if the menu offers it (for `--test`).
    pub fn button(&self, item: Item) -> Option<Entity> {
        self.items
            .iter()
            .find(|(i, _)| *i == item && self.offers(*i))
            .map(|(_, b)| b.0)
    }

    /// The credits' Back, while they are shown (for `--test`).
    pub fn credits_back(&self) -> Option<Entity> {
        self.crediting.then_some(self.credits.back.0)
    }

    /// The listed replays' buttons, newest first, and Back (for `--test`).
    pub fn replay_buttons(&self) -> (Vec<Entity>, Entity) {
        (
            self.list
                .rows
                .iter()
                .take(self.list.kept.as_ref().map_or(0, Vec::len))
                .map(|b| b.0)
                .collect(),
            self.list.back.0,
        )
    }

    /// Whether `item` is offered here: the tutorial where the data has one, Replays where they are
    /// kept, Quit on the desktop.
    fn offers(&self, item: Item) -> bool {
        match item {
            Item::Play | Item::Settings | Item::Credits => true,
            Item::Tutorial => self.tutorial,
            Item::Replays => self.list.kept.is_some(),
            Item::Quit => !cfg!(any(target_arch = "wasm32", target_os = "android")),
        }
    }
}

/// Puts the menu on screen: `data`'s nations' motifs, and Replays if this computer keeps them
/// (`replays`, newest first; `None` where there is no folder for them).
pub fn spawn(world: &mut World, fonts: Fonts, data: &GameData, replays: Option<Vec<KeptReplay>>) {
    let backdrop = Backdrop::spawn(world);
    let shown = world
        .get_resource::<gizmo::core::time::Time>()
        .map_or(0.0, |t| t.elapsed());
    let title = label(world, fonts.heading, 72.0, TextAnchor::Center);
    if let Some(mut t) = world
        .query_mut::<&mut gizmo::renderer::components::Text>()
        .get_mut(title)
    {
        t.color = TEXT;
    }
    let motifs = data
        .nations
        .keys()
        .map(|nation| {
            let e = node(world, Vec4::ZERO, 0.0);
            set_icon(world, e, Some(nation));
            if let Some(mut s) = world.query_mut::<&mut Sprite>().get_mut(e) {
                s.color = ACCENT;
            }
            e
        })
        .collect();
    let items = [
        Item::Play,
        Item::Tutorial,
        Item::Replays,
        Item::Settings,
        Item::Credits,
        Item::Quit,
    ]
    .into_iter()
    .map(|item| (item, button(world, fonts.heading, 22.0)))
    .collect();
    let version = label(world, fonts.body, 14.0, TextAnchor::BottomRight);
    let kept = replays.map(|mut r| {
        r.truncate(MOST_REPLAYS);
        r
    });
    let list = ReplayList {
        panel: panel(world),
        title: label(world, fonts.heading, 28.0, TextAnchor::Center),
        rows: (0..MOST_REPLAYS)
            .map(|_| button(world, fonts.body, 16.0))
            .collect(),
        said: label(world, fonts.body, 16.0, TextAnchor::Center),
        back: button(world, fonts.heading, 20.0),
        kept,
        refused: None,
    };
    let credits = Credits {
        panel: panel(world),
        title: label(world, fonts.heading, 28.0, TextAnchor::Center),
        text: label(world, fonts.body, CREDITS_TEXT, TextAnchor::TopLeft),
        back: button(world, fonts.heading, 20.0),
    };
    tracing::info!(
        replays = list.kept.as_ref().map(Vec::len),
        "main menu shown"
    );
    world.insert_resource(MainMenu {
        backdrop,
        shown,
        title,
        motifs,
        items,
        tutorial: data.tutorial.is_some(),
        version,
        list,
        listing: false,
        credits,
        crediting: false,
    });
}

/// Lays the menu out in a `window` of layout pixels and says what the player asked for, if they
/// did this frame. Replays and Settings are the menu's own to open.
pub fn update(world: &mut World, window: Vec2, data: &GameData) -> Option<Choice> {
    let mut menu = world.remove_resource::<MainMenu>()?;
    let touch = super::touch_first(world);
    let (row, gap) = if touch { ROW_TOUCH } else { ROW };
    let mut choice = None;
    // The nations' artworks in turn.
    let now = world
        .get_resource::<gizmo::core::time::Time>()
        .map_or(0.0, |t| t.elapsed());
    let works: Vec<String> = world
        .get_resource::<Artworks>()
        .map(|a| a.nations().map(str::to_string).collect())
        .unwrap_or_default();
    let turn = ((now - menu.shown).max(0.0) / HOLD) as usize;
    let work = works.get(turn % works.len().max(1)).map(String::as_str);
    menu.backdrop.update(world, window, work);

    // The title, the motifs and the column, as one block in the middle.
    let column = !menu.listing && !menu.crediting;
    let offered: Vec<(Item, Button)> = menu
        .items
        .iter()
        .copied()
        .filter(|(i, _)| menu.offers(*i))
        .collect();
    for &(item, (b, text)) in &menu.items {
        if !menu.offers(item) {
            place(world, b, Vec2::ZERO, Vec2::ZERO, false);
            place(world, text, Vec2::ZERO, Vec2::ZERO, false);
        }
    }
    let block = TITLE + MOTIF + BELOW_MOTIFS + offered.len() as f32 * (row + gap) - gap;
    let top = ((window.y - block) / 2.0).max(0.0);
    place(
        world,
        menu.title,
        Vec2::new(0.0, top),
        Vec2::new(window.x, TITLE),
        column,
    );
    let words = lang::text(world, "menu.title");
    set_text(world, menu.title, &words);
    let across = menu.motifs.len() as f32 * (MOTIF + MOTIF_GAP) - MOTIF_GAP;
    for (i, &m) in menu.motifs.iter().enumerate() {
        let at = Vec2::new(
            (window.x - across) / 2.0 + i as f32 * (MOTIF + MOTIF_GAP),
            top + TITLE,
        );
        place(world, m, at, Vec2::splat(MOTIF), column);
    }
    let mut y = top + TITLE + MOTIF + BELOW_MOTIFS;
    for &(item, (b, text)) in &offered {
        let at = Vec2::new((window.x - COLUMN) / 2.0, y);
        place(world, b, at, Vec2::new(COLUMN, row), column);
        place(world, text, at, Vec2::new(COLUMN, row), column);
        set_fill(
            world,
            b,
            if pointed_at(world, b) {
                HOVER
            } else {
                BUTTON_FILL
            },
        );
        let words = lang::text(world, item.key());
        set_text(world, text, &words);
        y += row + gap;
        if !column || !clicked(world, b) {
            continue;
        }
        tracing::debug!(?item, "main menu");
        match item {
            Item::Play => choice = Some(Choice::Play),
            Item::Tutorial => choice = Some(Choice::Tutorial),
            Item::Replays => {
                menu.listing = true;
                menu.list.refused = None;
            }
            Item::Settings => super::settings::open(world),
            Item::Credits => menu.crediting = true,
            Item::Quit => choice = Some(Choice::Quit),
        }
    }
    place(
        world,
        menu.version,
        Vec2::ZERO,
        window - Vec2::splat(10.0),
        true,
    );
    set_text(world, menu.version, concat!("v", env!("CARGO_PKG_VERSION")));

    if menu.credits.update(world, window, menu.crediting) {
        menu.crediting = false;
    }
    if let Some(watch) = menu.list.update(world, window, data, menu.listing, touch) {
        match watch {
            Some(path) => choice = Some(Choice::Watch(path)),
            None => menu.listing = false,
        }
    }
    world.insert_resource(menu);
    choice
}

impl Credits {
    /// Lays the credits out, shown or not; `true` when Back (or Escape) was asked for.
    fn update(&self, world: &mut World, window: Vec2, shown: bool) -> bool {
        let width = CREDITS.x.min(window.x - 16.0);
        let height = CREDITS.y.min(window.y - 16.0);
        let at = ((window - Vec2::new(width, height)) / 2.0).max(Vec2::ZERO);
        place(world, self.panel, at, Vec2::new(width, height), shown);
        place(world, self.title, at, Vec2::new(width, LIST_TITLE), shown);
        let words = lang::text(world, "menu.credits");
        set_text(world, self.title, &words);
        place(
            world,
            self.text,
            at + Vec2::new(PAD, LIST_TITLE),
            Vec2::new(width - 2.0 * PAD, height - LIST_TITLE - ROW.0 - 3.0 * PAD),
            shown,
        );
        let words = lang::text(world, "menu.credits_text");
        set_text(world, self.text, &words);
        let (b, text) = self.back;
        let back_at = at + Vec2::new((width - COLUMN) / 2.0, height - PAD - ROW.0);
        place(world, b, back_at, Vec2::new(COLUMN, ROW.0), shown);
        place(world, text, back_at, Vec2::new(COLUMN, ROW.0), shown);
        set_fill(
            world,
            b,
            if pointed_at(world, b) {
                HOVER
            } else {
                BUTTON_FILL
            },
        );
        let words = lang::text(world, "menu.back");
        set_text(world, text, &words);
        let escape = world
            .get_resource::<Input>()
            .is_some_and(|i| code_from_name(BACK_KEY).is_some_and(|k| i.is_key_just_pressed(k)));
        shown && (clicked(world, b) || escape)
    }
}

impl ReplayList {
    /// Lays the list out, shown or not; `Some(Some(path))` when a replay was clicked, `Some(None)`
    /// for Back.
    fn update(
        &self,
        world: &mut World,
        window: Vec2,
        data: &GameData,
        shown: bool,
        touch: bool,
    ) -> Option<Option<PathBuf>> {
        let row = if touch { ROW_TOUCH.0 } else { LIST_ROW };
        let gap = if touch { ROW_TOUCH.1 } else { 6.0 };
        // As many rows as the window holds, under the title and over the line and Back.
        let room = window.y - 2.0 * PAD - LIST_TITLE - 28.0 - ROW.0 - 2.0 * PAD;
        let fits = ((room + gap) / (row + gap)).floor().max(1.0) as usize;
        let kept: &[KeptReplay] = self.kept.as_deref().unwrap_or_default();
        let listed = kept.len().min(fits);
        let width = LIST.min(window.x - 16.0);
        let height = LIST_TITLE + listed as f32 * (row + gap) + 28.0 + ROW.0 + 2.0 * PAD;
        let at = ((window - Vec2::new(width, height)) / 2.0).max(Vec2::ZERO);
        place(world, self.panel, at, Vec2::new(width, height), shown);
        place(world, self.title, at, Vec2::new(width, LIST_TITLE), shown);
        let words = lang::text(world, "menu.replays");
        set_text(world, self.title, &words);
        let mut asked = None;
        for (i, &(b, text)) in self.rows.iter().enumerate() {
            let here = shown && i < listed;
            let b_at = at + Vec2::new(PAD, LIST_TITLE + i as f32 * (row + gap));
            place(world, b, b_at, Vec2::new(width - 2.0 * PAD, row), here);
            place(world, text, b_at, Vec2::new(width - 2.0 * PAD, row), here);
            let Some(kept) = kept.get(i).filter(|_| here) else {
                continue;
            };
            set_fill(
                world,
                b,
                if pointed_at(world, b) {
                    HOVER
                } else {
                    BUTTON_FILL
                },
            );
            let words = describe(world, data, kept);
            set_text(world, text, &words);
            if clicked(world, b) {
                asked = Some(Some(kept.path.clone()));
            }
        }
        let said_at = at + Vec2::new(0.0, LIST_TITLE + listed as f32 * (row + gap));
        place(world, self.said, said_at, Vec2::new(width, 28.0), shown);
        let said = match (&self.refused, kept.is_empty()) {
            (Some(why), _) => lang::text_with(world, "menu.replay_refused", &[("why", why)]),
            (None, true) => lang::text(world, "menu.no_replays"),
            (None, false) => String::new(),
        };
        set_text(world, self.said, &said);
        let (b, text) = self.back;
        let back_at = at + Vec2::new((width - COLUMN) / 2.0, height - PAD - ROW.0);
        place(world, b, back_at, Vec2::new(COLUMN, ROW.0), shown);
        place(world, text, back_at, Vec2::new(COLUMN, ROW.0), shown);
        set_fill(
            world,
            b,
            if pointed_at(world, b) {
                HOVER
            } else {
                BUTTON_FILL
            },
        );
        let words = lang::text(world, "menu.back");
        set_text(world, text, &words);
        let escape = world
            .get_resource::<Input>()
            .is_some_and(|i| code_from_name(BACK_KEY).is_some_and(|k| i.is_key_just_pressed(k)));
        if shown && (clicked(world, b) || escape) {
            asked = Some(None);
        }
        asked.filter(|_| shown)
    }
}

/// A kept replay in a line: when, where, who, how long.
fn describe(world: &World, data: &GameData, kept: &KeptReplay) -> String {
    let map = match &kept.map {
        Some(id) => data
            .maps
            .templates
            .get(id)
            .map_or_else(|| id.clone(), |t| lang::name(world, Kind::Map, id, &t.name)),
        None => lang::text(world, "menu.test_map"),
    };
    let nations: Vec<String> = kept
        .nations
        .iter()
        .map(|id| {
            data.nations.get(id).map_or_else(
                || id.clone(),
                |n| lang::name(world, Kind::Nation, id, &n.name),
            )
        })
        .collect();
    let seconds = kept.steps / u64::from(HZ);
    let length = format!("{}:{:02}", seconds / 60, seconds % 60);
    format!(
        "{}  ·  {map}  ·  {}  ·  {length}",
        kept.when,
        nations.join(", ")
    )
}

/// The replays this computer keeps, newest first, to list: offered once the window knows its
/// folder.
pub fn offer_replays(world: &mut World, mut replays: Vec<KeptReplay>) {
    replays.truncate(MOST_REPLAYS);
    if let Some(mut menu) = world.get_resource_mut::<MainMenu>() {
        menu.list.kept = Some(replays);
    }
}

/// The replay at `path` could not be watched, for `why`: said under the list, which stays.
pub fn refuse(world: &mut World, why: &str) {
    if let Some(mut menu) = world.get_resource_mut::<MainMenu>() {
        menu.list.refused = Some(why.to_string());
    }
}

/// Takes the menu off the screen.
pub fn close(world: &mut World) {
    let Some(menu) = world.remove_resource::<MainMenu>() else {
        return;
    };
    menu.backdrop.despawn(world);
    let mut nodes = vec![
        menu.title,
        menu.version,
        menu.list.panel,
        menu.list.title,
        menu.list.said,
        menu.list.back.0,
        menu.list.back.1,
        menu.credits.panel,
        menu.credits.title,
        menu.credits.text,
        menu.credits.back.0,
        menu.credits.back.1,
    ];
    nodes.extend(menu.motifs);
    for (_, (b, t)) in menu.items {
        nodes.extend([b, t]);
    }
    for (b, t) in menu.list.rows {
        nodes.extend([b, t]);
    }
    for e in nodes {
        if let Some(e) = world.live(e) {
            world.despawn(e);
        }
    }
}

#[cfg(test)]
mod tests;
