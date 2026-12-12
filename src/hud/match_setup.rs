//! The match settings, before a match (design document, section 8, "Maç ayarları"): the map — a
//! template of `data/maps.ron` at a size from a seed, or a test map —, whether the Industrial age
//! is played, the sovereignty target or none, whether a wonder wins, the age everyone starts in,
//! the population cap, the computer players' difficulty (a gathering advantage said beside its
//! name: section 12, "oyuncuya açıkça bildirilir"), and every player's nation. Each is a button
//! showing its value; a click moves it on to the next. What a nation does is in a recess at the
//! right: the player's, or that of the player whose button is under the pointer — that nation's
//! artwork behind its words, and behind the panel ([`super::artwork`]). Start makes the map and the match; a map that cannot be made is said on the panel.
//! Back returns to the main menu ([`super::main_menu`]).
//!
//! Two layouts ([`Layout`]): roomy, each button beside its name; and compact, for a touch screen or
//! a window too low for the roomy one — buttons a finger can press (48 dp), three to a row, each
//! saying its own name, with the nation's first lines and Start along the bottom.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::artwork::{Backdrop, Picture};
use super::{
    button, clicked, describe, inset, label, map_preview, panel, place, pointed_at, set_fill,
    set_text, Button, BUTTON_FILL, HOVER,
};
use crate::data::{Age, GameData};
use crate::lang::{self, Kind};
use crate::sim::settings::MatchSettings;
use crate::sim::{MapChoice, Scenario};

/// The panel's size at most; it shrinks to the window, leaving [`MARGIN`] round it.
const WIDTH: f32 = 820.0;
const HEIGHT: f32 = 700.0;
const MARGIN: f32 = 8.0;
const PAD: f32 = 24.0;
/// A setting's row: its name's width, its button's, the height, the gap under it.
const NAME: f32 = 190.0;
const VALUE: f32 = 230.0;
const ROW: f32 = 32.0;
const GAP: f32 = 6.0;
const START: Vec2 = Vec2::new(200.0, 48.0);
/// Back's width: beside Start's row at the left, and in the compact layout left of Start.
const BACK: f32 = 150.0;
const BACK_COMPACT: f32 = 140.0;
/// The compact layout: buttons to a row, their height (48 dp at the touch screen's least scale),
/// the gap between them, and where their first row starts below the panel's top.
const COLUMNS: usize = 3;
const CELL_HEIGHT: f32 = 64.0;
const CELL_GAP: f32 = 8.0;
const CELLS_TOP: f32 = 64.0;
/// The compact layout on a wide screen (a phone's, a browser's): a fourth button to a row where
/// each is still this wide, the longest words ("Başlangıç çağı: İmparatorluk Çağı", ~195) and a
/// margin. The row it saves is the nation's sheet's: on a phone of 2400 × 1080 three to a row left
/// it four lines, the nation's name and two of its things (2026-12-09); four leave it nine.
const COLUMNS_WIDE: usize = 4;
const CELL_LEAST: f32 = 236.0;
/// A line on the nation's sheet, about: how many of the nation's lines the compact sheet holds.
/// The 16 px face's lines are 16 apart (measured on a phone's frame, 2026-12-09); a little over.
const LINE: f32 = 16.5;
/// A button that cannot change (a test map's size and seed).
const FIXED: Vec4 = Vec4::new(0.0, 0.0, 0.0, 0.25);
/// How wide a letter of the 16 px face is, about: how many fit across the sheet.
const LETTER: f32 = 6.6;
/// The map's preview: as wide as it may be in the roomy layout, the least it is shown at in the
/// compact one, and the gap between it and the nation's sheet.
const PREVIEW_MOST: f32 = 240.0;
const PREVIEW_LEAST: f32 = 72.0;
const PREVIEW_GAP: f32 = 12.0;
/// How far the preview's frame stands out round its picture.
const PREVIEW_FRAME: f32 = 4.0;
/// The test maps offered, by their names in `Scenario::MAPS`; the player reads each as
/// `setup.test_map.<name>`.
const TEST_MAPS: [&str; 3] = ["duel", "coast", "river"];

/// The settings, in the order they are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Map,
    Size,
    Seed,
    Industrial,
    Target,
    Wonder,
    Age,
    PopCap,
    Difficulty,
}

/// Each setting with the key of its name.
const SETTINGS: [(Setting, &str); 9] = [
    (Setting::Map, "setup.map"),
    (Setting::Size, "setup.size"),
    (Setting::Seed, "setup.seed"),
    (Setting::Industrial, "setup.industrial"),
    (Setting::Target, "setup.target"),
    (Setting::Wonder, "setup.wonder"),
    (Setting::Age, "setup.age"),
    (Setting::PopCap, "setup.pop_cap"),
    (Setting::Difficulty, "setup.difficulty"),
];

/// Whether this is a phone or a browser: the population cap is then at most the data's
/// `mobile_pop_cap` (roadmap, phase 6), which is its default.
const MOBILE: bool = cfg!(any(target_os = "android", target_arch = "wasm32"));

/// The most players a map has (`data/maps.ron`'s largest size).
const MOST_PLAYERS: usize = 4;

/// What is picked: an index into each setting's choices.
#[derive(Clone, Debug)]
struct Picked {
    /// Into [`Options::maps`].
    map: usize,
    /// Into [`Options::sizes`].
    size: usize,
    seed: u64,
    industrial: bool,
    /// One of [`Options::targets`]; `None` is off.
    target: Option<u32>,
    wonder: bool,
    /// One of [`Options::ages`].
    age: Age,
    /// Into [`Options::pop_caps`].
    pop_cap: usize,
    /// Each player's nation, into [`Options::nations`].
    nations: [usize; MOST_PLAYERS],
    /// The computer players', into [`Options::difficulties`].
    difficulty: usize,
}

/// What each setting offers, read from the data.
struct Options {
    /// A template's id and English name, or a test map's (no name: its words are the table's).
    maps: Vec<(MapKind, String)>,
    /// A size's id and how many play it.
    sizes: Vec<(String, usize)>,
    /// Per map, the sizes it has: a template's that `data/maps.ron` makes, a test map's its own.
    fits: Vec<Vec<bool>>,
    /// The rules' targets, the Industrial age's, and each one's default.
    targets: Vec<u32>,
    industrial_target: u32,
    defaults: [u32; 2],
    ages: Vec<Age>,
    pop_caps: Vec<u32>,
    /// A nation's id and English name.
    nations: Vec<(String, String)>,
    /// A difficulty level's id, English name and gathering factor, easiest first; and the
    /// default's place.
    difficulties: Vec<(String, String, f32)>,
    default_difficulty: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum MapKind {
    Template(String),
    Test(&'static str),
}

/// The settings panel (a resource while it is shown).
pub struct MatchSetup {
    backdrop: Backdrop,
    panel: Entity,
    title: Entity,
    /// Per setting: its name and its button.
    rows: Vec<(Setting, Entity, Button)>,
    players_title: Entity,
    /// Per player that may play: its name and its button.
    players: Vec<(Entity, Button)>,
    sheet: Entity,
    /// The sheet's nation's artwork, under its words (which are on the marks' layer, over its veil).
    art: Picture,
    about: Entity,
    /// The nation the sheet shows and the first of its things on it: a sheet too short for all of
    /// them shows them a page at a time, the next at a tap on it.
    page: (usize, usize),
    /// The map's preview, its frame and its picture (none without the preview's image), and the
    /// map it shows.
    preview: Option<(Entity, Entity)>,
    previewed: Option<MapChoice>,
    error: Entity,
    start: Button,
    back: Button,
    options: Options,
    picked: Picked,
}

/// What the player chose on the screen.
pub enum Chosen {
    /// To play this match.
    Start(Box<Scenario>),
    /// To go back to the main menu.
    Back,
}

impl MatchSetup {
    /// The button of `setting`.
    pub fn button(&self, setting: Setting) -> Option<Entity> {
        self.rows.iter().find(|r| r.0 == setting).map(|r| r.2 .0)
    }

    /// The button of player `i`'s nation (0 the player).
    pub fn player(&self, i: usize) -> Option<Entity> {
        self.players.get(i).map(|p| p.1 .0)
    }

    /// The nation player `i` plays now, by id.
    pub fn nation(&self, i: usize) -> Option<&str> {
        self.picked
            .nations
            .get(i)
            .and_then(|&n| self.options.nations.get(n))
            .map(|n| n.0.as_str())
    }

    /// `setting`'s value as its button shows it.
    pub fn shown(&self, world: &World, setting: Setting) -> String {
        self.picked.shown(world, setting, &self.options)
    }

    /// The Start button.
    pub fn start(&self) -> Entity {
        self.start.0
    }

    /// The Back button.
    pub fn back(&self) -> Entity {
        self.back.0
    }

    /// The nation's sheet, a tap on which turns its page, and the words on it.
    pub fn sheet(&self) -> (Entity, Entity) {
        (self.sheet, self.about)
    }
}

/// Shows the panel over the empty world, on `data`'s choices, the map first picked as `map` says
/// and every other setting as the rules have it.
pub fn spawn(world: &mut World, fonts: super::Fonts, data: &GameData, map: &MapChoice) {
    let options = Options::of(data, MOBILE);
    let defaults = MatchSettings::of(data);
    let default_cap = if MOBILE {
        defaults.pop_cap.min(data.rules.settings.mobile_pop_cap)
    } else {
        defaults.pop_cap
    };
    let index = |kind: &MapKind| {
        options
            .maps
            .iter()
            .position(|(k, _)| k == kind)
            .unwrap_or(0)
    };
    let (map_at, size_at, seed) = match map {
        MapChoice::Test(name) => (
            index(&MapKind::Test(
                TEST_MAPS
                    .iter()
                    .find(|t| *t == name)
                    .map_or(TEST_MAPS[0], |t| t),
            )),
            0,
            1,
        ),
        MapChoice::Made {
            template,
            size,
            seed,
        } => (
            index(&MapKind::Template(template.clone())),
            options.sizes.iter().position(|s| &s.0 == size).unwrap_or(0),
            *seed,
        ),
    };
    // The player on the nation every test plays, the others on the ones after it.
    let first = options
        .nations
        .iter()
        .position(|n| n.0 == Scenario::NATION)
        .unwrap_or(0);
    let n = options.nations.len().max(1);
    let picked = Picked {
        map: map_at,
        size: size_at,
        seed,
        industrial: defaults.industrial,
        target: defaults.target,
        wonder: defaults.wonder_victory,
        age: Age::Tribal,
        pop_cap: options
            .pop_caps
            .iter()
            .position(|c| *c == default_cap)
            .unwrap_or(0),
        nations: std::array::from_fn(|i| (first + i) % n),
        difficulty: options.default_difficulty,
    };
    let backdrop = Backdrop::spawn(world);
    let panel = panel(world);
    let title = label(world, fonts.heading, 32.0, TextAnchor::Center);
    let rows = SETTINGS
        .iter()
        .map(|&(setting, _)| {
            (
                setting,
                label(world, fonts.body, 17.0, TextAnchor::CenterLeft),
                button(world, fonts.body, 17.0),
            )
        })
        .collect();
    let players_title = label(world, fonts.heading, 21.0, TextAnchor::CenterLeft);
    let players = (0..MOST_PLAYERS)
        .map(|_| {
            (
                label(world, fonts.body, 17.0, TextAnchor::CenterLeft),
                button(world, fonts.body, 17.0),
            )
        })
        .collect();
    let sheet = inset(world);
    // A tap on the sheet turns its page.
    world.add_component(sheet, gizmo::ui::Interaction::default());
    world.add_component(sheet, gizmo::ui::Clicked::default());
    let art = Picture::sheet(world);
    let about = label(world, fonts.body, 16.0, TextAnchor::TopLeft);
    // Over the artwork's veil.
    super::raise(world, &[about], super::MARKS);
    // (the frame first, so the picture lies over it)
    let preview = if world.get_resource::<map_preview::PreviewImage>().is_some() {
        let frame = inset(world);
        map_preview::spawn(world).map(|picture| (frame, picture))
    } else {
        None
    };
    let error = label(world, fonts.body, 16.0, TextAnchor::Center);
    let start = button(world, fonts.heading, 22.0);
    let back = button(world, fonts.heading, 20.0);
    tracing::info!(
        maps = options.maps.len(),
        nations = options.nations.len(),
        "match settings shown"
    );
    world.insert_resource(MatchSetup {
        backdrop,
        panel,
        title,
        rows,
        players_title,
        players,
        sheet,
        art,
        about,
        page: (0, 0),
        preview,
        previewed: None,
        error,
        start,
        back,
        options,
        picked,
    });
}

impl Options {
    /// What the settings offer on `data`; on a phone or in a browser (`mobile`), no population cap
    /// above the data's `mobile_pop_cap`.
    fn of(data: &GameData, mobile: bool) -> Self {
        let maps: Vec<(MapKind, String)> = data
            .maps
            .templates
            .iter()
            .map(|(id, t)| (MapKind::Template(id.clone()), t.name.clone()))
            .chain(
                TEST_MAPS
                    .iter()
                    .map(|id| (MapKind::Test(id), String::new())),
            )
            .collect();
        let sizes: Vec<(String, usize)> = data
            .maps
            .sizes
            .iter()
            .map(|(id, s)| (id.clone(), s.players as usize))
            .collect();
        let fits = maps
            .iter()
            .map(|(kind, _): &(MapKind, String)| {
                sizes
                    .iter()
                    .map(|(size, _)| match kind {
                        MapKind::Template(t) => data.maps.makes(t, size),
                        MapKind::Test(_) => true,
                    })
                    .collect()
            })
            .collect();
        let settings = &data.rules.settings;
        let targets = settings.targets.clone();
        let defaults = [
            MatchSettings::default_target(data, false),
            MatchSettings::default_target(data, true),
        ];
        let pop_caps = settings
            .pop_caps
            .iter()
            .copied()
            .filter(|&c| !mobile || c <= settings.mobile_pop_cap)
            .collect();
        let nations = data
            .nations
            .values()
            .map(|n| (n.id.clone(), n.name.clone()))
            .collect();
        let difficulties: Vec<(String, String, f32)> = data
            .difficulty
            .in_order()
            .into_iter()
            .map(|(id, l)| (id.clone(), l.name.clone(), l.gather))
            .collect();
        let default_difficulty = difficulties
            .iter()
            .position(|d| d.0 == data.difficulty.default)
            .unwrap_or(0);
        Self {
            maps,
            sizes,
            fits,
            targets,
            industrial_target: settings.industrial.target,
            defaults,
            ages: MatchSettings::ages(data),
            pop_caps,
            nations,
            difficulties,
            default_difficulty,
        }
    }

    /// The targets offered, then off: with the Industrial age, its own target among them.
    fn targets(&self, industrial: bool) -> Vec<Option<u32>> {
        let mut targets = self.targets.clone();
        if industrial {
            targets.push(self.industrial_target);
        }
        targets.sort_unstable();
        targets.dedup();
        targets
            .into_iter()
            .map(Some)
            .chain(std::iter::once(None))
            .collect()
    }

    /// The ages a match may start in: without the Industrial age, not in it.
    fn ages(&self, industrial: bool) -> Vec<Age> {
        self.ages
            .iter()
            .copied()
            .filter(|a| industrial || *a != Age::Industrial)
            .collect()
    }
}

impl Picked {
    /// The map picked, made or named.
    fn map(&self, options: &Options) -> MapChoice {
        match &options.maps[self.map].0 {
            MapKind::Template(id) => MapChoice::Made {
                template: id.clone(),
                size: options.sizes[self.size].0.clone(),
                seed: self.seed,
            },
            MapKind::Test(name) => MapChoice::Test((*name).to_string()),
        }
    }

    /// How many play on the map picked.
    fn players(&self, options: &Options) -> usize {
        match &options.maps[self.map].0 {
            MapKind::Template(_) => options.sizes[self.size].1,
            MapKind::Test(name) => Scenario::named(name).map_or(2, |s| s.players.len()),
        }
        .min(MOST_PLAYERS)
    }

    fn settings(&self, options: &Options) -> MatchSettings {
        MatchSettings {
            target: self.target,
            wonder_victory: self.wonder,
            start_age: self.age,
            industrial: self.industrial,
            pop_cap: options.pop_caps[self.pop_cap],
            // Computer players play the others (`app` names them), at the difficulty picked.
            raids: false,
            computers: Vec::new(),
            difficulty: options
                .difficulties
                .get(self.difficulty)
                .map(|d| d.0.clone()),
        }
    }

    /// `setting`'s value as the button shows it, in `world`'s language.
    fn shown(&self, world: &World, setting: Setting, options: &Options) -> String {
        let test = matches!(options.maps[self.map].0, MapKind::Test(_));
        let on_off = |on: bool| lang::text(world, if on { "setup.on" } else { "setup.off" });
        match setting {
            Setting::Map => match &options.maps[self.map] {
                (MapKind::Template(id), name) => lang::name(world, Kind::Map, id, name),
                (MapKind::Test(id), _) => lang::text(world, &format!("setup.test_map.{id}")),
            },
            Setting::Size if test => "1 v 1".to_string(),
            Setting::Size => match options.sizes[self.size] {
                // Each for themselves: so many players.
                (ref id, players) if !id.contains('v') => {
                    lang::count(world, "setup.free_for_all", players as i64, &[])
                }
                (ref id, _) => id.replace('v', " v "),
            },
            Setting::Seed if test => "—".to_string(),
            Setting::Seed => self.seed.to_string(),
            Setting::Industrial => on_off(self.industrial),
            Setting::Target => self
                .target
                .map_or_else(|| on_off(false), |t| lang::thousands(world, t.into())),
            Setting::Wonder => on_off(self.wonder),
            Setting::Age => crate::lang::age(world, self.age),
            Setting::PopCap => options.pop_caps[self.pop_cap].to_string(),
            Setting::Difficulty => match options.difficulties.get(self.difficulty) {
                Some((id, name, gather)) if *gather != 1.0 => lang::text_with(
                    world,
                    "setup.gathers",
                    &[
                        ("level", &lang::name(world, Kind::Level, id, name)),
                        ("factor", &lang::number(world, gather)),
                    ],
                ),
                Some((id, name, _)) => lang::name(world, Kind::Level, id, name),
                None => "—".to_string(),
            },
        }
    }

    /// Whether `setting` can change on the map picked: a test map has its own size and no seed.
    fn changes(&self, setting: Setting, options: &Options) -> bool {
        !(matches!(setting, Setting::Size | Setting::Seed)
            && matches!(options.maps[self.map].0, MapKind::Test(_)))
    }

    /// Moves `setting` on to its next value. A size the map has no map at is passed over, and a
    /// map picked that has none at the size picked comes with its first. Turning the Industrial
    /// age on or off brings the target to that one's default, and a start in the Industrial age
    /// back to the age before it.
    fn next(&mut self, setting: Setting, options: &Options) {
        let on = |i: usize, n: usize| (i + 1) % n.max(1);
        let fits = |map: usize, size: usize| options.fits[map][size];
        match setting {
            Setting::Map => {
                self.map = on(self.map, options.maps.len());
                if !fits(self.map, self.size) {
                    self.size = (0..options.sizes.len())
                        .find(|&s| fits(self.map, s))
                        .unwrap_or(0);
                }
            }
            Setting::Size => {
                let n = options.sizes.len();
                self.size = (1..=n)
                    .map(|k| (self.size + k) % n.max(1))
                    .find(|&s| fits(self.map, s))
                    .unwrap_or(self.size);
            }
            Setting::Seed => self.seed = reroll(self.seed),
            Setting::Industrial => {
                self.industrial = !self.industrial;
                self.target = Some(options.defaults[usize::from(self.industrial)]);
                if !options.ages(self.industrial).contains(&self.age) {
                    self.age = options
                        .ages(self.industrial)
                        .last()
                        .copied()
                        .unwrap_or(Age::Tribal);
                }
            }
            Setting::Target => self.target = after(&options.targets(self.industrial), self.target),
            Setting::Wonder => self.wonder = !self.wonder,
            Setting::Age => self.age = after(&options.ages(self.industrial), self.age),
            Setting::PopCap => self.pop_cap = on(self.pop_cap, options.pop_caps.len()),
            Setting::Difficulty => {
                self.difficulty = on(self.difficulty, options.difficulties.len())
            }
        }
    }
}

/// The value after `now` in `list`, round to the first; the first if `now` is not in it.
fn after<T: Copy + PartialEq>(list: &[T], now: T) -> T {
    list.iter()
        .position(|v| *v == now)
        .map_or(list[0], |i| list[(i + 1) % list.len()])
}

/// Another seed from `seed` (SplitMix64's step), kept to five digits for reading out.
fn reroll(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) % 100_000
}

/// Brings the panel up to date and acts on its buttons: once Start is pressed and the map is made,
/// the match's scenario on `data` — its players on their nations, with the settings — and the
/// panel is gone; `None` until then, or without a panel.
pub fn update(world: &mut World, window: Vec2, data: &GameData) -> Option<Chosen> {
    let mut setup = world.remove_resource::<MatchSetup>()?;
    let playing = setup.picked.players(&setup.options);
    let layout = Layout::new(
        window,
        super::touch_first(world) || window.y < HEIGHT + 2.0 * MARGIN,
        playing,
    );
    let (at, size) = (layout.at, layout.size);
    place(world, setup.panel, at, size, true);
    place(
        world,
        setup.title,
        at + Vec2::new(0.0, 14.0),
        Vec2::new(size.x, 44.0),
        true,
    );
    let words = lang::text(world, "setup.title");
    set_text(world, setup.title, &words);
    let hovered = pointed_at;
    // Each button saying its value, and in the compact layout its name too.
    let say = |name: &str, value: &str| {
        if layout.compact {
            format!("{name}: {value}")
        } else {
            value.to_string()
        }
    };
    // The settings first.
    for (i, (setting, name, (b, text))) in setup.rows.clone().into_iter().enumerate() {
        let (name_at, (b_at, b_size)) = layout.cell(i);
        place(
            world,
            name,
            name_at.unwrap_or(Vec2::ZERO),
            Vec2::new(NAME, ROW),
            name_at.is_some(),
        );
        place(world, b, b_at, b_size, true);
        place(world, text, b_at, b_size, true);
        let changes = setup.picked.changes(setting, &setup.options);
        set_fill(
            world,
            b,
            if !changes {
                FIXED
            } else if hovered(world, b) {
                HOVER
            } else {
                BUTTON_FILL
            },
        );
        if changes && clicked(world, b) {
            setup.picked.next(setting, &setup.options);
            tracing::debug!(
                ?setting,
                value = setup.picked.shown(world, setting, &setup.options),
                "match setting changed"
            );
        }
        let named = lang::text(
            world,
            SETTINGS.iter().find(|s| s.0 == setting).map_or("", |s| s.1),
        );
        set_text(world, name, &named);
        set_text(
            world,
            text,
            &say(&named, &setup.picked.shown(world, setting, &setup.options)),
        );
    }
    // The players after them, as many as the map has.
    let players_title = layout.players_title();
    place(
        world,
        setup.players_title,
        players_title.unwrap_or(Vec2::ZERO),
        Vec2::new(NAME, ROW),
        players_title.is_some(),
    );
    let words = lang::text(world, "setup.players");
    set_text(world, setup.players_title, &words);
    let mut shown_nation = setup.picked.nations[0];
    for (i, (name, (b, text))) in setup.players.clone().into_iter().enumerate() {
        let here = i < playing;
        let (name_at, (b_at, b_size)) = layout.cell(SETTINGS.len() + i);
        let who = if i == 0 {
            lang::text(world, "player.you")
        } else {
            lang::text_with(world, "player.numbered", &[("n", &(i + 1).to_string())])
        };
        place(
            world,
            name,
            name_at.unwrap_or(Vec2::ZERO),
            Vec2::new(NAME, ROW),
            here && name_at.is_some(),
        );
        set_text(world, name, &who);
        place(world, b, b_at, b_size, here);
        place(world, text, b_at, b_size, here);
        let over = here && hovered(world, b);
        set_fill(world, b, if over { HOVER } else { BUTTON_FILL });
        if here && clicked(world, b) {
            setup.picked.nations[i] =
                (setup.picked.nations[i] + 1) % setup.options.nations.len().max(1);
        }
        if over {
            shown_nation = setup.picked.nations[i];
        }
        let nation = setup
            .options
            .nations
            .get(setup.picked.nations[i])
            .map_or(String::new(), |(id, name)| {
                lang::name(world, Kind::Nation, id, name)
            });
        set_text(world, text, &say(&who, &nation));
    }
    // The map picked, drawn small; made again only when the map, its size or its seed changes.
    if let Some((frame, picture)) = setup.preview {
        let shown = layout.preview();
        let (p_at, p_size) = shown.unwrap_or_default();
        place(
            world,
            frame,
            p_at - Vec2::splat(PREVIEW_FRAME),
            p_size + Vec2::splat(2.0 * PREVIEW_FRAME),
            shown.is_some(),
        );
        place(world, picture, p_at, p_size, shown.is_some());
        let map = setup.picked.map(&setup.options);
        if setup.previewed.as_ref() != Some(&map) {
            let scenario = map.scenario(data).ok();
            map_preview::show(world, data, scenario.as_ref());
            setup.previewed = Some(map);
        }
    }
    // What the nation does, as many lines as fit, a page at a time, the last line saying what a
    // tap on the sheet shows next.
    let (sheet_at, sheet_size) = layout.sheet();
    place(
        world,
        setup.sheet,
        sheet_at,
        sheet_size,
        sheet_size.y > 2.0 * LINE,
    );
    let nation = setup
        .options
        .nations
        .get(shown_nation)
        .map(|(id, _)| id.as_str());
    setup.backdrop.update(world, window, nation);
    // Inside the sheet's hairline.
    setup.art.update(
        world,
        sheet_at + Vec2::ONE,
        (sheet_size - Vec2::splat(2.0)).max(Vec2::ZERO),
        sheet_size.y > 2.0 * LINE,
        nation,
    );
    place(
        world,
        setup.about,
        sheet_at + Vec2::new(12.0, 10.0),
        (sheet_size - Vec2::new(24.0, 20.0)).max(Vec2::ZERO),
        sheet_size.y > 2.0 * LINE,
    );
    if setup.page.0 != shown_nation {
        setup.page = (shown_nation, 0);
    }
    let about = setup
        .options
        .nations
        .get(shown_nation)
        .map_or(String::new(), |(id, name)| {
            let lines = Some(((sheet_size.y - 20.0) / LINE).max(0.0) as usize);
            let things = describe::nation(world, data, id);
            let from = setup.page.1.min(things.len());
            let (mut text, next) = sheet_text(
                &lang::name(world, Kind::Nation, id, name),
                &things,
                ((sheet_size.x - 24.0) / LETTER) as usize,
                lines,
                from,
            );
            let turn = match next {
                Some(n) => Some((
                    lang::text_with(
                        world,
                        "setup.more",
                        &[("n", &(things.len() - n).to_string())],
                    ),
                    n,
                )),
                None if from > 0 => Some((lang::text(world, "setup.from_start"), 0)),
                None => None,
            };
            if let Some((words, to)) = turn {
                text.push('\n');
                text.push_str(&words);
                if clicked(world, setup.sheet) {
                    setup.page.1 = to;
                }
            }
            text
        });
    set_text(world, setup.about, &about);
    // Start, and why it did not — or, while the models are still downloading, how far they are.
    let (b, text) = setup.start;
    let (s_at, s_size) = layout.start();
    place(world, b, s_at, s_size, true);
    place(world, text, s_at, s_size, true);
    place(
        world,
        setup.error,
        layout.error(),
        Vec2::new(size.x, 24.0),
        true,
    );
    let coming = world
        .get_resource::<crate::view::PacksComing>()
        .filter(|c| c.waiting())
        .map(|c| c.fraction());
    let words = coming.map_or_else(
        || lang::text(world, "setup.start"),
        |f| {
            lang::text_with(
                world,
                "setup.loading",
                &[("percent", &format!("{:.0}", f * 100.0))],
            )
        },
    );
    set_text(world, text, &words);
    set_fill(
        world,
        b,
        if coming.is_none() && hovered(world, b) {
            HOVER
        } else {
            BUTTON_FILL
        },
    );
    let (back, back_text) = setup.back;
    let (back_at, back_size) = layout.back();
    place(world, back, back_at, back_size, true);
    place(world, back_text, back_at, back_size, true);
    set_fill(
        world,
        back,
        if hovered(world, back) {
            HOVER
        } else {
            BUTTON_FILL
        },
    );
    let words = lang::text(world, "menu.back");
    set_text(world, back_text, &words);
    if clicked(world, back) {
        tracing::debug!("back to the main menu from the match settings");
        close(world, setup);
        return Some(Chosen::Back);
    }
    if coming.is_some() || !clicked(world, b) || setup.options.nations.is_empty() {
        world.insert_resource(setup);
        return None;
    }
    let map = setup.picked.map(&setup.options);
    let nations: Vec<String> = setup.picked.nations[..playing]
        .iter()
        .map(|&i| setup.options.nations[i].0.clone())
        .collect();
    let settings = setup.picked.settings(&setup.options);
    let scenario = match map.scenario(data) {
        Ok(s) => s.with_nations(&nations).with_settings(settings),
        Err(e) => {
            tracing::warn!(?map, "the map could not be made: {e}");
            // (the error's own words are the log's; the player is told which kind it is)
            let why = lang::text(
                world,
                if matches!(e, crate::sim::mapgen::MapError::NoRoom(_)) {
                    "setup.why.no_room"
                } else {
                    "setup.why.data"
                },
            );
            let words = lang::text_with(world, "setup.no_map", &[("why", &why)]);
            set_text(world, setup.error, &words);
            world.insert_resource(setup);
            return None;
        }
    };
    tracing::info!(?map, ?nations, settings = ?scenario.settings, "match settings chosen");
    close(world, setup);
    Some(Chosen::Start(Box::new(scenario)))
}

/// Takes the panel off the screen.
fn close(world: &mut World, setup: MatchSetup) {
    setup.backdrop.despawn(world);
    setup.art.despawn(world);
    let mut nodes = vec![
        setup.panel,
        setup.title,
        setup.players_title,
        setup.sheet,
        setup.about,
        setup.error,
        setup.start.0,
        setup.start.1,
        setup.back.0,
        setup.back.1,
    ];
    for (_, name, (b, t)) in setup.rows {
        nodes.extend([name, b, t]);
    }
    for (name, (b, t)) in setup.players {
        nodes.extend([name, b, t]);
    }
    nodes.extend(
        setup
            .preview
            .map(|(frame, picture)| [frame, picture])
            .into_iter()
            .flatten(),
    );
    for e in nodes {
        world.despawn(e);
    }
}

/// What a nation does, on a sheet `letters` wide: its name, then each thing it does from the
/// `from`th, cut between words. With `lines`, only the things that fit in that many lines whole,
/// one of them left for the caller to say there is more (when they do not all fit, or `from` is
/// past the first): the text, and the first thing left out — unless none fit at all, a sheet too
/// short to turn.
fn sheet_text(
    name: &str,
    things: &[String],
    letters: usize,
    lines: Option<usize>,
    from: usize,
) -> (String, Option<usize>) {
    let mut out = vec![name.to_string(), String::new()];
    let wrapped: Vec<Vec<String>> = things
        .iter()
        .skip(from)
        .map(|t| super::command_grid::wrap(t, letters.max(1)))
        .collect();
    let all: usize = wrapped.iter().map(Vec::len).sum();
    let room = lines.map(|most| {
        if from > 0 || out.len() + all > most {
            most.saturating_sub(1)
        } else {
            most
        }
    });
    let mut next = None;
    for (i, lines) in wrapped.into_iter().enumerate() {
        if room.is_some_and(|most| out.len() + lines.len() > most) {
            next = (i > 0).then_some(from + i);
            break;
        }
        out.extend(lines);
    }
    (out.join("\n"), next)
}

/// A compact button's width, `columns` of them across a panel `wide`.
fn cell_width(wide: f32, columns: usize) -> f32 {
    ((wide - 2.0 * PAD - (columns - 1) as f32 * CELL_GAP) / columns as f32).max(0.0)
}

/// Where the panel's parts go, in a `window` of layout pixels.
#[derive(Clone, Copy, Debug)]
struct Layout {
    compact: bool,
    /// The compact layout's buttons to a row.
    columns: usize,
    at: Vec2,
    size: Vec2,
    /// How many players' buttons there are.
    playing: usize,
}

impl Layout {
    fn new(window: Vec2, compact: bool, playing: usize) -> Self {
        let most = if compact {
            window
        } else {
            Vec2::new(WIDTH, HEIGHT)
        };
        let size = most.min(window - Vec2::splat(2.0 * MARGIN)).max(Vec2::ZERO);
        let columns = if cell_width(size.x, COLUMNS_WIDE) >= CELL_LEAST {
            COLUMNS_WIDE
        } else {
            COLUMNS
        };
        Self {
            compact,
            columns,
            at: ((window - size) / 2.0).max(Vec2::ZERO),
            size,
            playing,
        }
    }

    /// The compact layout's button width.
    fn cell_width(&self) -> f32 {
        cell_width(self.size.x, self.columns)
    }

    /// The bottom of the compact layout's buttons.
    fn cells_bottom(&self) -> f32 {
        let rows = (SETTINGS.len() + self.playing).div_ceil(self.columns);
        self.at.y + CELLS_TOP + rows as f32 * (CELL_HEIGHT + CELL_GAP)
    }

    /// The `i`th button — the settings', then the players' — and where its name goes beside it
    /// (roomy only): `(name's top-left, (button's top-left, its size))`.
    fn cell(&self, i: usize) -> (Option<Vec2>, (Vec2, Vec2)) {
        if self.compact {
            let (column, row) = ((i % self.columns) as f32, (i / self.columns) as f32);
            let w = self.cell_width();
            let at = self.at
                + Vec2::new(
                    PAD + column * (w + CELL_GAP),
                    CELLS_TOP + row * (CELL_HEIGHT + CELL_GAP),
                );
            return (None, (at, Vec2::new(w, CELL_HEIGHT)));
        }
        // The players under the settings, below their heading.
        let below = if i < SETTINGS.len() {
            0.0
        } else {
            10.0 + ROW + GAP
        };
        let y = self.at.y + 72.0 + i as f32 * (ROW + GAP) + below;
        let left = self.at.x + PAD;
        (
            Some(Vec2::new(left, y)),
            (Vec2::new(left + NAME, y), Vec2::new(VALUE, ROW)),
        )
    }

    /// The players' heading's top-left (roomy only).
    fn players_title(&self) -> Option<Vec2> {
        (!self.compact).then(|| {
            Vec2::new(
                self.at.x + PAD,
                self.at.y + 72.0 + SETTINGS.len() as f32 * (ROW + GAP) + 10.0,
            )
        })
    }

    fn start(&self) -> (Vec2, Vec2) {
        if self.compact {
            let w = self.cell_width();
            return (
                self.at + self.size - Vec2::new(PAD + w, PAD + CELL_HEIGHT),
                Vec2::new(w, CELL_HEIGHT),
            );
        }
        (
            self.at + Vec2::new((self.size.x - START.x) / 2.0, self.size.y - START.y - PAD),
            START,
        )
    }

    /// Back: at the left of Start's row, or in the compact layout left of Start.
    fn back(&self) -> (Vec2, Vec2) {
        let (start, start_size) = self.start();
        if self.compact {
            return (
                Vec2::new(start.x - CELL_GAP - BACK_COMPACT, start.y),
                Vec2::new(BACK_COMPACT, start_size.y),
            );
        }
        (
            Vec2::new(self.at.x + PAD, start.y),
            Vec2::new(BACK, start_size.y),
        )
    }

    /// Why Start did not start: over Start, or in the compact layout under the buttons.
    fn error(&self) -> Vec2 {
        if self.compact {
            Vec2::new(self.at.x, self.cells_bottom())
        } else {
            Vec2::new(self.at.x, self.start().0.y - 30.0)
        }
    }

    /// The room the map's preview and the nation's sheet share: the column at the right, or in the
    /// compact layout the strip beside Start at the bottom.
    fn room(&self) -> (Vec2, Vec2) {
        let (at, size) = (self.at, self.size);
        if self.compact {
            let top = self.cells_bottom() + 28.0;
            let room_at = Vec2::new(at.x + PAD, top);
            return (
                room_at,
                Vec2::new(
                    self.back().0.x - CELL_GAP - room_at.x,
                    at.y + size.y - PAD - top,
                )
                .max(Vec2::ZERO),
            );
        }
        let room_at = Vec2::new(at.x + PAD + NAME + VALUE + PAD, at.y + 72.0);
        (
            room_at,
            Vec2::new(
                at.x + size.x - PAD - room_at.x,
                at.y + size.y - START.y - 2.0 * PAD - room_at.y,
            )
            .max(Vec2::ZERO),
        )
    }

    /// The map's preview, square: at the top of the right column, or in the compact layout at the
    /// left of the strip, as tall as it — none where the strip is too low for one to be read.
    fn preview(&self) -> Option<(Vec2, Vec2)> {
        let (at, size) = self.room();
        if self.compact {
            let side = size.y.min(size.x / 2.0);
            return (side >= PREVIEW_LEAST).then(|| (at, Vec2::splat(side)));
        }
        let side = size.x.min(PREVIEW_MOST).min(size.y / 2.0);
        (side > 0.0).then(|| {
            (
                at + Vec2::new((size.x - side) / 2.0, 0.0),
                Vec2::splat(side),
            )
        })
    }

    /// The nation's sheet: under the map's preview, or in the compact layout beside it.
    fn sheet(&self) -> (Vec2, Vec2) {
        let (at, size) = self.room();
        match (self.preview(), self.compact) {
            (Some((_, p)), true) => (
                at + Vec2::new(p.x + PREVIEW_GAP, 0.0),
                Vec2::new(size.x - p.x - PREVIEW_GAP, size.y).max(Vec2::ZERO),
            ),
            (Some((_, p)), false) => (
                at + Vec2::new(0.0, p.y + PREVIEW_GAP),
                Vec2::new(size.x, size.y - p.y - PREVIEW_GAP).max(Vec2::ZERO),
            ),
            (None, _) => (at, size),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A phone of 2400 × 1080 held sideways is laid out in 1164 × 524 (`hud::fit` at the touch
    /// screen's least scale): four buttons to a row, and under them a sheet of nine lines, three
    /// to a row's five. A screen of 4:3 keeps three, each wide enough.
    #[test]
    fn a_wide_phone_lays_four_to_a_row_and_the_sheet_gets_nine_lines() {
        let phone = Layout::new(Vec2::new(1164.0, 524.0), true, 2);
        assert_eq!(phone.columns, 4);
        let (sheet_at, sheet) = phone.sheet();
        assert_eq!(((sheet.y - 20.0) / LINE) as usize, 9, "{sheet}");
        // The map's preview at the strip's left, as tall as the sheet, the sheet beside it.
        let (preview_at, preview) = phone.preview().expect("a phone shows the map");
        assert_eq!(preview.y, sheet.y);
        assert!(
            preview_at.x + preview.x < sheet_at.x && sheet.x > 400.0,
            "{preview_at} {preview} {sheet_at} {sheet}"
        );
        // A desktop's: the preview at the top of the right column, the sheet under it.
        let desk = Layout::new(Vec2::new(1920.0, 1080.0), false, 2);
        let ((preview_at, preview), (sheet_at, sheet)) = (desk.preview().unwrap(), desk.sheet());
        assert_eq!(preview, Vec2::splat(PREVIEW_MOST));
        assert!(
            preview_at.y + preview.y < sheet_at.y && ((sheet.y - 20.0) / LINE) as usize >= 12,
            "{preview_at} {preview} {sheet_at} {sheet}"
        );
        let tablet = Layout::new(Vec2::new(1024.0, 768.0), true, 2);
        assert_eq!(tablet.columns, 3);
        assert!(tablet.cell_width() >= CELL_LEAST, "{}", tablet.cell_width());
    }

    #[test]
    fn a_nation_on_a_short_sheet_shows_the_things_that_fit_whole_a_page_at_a_time() {
        let things = [
            "Siege, gunpowder and strong infantry.".to_string(),
            "Extra at the start: 50 gold".to_string(),
            "Own soldier: Janissary, from the Castle".to_string(),
        ];
        assert_eq!(
            sheet_text("Ottomans", &things, 80, None, 0),
            (
                things
                    .iter()
                    .fold("Ottomans\n".to_string(), |s, t| s + "\n" + t),
                None
            )
        );
        // Wide enough, a sheet of five holds them all, and no line is kept for turning it.
        assert_eq!(sheet_text("Ottomans", &things, 80, Some(5), 0).1, None);
        // Narrow, the first and third take two lines each: the first page holds the first, a line
        // kept to say there is more; the second the rest, a line kept to say it goes round.
        assert_eq!(
            sheet_text("Ottomans", &things, 30, Some(5), 0),
            (
                "Ottomans\n\nSiege, gunpowder and strong\ninfantry.".to_string(),
                Some(1)
            )
        );
        assert_eq!(
            sheet_text("Ottomans", &things, 30, Some(6), 1),
            (
                "Ottomans\n\nExtra at the start: 50 gold\nOwn soldier: Janissary, from\nthe Castle"
                    .to_string(),
                None
            )
        );
        // A sheet too short for a single thing is not turned.
        assert_eq!(sheet_text("Ottomans", &things, 30, Some(3), 0).1, None);
    }

    fn options() -> (GameData, Options) {
        let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        let options = Options::of(&data, false);
        (data, options)
    }

    #[test]
    fn a_phone_or_a_browser_offers_no_population_cap_above_its_own() {
        let (data, desktop) = options();
        let mobile = Options::of(&data, true);
        let most = data.rules.settings.mobile_pop_cap;
        assert!(
            desktop.pop_caps.iter().any(|&c| c > most),
            "the desktop offers more: {:?}",
            desktop.pop_caps
        );
        assert!(
            mobile.pop_caps.contains(&most) && mobile.pop_caps.iter().all(|&c| c <= most),
            "{:?}",
            mobile.pop_caps
        );
    }

    #[test]
    fn every_template_at_every_size_and_every_test_map_is_offered_and_off_ends_the_targets() {
        let (data, options) = options();
        assert_eq!(
            options.maps.len(),
            data.maps.templates.len() + TEST_MAPS.len()
        );
        assert_eq!(options.sizes.len(), data.maps.sizes.len());
        assert!(
            options
                .fits
                .iter()
                .all(|f| f.len() == options.sizes.len() && f.iter().any(|on| *on)),
            "every map at a size at least"
        );
        let industrial = data.rules.settings.industrial.target;
        for on in [false, true] {
            let targets = options.targets(on);
            assert_eq!(targets.last(), Some(&None));
            assert!(
                targets.windows(2).all(|w| w[1].is_none() || w[0] < w[1]),
                "in order: {targets:?}"
            );
            assert_eq!(
                targets.contains(&Some(industrial)),
                on || data.rules.settings.targets.contains(&industrial)
            );
            assert_eq!(options.ages(on).contains(&Age::Industrial), on);
        }
    }

    #[test]
    fn a_click_moves_a_setting_on_and_round_again() {
        let (data, options) = options();
        let mut picked = Picked {
            map: 0,
            size: 0,
            seed: 7,
            industrial: false,
            target: Some(6000),
            wonder: true,
            age: Age::Tribal,
            pop_cap: 0,
            nations: [0; MOST_PLAYERS],
            difficulty: options.default_difficulty,
        };
        for _ in 0..options.targets(false).len() {
            picked.next(Setting::Target, &options);
        }
        assert_eq!(picked.target, Some(6000), "round again");
        picked.target = None;
        assert_eq!(
            picked.shown(&World::new(), Setting::Target, &options),
            "Off"
        );
        assert_eq!(picked.settings(&options).target, None);
        picked.next(Setting::Seed, &options);
        assert_ne!(picked.seed, 7);
        assert!(picked.seed < 100_000);
        // A test map: its size and seed are its own.
        picked.map = options
            .maps
            .iter()
            .position(|m| m.0 == MapKind::Test("river"))
            .unwrap();
        assert!(
            !picked.changes(Setting::Seed, &options) && !picked.changes(Setting::Size, &options)
        );
        assert_eq!(picked.map(&options), MapChoice::Test("river".into()));
        assert!(picked.map(&options).scenario(&data).is_ok());
        // The river template has no map for four for themselves: passed over, and left for its
        // first size when it is picked at four.
        let river = options
            .maps
            .iter()
            .position(|m| m.0 == MapKind::Template("river".into()))
            .unwrap();
        let four = options.sizes.iter().position(|s| s.0 == "4").unwrap();
        (picked.map, picked.size) = (river - 1, four);
        picked.next(Setting::Map, &options);
        assert_eq!(picked.map, river);
        assert!(
            data.maps.makes("river", &options.sizes[picked.size].0),
            "{}",
            options.sizes[picked.size].0
        );
        for _ in 0..options.sizes.len() * 2 {
            picked.next(Setting::Size, &options);
            assert_ne!(picked.size, four);
            assert!(picked.map(&options).scenario(&data).is_ok());
        }
    }

    #[test]
    fn the_difficulty_goes_round_the_four_levels_from_medium_and_says_a_gathering_advantage() {
        let (_, options) = options();
        let mut picked = Picked {
            map: 0,
            size: 0,
            seed: 7,
            industrial: false,
            target: None,
            wonder: true,
            age: Age::Tribal,
            pop_cap: 0,
            nations: [0; MOST_PLAYERS],
            difficulty: options.default_difficulty,
        };
        let mut seen = Vec::new();
        for _ in 0..options.difficulties.len() {
            seen.push((
                picked.shown(&World::new(), Setting::Difficulty, &options),
                picked.settings(&options).difficulty,
            ));
            picked.next(Setting::Difficulty, &options);
        }
        let some = |s: &str| Some(s.to_string());
        assert_eq!(
            seen,
            [
                ("Medium".to_string(), some("medium")),
                ("Hard".to_string(), some("hard")),
                ("Sultan (gathers ×1.2)".to_string(), some("sultan")),
                ("Easy (gathers ×0.8)".to_string(), some("easy")),
            ]
        );
        assert_eq!(picked.difficulty, options.default_difficulty, "round again");
    }

    #[test]
    fn the_industrial_age_brings_its_target_and_takes_its_start_away_when_turned_off() {
        let (data, options) = options();
        let defaults = MatchSettings::of(&data);
        let mut picked = Picked {
            map: 0,
            size: 0,
            seed: 7,
            industrial: defaults.industrial,
            target: defaults.target,
            wonder: true,
            age: Age::Tribal,
            pop_cap: 0,
            nations: [0; MOST_PLAYERS],
            difficulty: options.default_difficulty,
        };
        assert!(picked.industrial, "on unless turned off (section 3)");
        assert_eq!(
            picked.shown(&World::new(), Setting::Target, &options),
            "8,000",
            "its default target (section 8)"
        );
        let mut turkish = World::new();
        turkish.insert_resource(lang::locale("tr"));
        assert_eq!(picked.shown(&turkish, Setting::Target, &options), "8.000");
        // Starting in it, then turning it off: the start goes back an age, the target to 6,000.
        while picked.age != Age::Industrial {
            picked.next(Setting::Age, &options);
        }
        picked.next(Setting::Industrial, &options);
        assert_eq!(
            (picked.industrial, picked.age, picked.target),
            (false, Age::Sovereignty, Some(data.rules.sovereignty.target))
        );
        assert_eq!(
            picked.shown(&World::new(), Setting::Industrial, &options),
            "Off"
        );
        let settings = picked.settings(&options);
        assert_eq!(settings.check(&data), Ok(()));
        // Off, no start age reaches it and no target is 8,000.
        for _ in 0..8 {
            picked.next(Setting::Age, &options);
            picked.next(Setting::Target, &options);
            assert_ne!(picked.age, Age::Industrial);
            assert_ne!(picked.target, Some(8000));
        }
        picked.next(Setting::Industrial, &options);
        assert_eq!(picked.target, Some(8000));
    }
}
