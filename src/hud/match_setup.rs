//! The match settings, before a match (design document, section 8, "Maç ayarları"): the map — a
//! template of `data/maps.ron` at a size from a seed, or a test map —, the sovereignty target or
//! none, whether a wonder wins, the age everyone starts in, the population cap, and every player's
//! nation. Each is a button showing its value; a click moves it on to the next. What a nation does
//! is on parchment at the right: the player's, or that of the player whose button is under the
//! pointer. Start makes the map and the match; a map that cannot be made is said on the panel.
//! Until a lobby exists (phase 7) this is the whole of it.
//!
//! Two layouts ([`Layout`]): roomy, each button beside its name; and compact, for a touch screen or
//! a window too low for the roomy one — buttons a finger can press (48 dp), three to a row, each
//! saying its own name, with the nation's first lines and Start along the bottom.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{button, clicked, describe, ink_label, label, panel, parchment, place, pointed_at, set_fill, set_text, Button, Fittings, INK};
use crate::data::{Age, GameData};
use crate::sim::settings::MatchSettings;
use crate::sim::{MapChoice, Scenario};

/// The panel's size at most; it shrinks to the window, leaving [`MARGIN`] round it.
const WIDTH: f32 = 820.0;
const HEIGHT: f32 = 640.0;
const MARGIN: f32 = 8.0;
const PAD: f32 = 24.0;
/// A setting's row: its name's width, its button's, the height, the gap under it.
const NAME: f32 = 190.0;
const VALUE: f32 = 230.0;
const ROW: f32 = 32.0;
const GAP: f32 = 6.0;
const START: Vec2 = Vec2::new(200.0, 48.0);
/// The compact layout: buttons to a row, their height (48 dp at the touch screen's least scale),
/// the gap between them, and where their first row starts below the panel's top.
const COLUMNS: usize = 3;
const CELL_HEIGHT: f32 = 64.0;
const CELL_GAP: f32 = 8.0;
const CELLS_TOP: f32 = 64.0;
/// The ink's line on the parchment, about: how many of the nation's lines the compact sheet holds.
const LINE: f32 = 19.0;
const HOVER: Vec4 = Vec4::new(0.0742, 0.0467, 0.0242, 1.0);
/// A button that cannot change (a test map's size and seed).
const FIXED: Vec4 = Vec4::new(0.0, 0.0, 0.0, 0.25);
/// How wide a letter of the 16 px face is, about: how many fit across the parchment.
const LETTER: f32 = 6.6;
/// The test maps offered, by their names in `Scenario::MAPS`, and what the player reads.
const TEST_MAPS: [(&str, &str); 3] = [("duel", "Duel (test map)"), ("coast", "Coast (test map)"), ("river", "River (test map)")];

/// The settings, in the order they are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Map,
    Size,
    Seed,
    Target,
    Wonder,
    Age,
    PopCap,
}

const SETTINGS: [(Setting, &str); 7] = [
    (Setting::Map, "Map"),
    (Setting::Size, "Size"),
    (Setting::Seed, "Seed"),
    (Setting::Target, "Sovereignty target"),
    (Setting::Wonder, "Wonder victory"),
    (Setting::Age, "Starting age"),
    (Setting::PopCap, "Population cap"),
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
    /// Into [`Options::targets`], whose last is off.
    target: usize,
    wonder: bool,
    /// Into [`Options::ages`].
    age: usize,
    /// Into [`Options::pop_caps`].
    pop_cap: usize,
    /// Each player's nation, into [`Options::nations`].
    nations: [usize; MOST_PLAYERS],
}

/// What each setting offers, read from the data.
struct Options {
    /// A template's id and name, or a test map's.
    maps: Vec<(MapKind, String)>,
    /// A size's id and how many play it.
    sizes: Vec<(String, usize)>,
    /// The targets, then `None` (off).
    targets: Vec<Option<u32>>,
    ages: Vec<Age>,
    pop_caps: Vec<u32>,
    /// A nation's id, name, and what it does, a line to a thing.
    nations: Vec<(String, String, Vec<String>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum MapKind {
    Template(String),
    Test(&'static str),
}

/// The settings panel (a resource while it is shown).
pub struct MatchSetup {
    panel: Entity,
    fittings: Fittings,
    title: Entity,
    /// Per setting: its name and its button.
    rows: Vec<(Setting, Entity, Button)>,
    players_title: Entity,
    /// Per player that may play: its name and its button.
    players: Vec<(Entity, Button)>,
    sheet: Entity,
    about: Entity,
    error: Entity,
    start: Button,
    options: Options,
    picked: Picked,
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
        self.picked.nations.get(i).and_then(|&n| self.options.nations.get(n)).map(|n| n.0.as_str())
    }

    /// `setting`'s value as its button shows it.
    pub fn shown(&self, setting: Setting) -> String {
        self.picked.shown(setting, &self.options)
    }

    /// The Start button.
    pub fn start(&self) -> Entity {
        self.start.0
    }
}


/// Shows the panel over the empty world, on `data`'s choices, the map first picked as `map` says
/// and every other setting as the rules have it.
pub fn spawn(world: &mut World, fonts: super::Fonts, data: &GameData, map: &MapChoice) {
    let options = Options::of(data, MOBILE);
    let defaults = MatchSettings::of(data);
    let default_cap = if MOBILE { defaults.pop_cap.min(data.rules.settings.mobile_pop_cap) } else { defaults.pop_cap };
    let index = |kind: &MapKind| options.maps.iter().position(|(k, _)| k == kind).unwrap_or(0);
    let (map_at, size_at, seed) = match map {
        MapChoice::Test(name) => (index(&MapKind::Test(TEST_MAPS.iter().find(|t| t.0 == name).map_or("duel", |t| t.0))), 0, 1),
        MapChoice::Made { template, size, seed } => (index(&MapKind::Template(template.clone())), options.sizes.iter().position(|s| &s.0 == size).unwrap_or(0), *seed),
    };
    // The player on the nation every test plays, the others on the ones after it.
    let first = options.nations.iter().position(|n| n.0 == Scenario::NATION).unwrap_or(0);
    let n = options.nations.len().max(1);
    let picked = Picked {
        map: map_at,
        size: size_at,
        seed,
        target: options.targets.iter().position(|t| *t == defaults.target).unwrap_or(0),
        wonder: defaults.wonder_victory,
        age: 0,
        pop_cap: options.pop_caps.iter().position(|c| *c == default_cap).unwrap_or(0),
        nations: std::array::from_fn(|i| (first + i) % n),
    };
    let panel = panel(world, 3.0);
    let title = label(world, fonts.heading, 32.0, TextAnchor::Center);
    set_text(world, title, "Match settings");
    let rows = SETTINGS
        .iter()
        .map(|&(setting, name)| {
            let l = label(world, fonts.body, 17.0, TextAnchor::CenterLeft);
            set_text(world, l, name);
            (setting, l, button(world, fonts.body, 17.0))
        })
        .collect();
    let players_title = label(world, fonts.heading, 21.0, TextAnchor::CenterLeft);
    set_text(world, players_title, "Players");
    let players = (0..MOST_PLAYERS).map(|_| (label(world, fonts.body, 17.0, TextAnchor::CenterLeft), button(world, fonts.body, 17.0))).collect();
    let sheet = parchment(world);
    let about = ink_label(world, fonts.body, 16.0, TextAnchor::TopLeft);
    let error = label(world, fonts.body, 16.0, TextAnchor::Center);
    let start = button(world, fonts.heading, 22.0);
    set_text(world, start.1, "Start");
    let fittings = Fittings::spawn(world, false);
    tracing::info!(maps = options.maps.len(), nations = options.nations.len(), "match settings shown");
    world.insert_resource(MatchSetup { panel, fittings, title, rows, players_title, players, sheet, about, error, start, options, picked });
}

impl Options {
    /// What the settings offer on `data`; on a phone or in a browser (`mobile`), no population cap
    /// above the data's `mobile_pop_cap`.
    fn of(data: &GameData, mobile: bool) -> Self {
        let maps = data
            .maps
            .templates
            .iter()
            .map(|(id, t)| (MapKind::Template(id.clone()), t.name.clone()))
            .chain(TEST_MAPS.iter().map(|(id, name)| (MapKind::Test(id), (*name).to_string())))
            .collect();
        let sizes = data.maps.sizes.iter().map(|(id, s)| (id.clone(), s.players as usize)).collect();
        let targets = data.rules.settings.targets.iter().copied().map(Some).chain(std::iter::once(None)).collect();
        let settings = &data.rules.settings;
        let pop_caps = settings.pop_caps.iter().copied().filter(|&c| !mobile || c <= settings.mobile_pop_cap).collect();
        let nations = data
            .nations
            .values()
            .map(|n| (n.id.clone(), n.name.clone(), describe::nation(data, &n.id)))
            .collect();
        Self { maps, sizes, targets, ages: MatchSettings::ages(data), pop_caps, nations }
    }
}

impl Picked {
    /// The map picked, made or named.
    fn map(&self, options: &Options) -> MapChoice {
        match &options.maps[self.map].0 {
            MapKind::Template(id) => MapChoice::Made { template: id.clone(), size: options.sizes[self.size].0.clone(), seed: self.seed },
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
            target: options.targets[self.target],
            wonder_victory: self.wonder,
            start_age: options.ages[self.age],
            pop_cap: options.pop_caps[self.pop_cap],
            // Computer players play the others (`app` names them), at the default difficulty.
            raids: false,
            computers: Vec::new(),
            difficulty: None,
        }
    }

    /// `setting`'s value as the button shows it.
    fn shown(&self, setting: Setting, options: &Options) -> String {
        let test = matches!(options.maps[self.map].0, MapKind::Test(_));
        match setting {
            Setting::Map => options.maps[self.map].1.clone(),
            Setting::Size if test => "1 v 1".to_string(),
            Setting::Size => match options.sizes[self.size].0.as_str() {
                "4" => "4 players".to_string(),
                id => id.replace('v', " v "),
            },
            Setting::Seed if test => "—".to_string(),
            Setting::Seed => self.seed.to_string(),
            Setting::Target => options.targets[self.target].map_or("Off".to_string(), thousands),
            Setting::Wonder => if self.wonder { "On" } else { "Off" }.to_string(),
            Setting::Age => super::notice::age_name(options.ages[self.age]),
            Setting::PopCap => options.pop_caps[self.pop_cap].to_string(),
        }
    }

    /// Whether `setting` can change on the map picked: a test map has its own size and no seed.
    fn changes(&self, setting: Setting, options: &Options) -> bool {
        !(matches!(setting, Setting::Size | Setting::Seed) && matches!(options.maps[self.map].0, MapKind::Test(_)))
    }

    /// Moves `setting` on to its next value.
    fn next(&mut self, setting: Setting, options: &Options) {
        let on = |i: usize, n: usize| (i + 1) % n.max(1);
        match setting {
            Setting::Map => self.map = on(self.map, options.maps.len()),
            Setting::Size => self.size = on(self.size, options.sizes.len()),
            Setting::Seed => self.seed = reroll(self.seed),
            Setting::Target => self.target = on(self.target, options.targets.len()),
            Setting::Wonder => self.wonder = !self.wonder,
            Setting::Age => self.age = on(self.age, options.ages.len()),
            Setting::PopCap => self.pop_cap = on(self.pop_cap, options.pop_caps.len()),
        }
    }
}

/// `6000` as `6,000`.
fn thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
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
pub fn update(world: &mut World, window: Vec2, data: &GameData) -> Option<Scenario> {
    let mut setup = world.remove_resource::<MatchSetup>()?;
    let playing = setup.picked.players(&setup.options);
    let layout = Layout::new(window, super::touch_first(world) || window.y < HEIGHT + 2.0 * MARGIN, playing);
    let (at, size) = (layout.at, layout.size);
    place(world, setup.panel, at, size, true);
    setup.fittings.place(world, at, size, true);
    place(world, setup.title, at + Vec2::new(0.0, 14.0), Vec2::new(size.x, 44.0), true);
    let hovered = pointed_at;
    // Each button saying its value, and in the compact layout its name too.
    let say = |name: &str, value: &str| if layout.compact { format!("{name}: {value}") } else { value.to_string() };
    // The settings first.
    for (i, (setting, name, (b, text))) in setup.rows.clone().into_iter().enumerate() {
        let (name_at, (b_at, b_size)) = layout.cell(i);
        place(world, name, name_at.unwrap_or(Vec2::ZERO), Vec2::new(NAME, ROW), name_at.is_some());
        place(world, b, b_at, b_size, true);
        place(world, text, b_at, b_size, true);
        let changes = setup.picked.changes(setting, &setup.options);
        set_fill(world, b, if !changes { FIXED } else if hovered(world, b) { HOVER } else { INK });
        if changes && clicked(world, b) {
            setup.picked.next(setting, &setup.options);
            tracing::debug!(?setting, value = setup.picked.shown(setting, &setup.options), "match setting changed");
        }
        let named = SETTINGS.iter().find(|s| s.0 == setting).map_or("", |s| s.1);
        set_text(world, text, &say(named, &setup.picked.shown(setting, &setup.options)));
    }
    // The players after them, as many as the map has.
    let players_title = layout.players_title();
    place(world, setup.players_title, players_title.unwrap_or(Vec2::ZERO), Vec2::new(NAME, ROW), players_title.is_some());
    let mut shown_nation = setup.picked.nations[0];
    for (i, (name, (b, text))) in setup.players.clone().into_iter().enumerate() {
        let here = i < playing;
        let (name_at, (b_at, b_size)) = layout.cell(SETTINGS.len() + i);
        let who = if i == 0 { "You".to_string() } else { format!("Player {}", i + 1) };
        place(world, name, name_at.unwrap_or(Vec2::ZERO), Vec2::new(NAME, ROW), here && name_at.is_some());
        set_text(world, name, &who);
        place(world, b, b_at, b_size, here);
        place(world, text, b_at, b_size, here);
        let over = here && hovered(world, b);
        set_fill(world, b, if over { HOVER } else { INK });
        if here && clicked(world, b) {
            setup.picked.nations[i] = (setup.picked.nations[i] + 1) % setup.options.nations.len().max(1);
        }
        if over {
            shown_nation = setup.picked.nations[i];
        }
        set_text(world, text, &say(&who, setup.options.nations.get(setup.picked.nations[i]).map_or("", |n| n.1.as_str())));
    }
    // What the nation does: all of it, or in the compact layout as many lines as fit.
    let (sheet_at, sheet_size) = layout.sheet();
    place(world, setup.sheet, sheet_at, sheet_size, sheet_size.y > 2.0 * LINE);
    place(world, setup.about, sheet_at + Vec2::new(12.0, 10.0), (sheet_size - Vec2::new(24.0, 20.0)).max(Vec2::ZERO), sheet_size.y > 2.0 * LINE);
    let about = setup.options.nations.get(shown_nation).map_or(String::new(), |(_, name, things)| {
        let lines = layout.compact.then(|| ((sheet_size.y - 20.0) / LINE).max(0.0) as usize);
        sheet_text(name, things, ((sheet_size.x - 24.0) / LETTER) as usize, lines)
    });
    set_text(world, setup.about, &about);
    // Start, and why it did not — or, while the models are still downloading, how far they are.
    let (b, text) = setup.start;
    let (s_at, s_size) = layout.start();
    place(world, b, s_at, s_size, true);
    place(world, text, s_at, s_size, true);
    place(world, setup.error, layout.error(), Vec2::new(size.x, 24.0), true);
    let coming = world.get_resource::<crate::view::PacksComing>().filter(|c| c.waiting()).map(|c| c.fraction());
    set_text(world, text, &coming.map_or_else(|| "Start".to_string(), |f| format!("Loading… {:.0}%", f * 100.0)));
    set_fill(world, b, if coming.is_none() && hovered(world, b) { HOVER } else { INK });
    if coming.is_some() || !clicked(world, b) || setup.options.nations.is_empty() {
        world.insert_resource(setup);
        return None;
    }
    let map = setup.picked.map(&setup.options);
    let nations: Vec<String> = setup.picked.nations[..playing].iter().map(|&i| setup.options.nations[i].0.clone()).collect();
    let settings = setup.picked.settings(&setup.options);
    let scenario = match map.scenario(data) {
        Ok(s) => s.with_nations(&nations).with_settings(settings),
        Err(e) => {
            tracing::warn!(?map, "the map could not be made: {e}");
            set_text(world, setup.error, &format!("This map could not be made: {e}. Try another seed."));
            world.insert_resource(setup);
            return None;
        }
    };
    tracing::info!(?map, ?nations, settings = ?scenario.settings, "match settings chosen");
    let mut nodes = vec![setup.panel, setup.title, setup.players_title, setup.sheet, setup.about, setup.error, b, text];
    nodes.extend(setup.fittings.0);
    for (_, name, (b, t)) in setup.rows {
        nodes.extend([name, b, t]);
    }
    for (name, (b, t)) in setup.players {
        nodes.extend([name, b, t]);
    }
    for e in nodes {
        world.despawn(e);
    }
    Some(scenario)
}

/// What a nation does, on parchment `letters` wide: its name, then each thing it does, cut between
/// words. With `lines`, only the things that fit in that many lines whole.
fn sheet_text(name: &str, things: &[String], letters: usize, lines: Option<usize>) -> String {
    let mut out = vec![name.to_string(), String::new()];
    for thing in things {
        let wrapped = super::command_grid::wrap(thing, letters.max(1));
        if lines.is_some_and(|most| out.len() + wrapped.len() > most) {
            break;
        }
        out.extend(wrapped);
    }
    out.join("\n")
}

/// Where the panel's parts go, in a `window` of layout pixels.
#[derive(Clone, Copy, Debug)]
struct Layout {
    compact: bool,
    at: Vec2,
    size: Vec2,
    /// How many players' buttons there are.
    playing: usize,
}

impl Layout {
    fn new(window: Vec2, compact: bool, playing: usize) -> Self {
        let most = if compact { window } else { Vec2::new(WIDTH, HEIGHT) };
        let size = most.min(window - Vec2::splat(2.0 * MARGIN)).max(Vec2::ZERO);
        Self { compact, at: ((window - size) / 2.0).max(Vec2::ZERO), size, playing }
    }

    /// The compact layout's button width.
    fn cell_width(&self) -> f32 {
        ((self.size.x - 2.0 * PAD - (COLUMNS - 1) as f32 * CELL_GAP) / COLUMNS as f32).max(0.0)
    }

    /// The bottom of the compact layout's buttons.
    fn cells_bottom(&self) -> f32 {
        let rows = (SETTINGS.len() + self.playing).div_ceil(COLUMNS);
        self.at.y + CELLS_TOP + rows as f32 * (CELL_HEIGHT + CELL_GAP)
    }

    /// The `i`th button — the settings', then the players' — and where its name goes beside it
    /// (roomy only): `(name's top-left, (button's top-left, its size))`.
    fn cell(&self, i: usize) -> (Option<Vec2>, (Vec2, Vec2)) {
        if self.compact {
            let (column, row) = ((i % COLUMNS) as f32, (i / COLUMNS) as f32);
            let w = self.cell_width();
            let at = self.at + Vec2::new(PAD + column * (w + CELL_GAP), CELLS_TOP + row * (CELL_HEIGHT + CELL_GAP));
            return (None, (at, Vec2::new(w, CELL_HEIGHT)));
        }
        // The players under the settings, below their heading.
        let below = if i < SETTINGS.len() { 0.0 } else { 10.0 + ROW + GAP };
        let y = self.at.y + 72.0 + i as f32 * (ROW + GAP) + below;
        let left = self.at.x + PAD;
        (Some(Vec2::new(left, y)), (Vec2::new(left + NAME, y), Vec2::new(VALUE, ROW)))
    }

    /// The players' heading's top-left (roomy only).
    fn players_title(&self) -> Option<Vec2> {
        (!self.compact).then(|| Vec2::new(self.at.x + PAD, self.at.y + 72.0 + SETTINGS.len() as f32 * (ROW + GAP) + 10.0))
    }

    fn start(&self) -> (Vec2, Vec2) {
        if self.compact {
            let w = self.cell_width();
            return (self.at + self.size - Vec2::new(PAD + w, PAD + CELL_HEIGHT), Vec2::new(w, CELL_HEIGHT));
        }
        (self.at + Vec2::new((self.size.x - START.x) / 2.0, self.size.y - START.y - PAD), START)
    }

    /// Why Start did not start: over Start, or in the compact layout under the buttons.
    fn error(&self) -> Vec2 {
        if self.compact { Vec2::new(self.at.x, self.cells_bottom()) } else { Vec2::new(self.at.x, self.start().0.y - 30.0) }
    }

    /// The nation's parchment: at the right, or in the compact layout beside Start at the bottom.
    fn sheet(&self) -> (Vec2, Vec2) {
        let (at, size) = (self.at, self.size);
        if self.compact {
            let top = self.cells_bottom() + 28.0;
            let sheet_at = Vec2::new(at.x + PAD, top);
            return (sheet_at, Vec2::new(self.start().0.x - CELL_GAP - sheet_at.x, at.y + size.y - PAD - top).max(Vec2::ZERO));
        }
        let sheet_at = Vec2::new(at.x + PAD + NAME + VALUE + PAD, at.y + 72.0);
        (sheet_at, Vec2::new(at.x + size.x - PAD - sheet_at.x, at.y + size.y - START.y - 2.0 * PAD - sheet_at.y).max(Vec2::ZERO))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nation_on_a_short_sheet_shows_only_the_things_that_fit_whole() {
        let things = ["Siege, gunpowder and strong infantry.".to_string(), "Extra at the start: 50 gold".to_string(), "Own soldier: Janissary, from the Castle".to_string()];
        assert_eq!(sheet_text("Ottomans", &things, 80, None).lines().count(), 5);
        // Narrow: the third thing takes two lines, which a sheet of five has not got.
        assert_eq!(sheet_text("Ottomans", &things, 30, Some(5)), "Ottomans\n\nSiege, gunpowder and strong\ninfantry.\nExtra at the start: 50 gold");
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
        assert!(desktop.pop_caps.iter().any(|&c| c > most), "the desktop offers more: {:?}", desktop.pop_caps);
        assert!(mobile.pop_caps.contains(&most) && mobile.pop_caps.iter().all(|&c| c <= most), "{:?}", mobile.pop_caps);
    }

    #[test]
    fn every_template_at_every_size_and_every_test_map_is_offered_and_off_ends_the_targets() {
        let (data, options) = options();
        assert_eq!(options.maps.len(), data.maps.templates.len() + TEST_MAPS.len());
        assert_eq!(options.sizes.len(), data.maps.sizes.len());
        assert_eq!(options.targets.last(), Some(&None));
        assert_eq!(options.targets.len(), data.rules.settings.targets.len() + 1);
    }

    #[test]
    fn a_click_moves_a_setting_on_and_round_again() {
        let (data, options) = options();
        let mut picked = Picked { map: 0, size: 0, seed: 7, target: 0, wonder: true, age: 0, pop_cap: 0, nations: [0; MOST_PLAYERS] };
        for _ in 0..options.targets.len() {
            picked.next(Setting::Target, &options);
        }
        assert_eq!(picked.target, 0, "round again");
        picked.target = options.targets.len() - 1;
        assert_eq!(picked.shown(Setting::Target, &options), "Off");
        assert_eq!(picked.settings(&options).target, None);
        picked.next(Setting::Seed, &options);
        assert_ne!(picked.seed, 7);
        assert!(picked.seed < 100_000);
        // A test map: its size and seed are its own.
        picked.map = options.maps.iter().position(|m| m.0 == MapKind::Test("river")).unwrap();
        assert!(!picked.changes(Setting::Seed, &options) && !picked.changes(Setting::Size, &options));
        assert_eq!(picked.map(&options), MapChoice::Test("river".into()));
        assert!(picked.map(&options).scenario(&data).is_ok());
    }

    #[test]
    fn numbers_read_with_thousands_marked() {
        assert_eq!(thousands(6000), "6,000");
        assert_eq!(thousands(150), "150");
        assert_eq!(thousands(12_000), "12,000");
    }
}
