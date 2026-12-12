//! Glue between the engine's loop and the game's layers. The same [`frame`] runs in the window and
//! in the headless test, so the test exercises what the player runs.
//!
//! Every match is recorded as its commands ([`sim::replay`]); a window on the desktop keeps the
//! recording when the match ends ([`replays`]), and a kept replay is watched again ([`watch_replay`])
//! at the pace the HUD sets ([`view::Pace`]). A match played stops at its pause, and under the
//! settings menu ([`match_rate`]): the engine's clock with it, so nothing on the screen moves on.
//!
//! A window opens on the main menu ([`open_menu`]); from it the match settings, a match, and at
//! its end back to the menu, the match taken off the world ([`session`]) — or a kept replay, the
//! same way.

pub mod replays;
mod session;

use std::path::Path;

use gizmo::app::hot_data::{poll_resource, HotData, Reload};
use gizmo::core::input::Input;
use gizmo::prelude::*;
use gizmo::simple::{sync_transforms, SimpleAppExt, SimpleSceneState};
use gizmo::ui::UiPlugin;

use crate::data::{DataError, GameData};
use crate::sim::{self, MapChoice, Scenario, SetupError};
use crate::view::{self, camera::RtsCamera, Viewer};
use crate::{control, hud};

/// Why a match could not start.
#[derive(Debug)]
pub enum StartError {
    Data(DataError),
    Setup(SetupError),
    Watch(sim::replay::WatchError),
    /// The data's tutorial cannot be played: why.
    Tutorial(String),
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StartError::Data(e) => write!(f, "game data: {e}"),
            StartError::Setup(e) => write!(f, "match setup: {e}"),
            StartError::Watch(e) => e.fmt(f),
            StartError::Tutorial(why) => write!(f, "tutorial: {why}"),
        }
    }
}

impl std::error::Error for StartError {}

impl From<DataError> for StartError {
    fn from(e: DataError) -> Self {
        StartError::Data(e)
    }
}

impl From<SetupError> for StartError {
    fn from(e: SetupError) -> Self {
        StartError::Setup(e)
    }
}

/// The game data, reloaded when its files change (a resource). While the game runs, a saved
/// balance file takes effect between two steps; a refused one leaves the last good data and its
/// message on screen. A development tool: see [`sim::replace_data`].
pub type DataFiles = HotData<GameData>;

/// Loads the repository's `data/` (or `SOVEREIGNTY_DATA`), watching its files.
pub fn load_data() -> Result<DataFiles, DataError> {
    load_data_from(&crate::data::default_dir())
}

/// Loads `dir`, watching its files, and logs what was read.
pub fn load_data_from(dir: &Path) -> Result<DataFiles, DataError> {
    load_data_changed(dir, |_| {})
}

/// Loads `dir` as [`load_data_from`] does, every load (a reload too) then changed by `change` —
/// the bench's rules, on any platform, the data's own files untouched.
pub fn load_data_changed(
    dir: &Path,
    change: impl Fn(&mut GameData) + Send + Sync + 'static,
) -> Result<DataFiles, DataError> {
    let owned = dir.to_path_buf();
    let files = HotData::load(crate::data::files(dir), move |_| {
        GameData::load(&owned).map(|mut data| {
            change(&mut data);
            data
        })
    })?;
    let data = files.get();
    tracing::info!(
        dir = %dir.display(),
        units = data.units.len(),
        buildings = data.buildings.len(),
        techs = data.techs.len(),
        nations = data.nations.len(),
        "game data loaded"
    );
    Ok(files)
}

/// Who plays the players other than the one watching.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opponents {
    /// Computer players (`ai`), their personalities picked by the match's starting state.
    Computers,
    /// No one: they stand as they start, ordered only by what a test sends (the self-test's
    /// checks of the simulation itself) or the match's scripted raids (the bench's battle).
    Nobody,
}

/// Builds a match and its scene in `world`, seen and played by the scenario's first player, the
/// others computer players (and so no scripted raids), and keeps the data files watched. Needs no
/// window or GPU.
pub fn start_match(
    world: &mut World,
    files: DataFiles,
    scenario: &Scenario,
) -> Result<(), StartError> {
    start_match_against(world, files, scenario, Opponents::Computers)
}

/// [`start_match`], the other players played by `opponents`.
pub fn start_match_against(
    world: &mut World,
    files: DataFiles,
    scenario: &Scenario,
    opponents: Opponents,
) -> Result<(), StartError> {
    let data = files.get().clone();
    let palette = data.palette.clone();
    // Computer players take the scripted raids' place: every player but the first.
    let scenario = &match opponents {
        Opponents::Computers => {
            let computers = scenario.players.iter().skip(1).map(|p| p.player).collect();
            scenario
                .clone()
                .with_settings(sim::settings::MatchSettings {
                    raids: false,
                    computers,
                    ..scenario
                        .settings
                        .clone()
                        .unwrap_or_else(|| sim::settings::MatchSettings::of(&data))
                })
        }
        Opponents::Nobody => scenario.clone(),
    };
    sim::setup(world, data, scenario)?;
    world.insert_resource(files);
    let first = scenario.players.first();
    let viewer = first.map_or(sim::PlayerId(0), |p| p.player);
    world.insert_resource(Viewer { player: viewer });
    if let Some(computers) = scenario
        .settings
        .as_ref()
        .map(|s| s.computers.clone())
        .filter(|c| !c.is_empty())
    {
        let seed = sim::state_hash(world);
        crate::ai::start(world, &computers, seed);
    }
    sim::replay::record(world, scenario, viewer);
    show(world, scenario, viewer, &palette);
    tracing::info!(
        players = scenario.players.len(),
        units = world.get_resource::<sim::SimIndex>().map_or(0, |i| i.len()),
        map_size = scenario.map.size,
        "match started"
    );
    Ok(())
}

/// Builds the tutorial's match and its scene in `world` (`crate::tutorial`): its scenario from the
/// data, the other side played by no one, no replay kept of it — a lesson, not a match to watch
/// again. Needs no window or GPU.
pub fn start_tutorial(world: &mut World, files: DataFiles) -> Result<Scenario, StartError> {
    let scenario = crate::tutorial::scenario(files.get()).map_err(StartError::Tutorial)?;
    start_match_against(world, files, &scenario, Opponents::Nobody)?;
    sim::replay::finish(world);
    crate::tutorial::start(world);
    Ok(scenario)
}

/// Sets up `replay`'s match in `world` to be watched, as its player saw it, and its scene. Needs no
/// window or GPU.
pub fn watch_replay(
    world: &mut World,
    files: DataFiles,
    replay: sim::replay::MatchReplay,
) -> Result<(), StartError> {
    let data = files.get().clone();
    let palette = data.palette.clone();
    let scenario = replay.header.scenario.clone();
    let viewer = replay.header.viewer;
    sim::replay::watch(world, data, replay).map_err(StartError::Watch)?;
    world.insert_resource(files);
    world.insert_resource(Viewer { player: viewer });
    show(world, &scenario, viewer, &palette);
    tracing::info!(
        players = scenario.players.len(),
        viewer = viewer.0,
        "replay started"
    );
    Ok(())
}

/// The match's scene, seen from `viewer`'s base: the views, the camera, the selection's overlays.
fn show(
    world: &mut World,
    scenario: &Scenario,
    viewer: sim::PlayerId,
    palette: &crate::data::Palette,
) {
    // (a match begins going, whatever the last one or the last replay was left at)
    world.insert_resource(view::Pace::default());
    let base = scenario
        .players
        .iter()
        .find(|p| p.player == viewer)
        .map_or(Vec2::ZERO, |p| p.base);
    let camera = RtsCamera::new(base, scenario.map.half_extent());
    view::spawn_scene(world, &scenario.map, palette, &camera);
    world.insert_resource(camera);
    gizmo::rts::rts_setup(world);
    // Bars over the selection and over anything not at full health: a foundation going up, later a
    // wounded unit or a burning building.
    if let Some(mut style) = world.get_resource_mut::<gizmo::rts::RtsStyle>() {
        style.bars = gizmo::rts::BarMode::SelectedAndDamaged;
    }
    view::sync(world, 0.0);
}

/// The models there are for `data`'s nations: on disk, or in the mounted pack.
fn models(data: &GameData) -> view::Models {
    view::Models::load(
        &crate::data::root().join("assets/models"),
        data.nations.keys().map(String::as_str),
    )
}

/// Once the packs the host was still fetching are all in ([`view::PacksComing`]), the models are
/// looked for again: the first look found none of what they brought.
fn packs_arrived(world: &mut World) {
    if !world
        .get_resource::<view::PacksComing>()
        .is_some_and(|c| !c.waiting())
    {
        return;
    }
    world.remove_resource::<view::PacksComing>();
    let data = match world.get_resource::<Setting>() {
        Some(setting) => Some(setting.files.get().clone()),
        None => world.get_resource::<DataFiles>().map(|f| f.get().clone()),
    };
    if let Some(data) = data {
        world.insert_resource(models(&data));
    }
}

/// One frame: the camera; selection and orders (`gizmo::rts`), queued as commands; the
/// simulation's steps; the views; the overlays.
pub fn frame(world: &mut World, _state: &mut SimpleSceneState, dt: f32, input: &Input) {
    session::settle(world);
    packs_arrived(world);
    crate::lang::follow(world);
    if world.get_resource::<Setting>().is_some() {
        set_clock_rate(world, 1.0);
        set_up(world);
        hud::settings::update(world);
        return;
    }
    let window = world
        .get_resource::<WindowInfo>()
        .map_or(Vec2::new(1280.0, 720.0), |w| Vec2::new(w.width, w.height));
    let touching = world
        .get_resource::<gizmo::rts::RtsTouch>()
        .is_some_and(|t| t.active());
    let prefs = crate::prefs::get(world);
    if let Some(mut camera) = world.remove_resource::<RtsCamera>() {
        camera.update(
            input,
            window,
            dt,
            !touching && prefs.edge_pan,
            prefs.camera_speed,
        );
        camera.apply(world);
        world.insert_resource(camera);
    }
    // How many steps a replay being watched has left; `None` in a match played.
    let watching = sim::replay::steps_left(world);
    if poll_resource::<GameData>(world, dt) == Some(Reload::Reloaded) {
        let data = world.get_resource::<DataFiles>().map(|f| f.get().clone());
        match data {
            // A recorded match is its data's: the replay would play another match.
            Some(_) if watching.is_some() => tracing::warn!("a data file changed while a replay is watched: the replay plays on the data it started with"),
            Some(data) => {
                sim::replace_data(world, data);
                sim::replay::abandon(world, "a data file was reloaded mid-match");
            }
            None => {}
        }
    }
    let error = world
        .get_resource::<DataFiles>()
        .and_then(|f| f.error().map(str::to_owned));
    hud::show_data_error(world, error.as_deref());

    let mut parts = Parts::default();
    let mut clock = gizmo::core::time::Instant::now();
    let mut lap = |parts: &mut Parts, i: usize| {
        let now = gizmo::core::time::Instant::now();
        parts.0[i] += now - clock;
        clock = now;
    };
    control::quick::keys(world);
    control::grid::keys(world);
    let minimap = hud::minimap::input(world);
    let mut orders = gizmo::rts::rts_frame(world, dt);
    if minimap.look.is_some() || orders.touch.is_some() {
        if let Some(mut camera) = world.remove_resource::<RtsCamera>() {
            if let Some(touch) = &orders.touch {
                camera.touch(touch, window);
            }
            if let Some(at) = minimap.look {
                camera.look_at(Vec2::new(at.x, at.z));
            }
            camera.apply(world);
            world.insert_resource(camera);
        }
    }
    let queued = input.is_key_pressed(KeyCode::ShiftLeft as u32)
        || input.is_key_pressed(KeyCode::ShiftRight as u32);
    orders
        .orders
        .extend(hud::minimap::order(world, &minimap, queued));
    // (a recorded match takes no orders: the selection is only to look)
    if watching.is_none() {
        let given = control::apply(world, &orders);
        crate::sound::voice::ordered(world, given);
    }
    lap(&mut parts, 0);
    // The match's time this frame, and the engine's clock (the clips, the particles) with it.
    let pace = world
        .get_resource::<view::Pace>()
        .map(|p| *p)
        .unwrap_or_default();
    let rate = match_rate(pace, watching.is_some(), hud::settings::is_open(world));
    set_clock_rate(world, rate);
    let match_dt = dt * rate;
    let steps = world
        .get_resource_mut::<sim::SimClock>()
        .map_or(0, |mut clock| clock.take_steps(match_dt));
    let steps = watching.map_or(u64::from(steps), |left| u64::from(steps).min(left));
    // Each step, the computer players think first: their orders are due as a player's are. A
    // replay's orders are in it.
    for _ in 0..steps {
        if watching.is_none() {
            crate::ai::think(world);
        }
        sim::step(world);
    }
    replays::keep(world);
    crate::tutorial::update(world);
    lap(&mut parts, 1);
    view::sync(world, match_dt);
    lap(&mut parts, 2);
    sync_transforms(world);
    lap(&mut parts, 3);
    gizmo::rts::rts_overlays(world);
    lap(&mut parts, 4);
    hud::update(world);
    hud::settings::update(world);
    crate::sound::update(world, dt);
    lap(&mut parts, 5);
    measure(world, dt, parts);
    if world.remove_resource::<hud::LeaveAsked>().is_some() {
        back_to_menu(world);
    }
}

/// How fast the match on the screen goes, × the frame's time: a replay at its pace, a match played
/// at its own — and not at all while it is paused, or while the settings menu is open over it.
fn match_rate(pace: view::Pace, watching: bool, menu_open: bool) -> f32 {
    if pace.paused || menu_open {
        0.0
    } else if watching {
        pace.speed as f32
    } else {
        1.0
    }
}

/// Runs the engine's clock at `rate`: what it moves by itself — a model's clip, a particle, a
/// sprite's frames — keeps the match's time, stopped with it and quickened with a replay; the
/// camera and the HUD keep the frame's.
fn set_clock_rate(world: &mut World, rate: f32) {
    if let Some(mut time) = world.get_resource_mut::<gizmo::core::time::Time>() {
        if time.time_scale() != rate {
            time.set_time_scale(rate);
        }
    }
}

/// The match (or the replay) taken off the world, and the main menu on it again.
fn back_to_menu(world: &mut World) {
    tracing::info!(
        step = world.get_resource::<sim::SimClock>().map_or(0, |c| c.step),
        "back to the main menu"
    );
    let files = world.remove_resource::<DataFiles>();
    session::end_match(world);
    let Some((fonts, map)) = world
        .get_resource::<session::Run>()
        .map(|r| (r.fonts, r.map.clone()))
    else {
        return;
    };
    match files {
        Some(files) => open_menu(world, files, fonts, &map),
        None => tracing::error!("the match had no data files: there is no menu to go back to"),
    }
}

/// How long the game's own work took in a frame, by part ([`Parts::NAMES`]).
#[derive(Clone, Copy, Default)]
struct Parts([std::time::Duration; 6]);

impl Parts {
    const NAMES: [&'static str; 6] = [
        "selection and orders",
        "simulation",
        "views",
        "transforms",
        "overlays",
        "HUD",
    ];
}

/// Takes the frame's time into the [`FrameStats`], if any, and closes the app when they are done.
fn measure(world: &mut World, dt: f32, parts: Parts) {
    if world.get_resource::<FrameStats>().is_none() {
        return;
    }
    let units = world.query::<&sim::SimUnit>().iter().count();
    let Some(report) = world
        .get_resource_mut::<FrameStats>()
        .and_then(|mut s| s.record(dt, units, parts))
    else {
        return;
    };
    println!("sovereignty --bench: {report}");
    tracing::info!("{report}");
    world.insert_resource(gizmo::core::window::AppExit);
}

/// Frame times over a window of a run (a resource): after `warmup` seconds, `length` seconds of
/// them are kept; then they are reported and the app is asked to close. What `--bench` measures.
pub struct FrameStats {
    warmup: f32,
    length: f32,
    elapsed: f32,
    frames: Vec<f32>,
    /// The units alive at each kept frame.
    units: Vec<usize>,
    /// The game's own work over the kept frames, summed.
    parts: Parts,
    /// Headless: no drawing, and a frame's time is the wall clock's between two frames (the
    /// frames themselves are given a fixed `dt`).
    headless: Option<gizmo::core::time::Instant>,
}

impl FrameStats {
    pub fn new(warmup: f32, length: f32) -> Self {
        Self {
            warmup,
            length,
            elapsed: 0.0,
            frames: Vec::new(),
            units: Vec::new(),
            parts: Parts::default(),
            headless: None,
        }
    }

    /// The same, for frames run without a window: each frame timed by the wall clock.
    pub fn headless(warmup: f32, length: f32) -> Self {
        Self {
            headless: Some(gizmo::core::time::Instant::now()),
            ..Self::new(warmup, length)
        }
    }

    /// Takes one frame's `dt` and how many units there were; `Some(report)` once the window is over.
    fn record(&mut self, dt: f32, units: usize, parts: Parts) -> Option<String> {
        self.elapsed += dt;
        let took = match &mut self.headless {
            Some(last) => {
                let now = gizmo::core::time::Instant::now();
                (now - std::mem::replace(last, now)).as_secs_f32()
            }
            None => dt,
        };
        if self.elapsed > self.warmup {
            self.frames.push(took);
            self.units.push(units);
            for (sum, d) in self.parts.0.iter_mut().zip(parts.0) {
                *sum += d;
            }
        }
        if self.elapsed < self.warmup + self.length || self.frames.is_empty() {
            return None;
        }
        let mut sorted = self.frames.clone();
        sorted.sort_by(f32::total_cmp);
        let mean = sorted.iter().sum::<f32>() / sorted.len() as f32;
        let p95 = sorted[(sorted.len() as f32 * 0.95) as usize - 1];
        let worst = *sorted.last().expect("not empty");
        let (most, least) = (
            self.units.iter().max().copied().unwrap_or(0),
            self.units.iter().min().copied().unwrap_or(0),
        );
        let average = self.units.iter().sum::<usize>() as f32 / self.units.len().max(1) as f32;
        let per_frame: Vec<f32> = self
            .parts
            .0
            .iter()
            .map(|d| d.as_secs_f32() * 1000.0 / sorted.len() as f32)
            .collect();
        let game: f32 = per_frame.iter().sum();
        let parts = Parts::NAMES
            .iter()
            .zip(&per_frame)
            .map(|(n, ms)| format!("{n} {ms:.1}"))
            .collect::<Vec<_>>()
            .join(", ");
        let headless = if self.headless.is_some() {
            "no window; "
        } else {
            ""
        };
        Some(format!(
            "{headless}units {most} at most, {average:.0} on average, {least} at least; {} frames in {:.0} s: {:.0} fps on average, frame {:.1} ms mean, {:.1} ms at the 95th percentile, {:.1} ms at worst; of a mean frame, ms: {parts}; the engine {:.1}",
            sorted.len(),
            self.length,
            1.0 / mean,
            mean * 1000.0,
            p95 * 1000.0,
            worst * 1000.0,
            mean * 1000.0 - game
        ))
    }
}

/// Before a match (a resource while the main menu or the match settings are on screen): the data
/// it will be played on, and the HUD's faces.
struct Setting {
    files: DataFiles,
    fonts: hud::Fonts,
    /// The match settings' map, first picked.
    map: MapChoice,
}

/// How a window's match begins.
pub enum Start {
    /// At once, on this scenario, against these opponents.
    Now(Box<Scenario>, Opponents),
    /// On the main menu, the match settings' map first picked as this one.
    Menu(MapChoice),
    /// On the match settings, straight away (the phone's picture of them).
    Settings(MapChoice),
    /// A recorded match, watched again.
    Replay(Box<sim::replay::MatchReplay>),
    /// In the tutorial.
    Tutorial,
    /// A match only to be looked at (`src/bin/showcase`): its players ordered by what the caller
    /// sends, seen by no player ([`Viewer::ONLOOKER`]), the picture clean ([`view::Clean`]): no
    /// HUD, no regions' lines; bars only as the game draws them over what is not whole, nothing
    /// being selected. No replay is kept of it.
    Showcase(Box<Scenario>),
}

/// The game as it ships, after [`build_scene`]: the default settings, in the system's language,
/// rather than those this machine's player kept, and nothing written back to them (a showcase's
/// pictures, the phone's).
pub fn as_shipped(world: &mut World) {
    world.remove_resource::<crate::prefs::Kept>();
    world.insert_resource(crate::prefs::Prefs::default());
    crate::lang::follow(world);
}

/// How many pixels a frame in the browser is drawn with, at most (the page stretches it over the
/// canvas). The engine's own is 640 × 360, which blurs every line of the HUD's text; a full HD
/// frame's worth keeps a laptop's screen sharp and a 4K one from costing four times that.
const WEB_RENDER_PIXELS: u32 = 1920 * 1080;

/// Builds the match's scene on a renderer: the models, the HUD's faces and icons, `stats` if the
/// frames are to be measured, and the match as `start` says: at once, or once its settings are
/// chosen ([`frame`]). The window's setup, and the windowless bench's.
pub fn build_scene(
    scene: &mut gizmo::simple::SceneBuilder,
    files: DataFiles,
    start: &Start,
    stats: Option<FrameStats>,
) {
    // Before the match starts, so its first views are drawn as models and its water as water.
    scene.world.insert_resource(models(files.get()));
    match scene
        .renderer
        .add_surface_material("water", view::WATER_WGSL)
    {
        Ok(surface) => scene.world.insert_resource(view::WaterSurface(surface)),
        Err(error) => {
            tracing::error!(%error, "the water's surface was refused: the water is drawn still")
        }
    }
    match scene
        .renderer
        .add_ground_surface("ground", &view::ground::surface())
    {
        Ok(surface) => scene.world.insert_resource(view::GroundLook(surface)),
        Err(error) => {
            tracing::error!(%error, "the ground's surface was refused: the ground is drawn plain")
        }
    }
    let root = crate::data::root();
    let fonts = hud::Fonts::load(scene.renderer, &root.join("assets/fonts"));
    let icons = hud::Icons::load(
        scene.renderer,
        &[
            &root.join("assets/ui/icons"),
            &root.join("assets/ui/frame"),
            &root.join("assets/ui/motifs"),
        ],
    );
    let artworks = hud::Artworks::load(scene.renderer, &root.join("assets/ui/art"));
    match hud::minimap::MinimapImage::load(scene.renderer) {
        Ok(image) => scene.world.insert_resource(image),
        Err(error) => {
            tracing::error!(%error, "the minimap's image was refused: there is no minimap")
        }
    }
    match hud::map_preview::PreviewImage::load(scene.renderer) {
        Ok(image) => scene.world.insert_resource(image),
        Err(error) => {
            tracing::error!(%error, "the map preview's image was refused: the match settings show no map")
        }
    }
    scene.world.insert_resource(icons);
    scene.world.insert_resource(artworks);
    if cfg!(target_os = "android") {
        scene.world.insert_resource(hud::TouchScreen);
    }
    if cfg!(target_arch = "wasm32") {
        scene.renderer.set_render_budget(Some(WEB_RENDER_PIXELS));
    }
    let measured = stats.is_some();
    if let Some(stats) = stats {
        scene.world.insert_resource(stats);
    }
    // The player's settings, but for a bench, which measures the game as it ships.
    if !measured {
        scene.world.insert_resource(crate::prefs::Prefs::load());
        scene.world.insert_resource(crate::prefs::Kept);
    }
    scene
        .world
        .insert_resource(crate::lang::locale(crate::lang::system()));
    crate::lang::follow(scene.world);
    crate::sound::want(scene.world);
    // A match started with the scene: what the world holds now is the run's (`session`).
    if matches!(
        start,
        Start::Now(..) | Start::Replay(_) | Start::Tutorial | Start::Showcase(_)
    ) {
        session::begin(scene.world, fonts, &default_map());
    }
    match start {
        Start::Now(scenario, opponents) => {
            start_match_against(scene.world, files, scenario, *opponents)
                .expect("the scenario was validated against this data");
            hud::spawn(scene.world, fonts, &scenario.map);
        }
        Start::Menu(map) => open_menu(scene.world, files, fonts, map),
        Start::Settings(map) => set_up_match(scene.world, files, fonts, map),
        Start::Replay(replay) => {
            let map = replay.header.scenario.map.clone();
            match watch_replay(scene.world, files, (**replay).clone()) {
                Ok(()) => hud::spawn(scene.world, fonts, &map),
                // Checked before the window opened: never, but said if so.
                Err(e) => tracing::error!(%e, "the replay could not start"),
            }
        }
        Start::Showcase(scenario) => {
            start_match_against(scene.world, files, scenario, Opponents::Nobody)
                .expect("the scenario was validated against this data");
            sim::replay::finish(scene.world);
            scene.world.insert_resource(Viewer::ONLOOKER);
            scene.world.insert_resource(view::Clean);
        }
        Start::Tutorial => match start_tutorial(scene.world, files) {
            Ok(scenario) => hud::spawn(scene.world, fonts, &scenario.map),
            // Checked before the window opened: never, but said if so.
            Err(e) => tracing::error!(%e, "the tutorial could not start"),
        },
    }
    session::built(scene.world);
}

/// Puts the main menu on screen; the match settings' map is first picked as `map`, and the
/// match is played on `files`, its HUD in `fonts`.
pub fn open_menu(world: &mut World, files: DataFiles, fonts: hud::Fonts, map: &MapChoice) {
    let kept = world
        .get_resource::<replays::ReplayFolder>()
        .map(|f| replays::list(&f.0, hud::main_menu::MOST_REPLAYS));
    hud::main_menu::spawn(world, fonts, files.get(), kept);
    hud::settings::spawn(world, fonts);
    world.insert_resource(Setting {
        files,
        fonts,
        map: map.clone(),
    });
}

/// Puts the match settings on screen, the map first picked as `map`; the match is played on
/// `files` once they are chosen ([`frame`]), its HUD in `fonts`.
pub fn set_up_match(world: &mut World, files: DataFiles, fonts: hud::Fonts, map: &MapChoice) {
    hud::match_setup::spawn(world, fonts, files.get(), map);
    hud::settings::spawn(world, fonts);
    world.insert_resource(Setting {
        files,
        fonts,
        map: map.clone(),
    });
}

/// A frame of the main menu or the match settings: Play shows the settings, Back the menu again;
/// once the settings are chosen the match starts with them, or a kept replay chosen is watched, and
/// its HUD appears.
fn set_up(world: &mut World) {
    use hud::main_menu::{self, Choice};
    use hud::match_setup::{self, Chosen};
    let window = hud::room(world).size;
    let Some(setting) = world.remove_resource::<Setting>() else {
        return;
    };
    if world.get_resource::<main_menu::MainMenu>().is_some() {
        match main_menu::update(world, window, setting.files.get()) {
            Some(Choice::Play) => {
                main_menu::close(world);
                match_setup::spawn(world, setting.fonts, setting.files.get(), &setting.map);
            }
            Some(Choice::Tutorial) => {
                main_menu::close(world);
                let Setting { files, fonts, map } = setting;
                session::begin(world, fonts, &map);
                match start_tutorial(world, files) {
                    Ok(scenario) => hud::spawn(world, fonts, &scenario.map),
                    // The data was checked when it loaded: never, but said if so.
                    Err(e) => tracing::error!(%e, "the tutorial could not start"),
                }
                return;
            }
            Some(Choice::Watch(path)) => return watch_kept(world, setting, &path),
            Some(Choice::Quit) => world.insert_resource(gizmo::core::window::AppExit),
            None => {}
        }
        world.insert_resource(setting);
        return;
    }
    let scenario = match match_setup::update(world, window, setting.files.get()) {
        Some(Chosen::Start(scenario)) => scenario,
        Some(Chosen::Back) => {
            let kept = world
                .get_resource::<replays::ReplayFolder>()
                .map(|f| replays::list(&f.0, main_menu::MOST_REPLAYS));
            main_menu::spawn(world, setting.fonts, setting.files.get(), kept);
            world.insert_resource(setting);
            return;
        }
        None => {
            world.insert_resource(setting);
            return;
        }
    };
    let Setting { files, fonts, map } = setting;
    session::begin(world, fonts, &map);
    match start_match(world, files, &scenario) {
        Ok(()) => hud::spawn(world, fonts, &scenario.map),
        // The choices come from the data the scenario is checked against: never, but said if so.
        Err(e) => tracing::error!(%e, "the match could not start"),
    }
}

/// The kept replay at `path` watched, from the main menu; one that cannot be read, or whose match
/// this data cannot set up, is said on the menu, which stays.
fn watch_kept(world: &mut World, setting: Setting, path: &Path) {
    let checked = replays::load(path).and_then(|replay| {
        replay
            .header
            .scenario
            .validate(setting.files.get())
            .map(|()| replay)
            .map_err(|e| e.to_string())
    });
    let replay = match checked {
        Ok(replay) => replay,
        Err(why) => {
            tracing::warn!(path = %path.display(), %why, "a kept replay cannot be watched");
            hud::main_menu::refuse(world, &why);
            world.insert_resource(setting);
            return;
        }
    };
    hud::main_menu::close(world);
    let Setting { files, fonts, map } = setting;
    session::begin(world, fonts, &map);
    let map = replay.header.scenario.map.clone();
    match watch_replay(world, files, replay) {
        Ok(()) => hud::spawn(world, fonts, &map),
        // Checked just now: never, but said if so.
        Err(e) => tracing::error!(%e, "the replay could not start"),
    }
}

/// The match settings' first map when nothing else says: a plateau for two, from the clock's seed.
fn default_map() -> MapChoice {
    MapChoice::Made {
        template: "plateau".into(),
        size: "1v1".into(),
        seed: first_seed(),
    }
}

/// Opens the window on the main menu, the match settings' map first picked as `map` (a plateau for two
/// without), then plays the match until it is closed; with `nations`, straight into the match on
/// `map` (the test duel without), the players playing them. The data (and the scenario) are
/// checked before the window opens, so a bad file ends the program with its message, not a blank
/// window.
pub fn run_windowed(
    map: Option<MapChoice>,
    nations: Option<Vec<String>>,
) -> Result<(), Box<dyn std::error::Error>> {
    run_windowed_on(map, nations, Host::default())
}

/// What the program the game runs in knows that the game cannot: a browser's page.
#[derive(Clone, Debug, Default)]
pub struct Host {
    /// The screen is first of all a touch screen ([`hud::TouchScreen`]): a phone's primary pointer is
    /// coarse. Android's always is ([`build_scene`]).
    pub touch_screen: bool,
    /// Asset packs still on their way, the host counting them in ([`view::PacksComing`]).
    pub packs_coming: Option<view::PacksComing>,
    /// The language asked for (`--lang`, a browser page's); the system's without.
    pub language: Option<String>,
    /// Straight into the tutorial (`--tutorial`).
    pub tutorial: bool,
}

/// [`run_windowed`], in the host `host` describes.
pub fn run_windowed_on(
    map: Option<MapChoice>,
    nations: Option<Vec<String>>,
    host: Host,
) -> Result<(), Box<dyn std::error::Error>> {
    let files = load_data()?;
    if host.tutorial {
        crate::tutorial::scenario(files.get())?.validate(files.get())?;
    }
    let start = match nations {
        _ if host.tutorial => Start::Tutorial,
        Some(n) => {
            let scenario = match &map {
                Some(map) => map.scenario(files.get()).map_err(|e| e.to_string())?,
                None => Scenario::test_duel(),
            };
            Start::Now(Box::new(scenario.with_nations(&n)), Opponents::Computers)
        }
        None => Start::Menu(map.unwrap_or_else(default_map)),
    };
    run_window_then(files, start, None, move |world| {
        if let Some(folder) = replays::folder() {
            // (the main menu, already up, lists what it keeps)
            hud::main_menu::offer_replays(
                world,
                replays::list(&folder, hud::main_menu::MOST_REPLAYS),
            );
            world.insert_resource(replays::ReplayFolder(folder));
        }
        if host.touch_screen {
            world.insert_resource(hud::TouchScreen);
        }
        if let Some(coming) = host.packs_coming {
            world.insert_resource(coming);
        }
        // For this run: kept only if the player then changes a setting.
        if let Some(asked) = &host.language {
            let language = if crate::lang::LANGUAGES.contains(&asked.as_str()) {
                asked.clone()
            } else {
                tracing::warn!(language = %asked, "the game does not speak this language: English instead");
                crate::lang::LANGUAGES[0].to_string()
            };
            crate::prefs::change(world, |p| p.language = Some(language));
            crate::lang::follow(world);
        }
    })
}

/// Opens the window on the replay at `path`, watched until the window is closed. The replay's match
/// is checked against the data before the window opens.
pub fn run_replay(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let files = load_data()?;
    let replay = replays::load(path)?;
    replay.header.scenario.validate(files.get())?;
    run_window(files, Start::Replay(Box::new(replay)), None)
}

/// A seed for the settings' first map: from the clock, so each launch offers another map (the
/// match itself is the seed's, whatever made it).
fn first_seed() -> u64 {
    // (the engine's clock: `std`'s panics in the browser)
    (gizmo::core::time::unix_time() as u64 % 100_000).max(1)
}

/// The window, on `files`: the match as `start` says; with `stats`, the frame times are measured
/// and the app closes when they are.
pub fn run_window(
    files: DataFiles,
    start: Start,
    stats: Option<FrameStats>,
) -> Result<(), Box<dyn std::error::Error>> {
    run_window_then(files, start, stats, |_| {})
}

/// [`run_window`], and `then` on the world once the scene is built: a bench's orders, through
/// the command queue.
pub fn run_window_then(
    files: DataFiles,
    start: Start,
    stats: Option<FrameStats>,
    then: impl FnOnce(&mut World) + 'static,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Start::Now(scenario, _) = &start {
        scenario.validate(files.get())?;
    }
    let mut files = Some(files);
    let mut stats = stats;
    let mut then = Some(then);
    App::<SimpleSceneState>::new("Sovereignty", 1600, 900)
        .with_icon(include_bytes!("../assets/ui/app-icon.png"))
        .add_plugin(UiPlugin)
        .with_simple_scene(move |scene, _state| {
            let files = files.take().expect("the scene is built once");
            build_scene(scene, files, &start, stats.take());
            if let Some(then) = then.take() {
                then(scene.world);
            }
        })
        .replace_update(frame)
        // (the simple scene's own stage, with the player's graphics quality set on the renderer)
        .set_render_stage(
            gizmo::systems::render::RenderWorld::new().with_settings(view::graphics::follow()),
        )
        .run()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A match played goes at 1 and a replay at its pace, and neither while paused or under the
    /// settings menu.
    #[test]
    fn the_match_stops_at_its_pause_and_under_the_menu() {
        let going = view::Pace {
            speed: 4,
            paused: false,
        };
        let paused = view::Pace {
            speed: 4,
            paused: true,
        };
        assert_eq!(
            match_rate(going, false, false),
            1.0,
            "a match played keeps its own time"
        );
        assert_eq!(match_rate(going, true, false), 4.0, "a replay at ×4");
        assert_eq!(match_rate(paused, false, false), 0.0);
        assert_eq!(match_rate(paused, true, false), 0.0);
        assert_eq!(
            match_rate(going, false, true),
            0.0,
            "under the settings menu"
        );
        assert_eq!(match_rate(going, true, true), 0.0);
    }
}
