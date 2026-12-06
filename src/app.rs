//! Glue between the engine's loop and the game's layers. The same [`frame`] runs in the window and
//! in the headless test, so the test exercises what the player runs.

use std::path::Path;

use gizmo::app::hot_data::{poll_resource, HotData, Reload};
use gizmo::core::input::Input;
use gizmo::prelude::*;
use gizmo::simple::{sync_transforms, SimpleAppExt, SimpleSceneState};
use gizmo::ui::UiPlugin;

use crate::{control, hud};
use crate::data::{DataError, GameData};
use crate::sim::{self, Scenario, SetupError};
use crate::view::{self, camera::RtsCamera, Viewer};

/// Why a match could not start.
#[derive(Debug)]
pub enum StartError {
    Data(DataError),
    Setup(SetupError),
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StartError::Data(e) => write!(f, "game data: {e}"),
            StartError::Setup(e) => write!(f, "match setup: {e}"),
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
    let owned = dir.to_path_buf();
    let files = HotData::load(crate::data::files(dir), move |_| GameData::load(&owned))?;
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

/// Builds a match and its scene in `world`, seen by the scenario's first player, and keeps the
/// data files watched. Needs no window or GPU.
pub fn start_match(world: &mut World, files: DataFiles, scenario: &Scenario) -> Result<(), StartError> {
    let data = files.get().clone();
    let palette = data.palette.clone();
    sim::setup(world, data, scenario)?;
    world.insert_resource(files);
    let first = scenario.players.first();
    world.insert_resource(Viewer { player: first.map_or(sim::PlayerId(0), |p| p.player) });
    let camera = RtsCamera::new(first.map_or(Vec2::ZERO, |p| p.base), scenario.map.half_extent());
    view::spawn_scene(world, &scenario.map, &palette, &camera);
    world.insert_resource(camera);
    gizmo::rts::rts_setup(world);
    // Bars over the selection and over anything not at full health: a foundation going up, later a
    // wounded unit or a burning building.
    if let Some(mut style) = world.get_resource_mut::<gizmo::rts::RtsStyle>() {
        style.bars = gizmo::rts::BarMode::SelectedAndDamaged;
    }
    view::sync(world, 0.0);
    tracing::info!(
        players = scenario.players.len(),
        units = world.get_resource::<sim::SimIndex>().map_or(0, |i| i.len()),
        map_size = scenario.map.size,
        "match started"
    );
    Ok(())
}

/// One frame: the camera; selection and orders (`gizmo::rts`), queued as commands; the
/// simulation's steps; the views; the overlays.
pub fn frame(world: &mut World, _state: &mut SimpleSceneState, dt: f32, input: &Input) {
    if world.get_resource::<Choosing>().is_some() {
        choose(world);
        return;
    }
    let window = world.get_resource::<WindowInfo>().map_or(Vec2::new(1280.0, 720.0), |w| Vec2::new(w.width, w.height));
    if let Some(mut camera) = world.remove_resource::<RtsCamera>() {
        camera.update(input, window, dt);
        camera.apply(world);
        world.insert_resource(camera);
    }
    if poll_resource::<GameData>(world, dt) == Some(Reload::Reloaded) {
        let data = world.get_resource::<DataFiles>().map(|f| f.get().clone());
        if let Some(data) = data {
            sim::replace_data(world, data);
        }
    }
    let error = world.get_resource::<DataFiles>().and_then(|f| f.error().map(str::to_owned));
    hud::show_data_error(world, error.as_deref());

    let mut parts = Parts::default();
    let mut clock = std::time::Instant::now();
    let mut lap = |parts: &mut Parts, i: usize| {
        let now = std::time::Instant::now();
        parts.0[i] += now - clock;
        clock = now;
    };
    control::next_idle(world);
    control::grid::keys(world);
    let minimap = hud::minimap::input(world);
    let mut orders = gizmo::rts::rts_frame(world, dt);
    if let Some(at) = minimap.look {
        if let Some(mut camera) = world.remove_resource::<RtsCamera>() {
            camera.look_at(Vec2::new(at.x, at.z));
            camera.apply(world);
            world.insert_resource(camera);
        }
    }
    let queued = input.is_key_pressed(KeyCode::ShiftLeft as u32) || input.is_key_pressed(KeyCode::ShiftRight as u32);
    orders.orders.extend(hud::minimap::order(world, &minimap, queued));
    control::apply(world, &orders);
    lap(&mut parts, 0);
    sim::advance(world, dt);
    lap(&mut parts, 1);
    view::sync(world, dt);
    lap(&mut parts, 2);
    sync_transforms(world);
    lap(&mut parts, 3);
    gizmo::rts::rts_overlays(world);
    lap(&mut parts, 4);
    hud::update(world);
    lap(&mut parts, 5);
    measure(world, dt, parts);
}

/// How long the game's own work took in a frame, by part ([`Parts::NAMES`]).
#[derive(Clone, Copy, Default)]
struct Parts([std::time::Duration; 6]);

impl Parts {
    const NAMES: [&'static str; 6] = ["selection and orders", "simulation", "views", "transforms", "overlays", "HUD"];
}

/// Takes the frame's time into the [`FrameStats`], if any, and closes the app when they are done.
fn measure(world: &mut World, dt: f32, parts: Parts) {
    if world.get_resource::<FrameStats>().is_none() {
        return;
    }
    let units = world.query::<&sim::SimUnit>().iter().count();
    let Some(report) = world.get_resource_mut::<FrameStats>().and_then(|mut s| s.record(dt, units, parts)) else { return };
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
    headless: Option<std::time::Instant>,
}

impl FrameStats {
    pub fn new(warmup: f32, length: f32) -> Self {
        Self { warmup, length, elapsed: 0.0, frames: Vec::new(), units: Vec::new(), parts: Parts::default(), headless: None }
    }

    /// The same, for frames run without a window: each frame timed by the wall clock.
    pub fn headless(warmup: f32, length: f32) -> Self {
        Self { headless: Some(std::time::Instant::now()), ..Self::new(warmup, length) }
    }

    /// Takes one frame's `dt` and how many units there were; `Some(report)` once the window is over.
    fn record(&mut self, dt: f32, units: usize, parts: Parts) -> Option<String> {
        self.elapsed += dt;
        let took = match &mut self.headless {
            Some(last) => {
                let now = std::time::Instant::now();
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
        let (most, least) = (self.units.iter().max().copied().unwrap_or(0), self.units.iter().min().copied().unwrap_or(0));
        let average = self.units.iter().sum::<usize>() as f32 / self.units.len().max(1) as f32;
        let per_frame: Vec<f32> = self.parts.0.iter().map(|d| d.as_secs_f32() * 1000.0 / sorted.len() as f32).collect();
        let game: f32 = per_frame.iter().sum();
        let parts = Parts::NAMES.iter().zip(&per_frame).map(|(n, ms)| format!("{n} {ms:.1}")).collect::<Vec<_>>().join(", ");
        let headless = if self.headless.is_some() { "no window; " } else { "" };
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

/// A match waiting for its nations to be chosen (a resource while the choice is on screen): the
/// data it will be played on, and the HUD's font.
struct Choosing {
    files: DataFiles,
    font: gizmo::renderer::text::FontId,
    /// The match to play, its players' nations to be filled in.
    scenario: Scenario,
}

/// How a window's match begins.
pub enum Start {
    /// At once, on this scenario.
    Now(Scenario),
    /// Once the nations are chosen, on this scenario with them.
    ChoosingNations(Scenario),
}

/// Builds the match's scene on a renderer: the models, the HUD's font and icons, `stats` if the
/// frames are to be measured, and the match as `start` says: at once, or once the nations are
/// chosen ([`frame`]). The window's setup, and the windowless bench's.
pub fn build_scene(scene: &mut gizmo::simple::SceneBuilder, files: DataFiles, start: &Start, stats: Option<FrameStats>) {
    // Before the match starts, so its first views are drawn as models and its water as water.
    scene.world.insert_resource(view::Models::load(&crate::data::root().join("assets/models")));
    match scene.renderer.add_surface_material("water", view::WATER_WGSL) {
        Ok(surface) => scene.world.insert_resource(view::WaterSurface(surface)),
        Err(error) => tracing::error!(%error, "the water's surface was refused: the water is drawn still"),
    }
    match scene.renderer.add_ground_surface("ground", &view::ground::surface()) {
        Ok(surface) => scene.world.insert_resource(view::GroundLook(surface)),
        Err(error) => tracing::error!(%error, "the ground's surface was refused: the ground is drawn plain"),
    }
    let font = scene.renderer.load_system_font().unwrap_or_else(|_| {
        scene.renderer.load_font(gizmo::renderer::text::synthetic::synthetic_face()).expect("the synthetic face always parses")
    });
    let icons = hud::Icons::load(scene.renderer, &crate::data::root().join("assets/ui/icons"));
    let map = match start {
        Start::Now(scenario) | Start::ChoosingNations(scenario) => &scenario.map,
    };
    match hud::minimap::MinimapImage::load(scene.renderer, map) {
        Ok(image) => scene.world.insert_resource(image),
        Err(error) => tracing::error!(%error, "the minimap's image was refused: there is no minimap"),
    }
    scene.world.insert_resource(icons);
    if let Some(stats) = stats {
        scene.world.insert_resource(stats);
    }
    match start {
        Start::Now(scenario) => {
            start_match(scene.world, files, scenario).expect("the scenario was validated against this data");
            hud::spawn(scene.world, font);
        }
        Start::ChoosingNations(scenario) => choose_nations(scene.world, files, font, scenario.clone()),
    }
}

/// Puts the nations' choice on screen, the match on `scenario` to be played on `files` once they are
/// chosen ([`frame`]), its HUD in `font`.
pub fn choose_nations(world: &mut World, files: DataFiles, font: gizmo::renderer::text::FontId, scenario: Scenario) {
    let data = files.get().clone();
    hud::nation_choice::spawn(world, font, &data);
    world.insert_resource(Choosing { files, font, scenario });
}

/// A frame of the nations' choice: once they are chosen, the match starts on its scenario with
/// them and its HUD appears.
fn choose(world: &mut World) {
    let window = world.get_resource::<WindowInfo>().map_or(Vec2::new(1280.0, 720.0), |w| Vec2::new(w.width, w.height));
    let Some(nations) = hud::nation_choice::update(world, window) else { return };
    let Some(Choosing { files, font, scenario }) = world.remove_resource::<Choosing>() else { return };
    let scenario = scenario.with_nations(&nations);
    match start_match(world, files, &scenario) {
        Ok(()) => hud::spawn(world, font),
        // The nations come from the data the scenario is checked against: never, but said if so.
        Err(e) => tracing::error!(%e, "the match could not start"),
    }
}

/// Opens the window on the nations' choice, then plays the match on `scenario` until it is closed;
/// with `nations`, straight into the match, the players playing them. The data (and the scenario)
/// are checked before the window opens, so a bad file ends the program with its message, not a
/// blank window.
pub fn run_windowed(scenario: Scenario, nations: Option<Vec<String>>) -> Result<(), Box<dyn std::error::Error>> {
    let start = match nations {
        Some(n) => Start::Now(scenario.with_nations(&n)),
        None => Start::ChoosingNations(scenario),
    };
    run_window(load_data()?, start, None)
}

/// The window, on `files`: the match as `start` says; with `stats`, the frame times are measured
/// and the app closes when they are.
pub fn run_window(files: DataFiles, start: Start, stats: Option<FrameStats>) -> Result<(), Box<dyn std::error::Error>> {
    run_window_then(files, start, stats, |_| {})
}

/// [`run_window`], and `then` on the world once the scene is built: a bench's orders, through
/// the command queue.
pub fn run_window_then(files: DataFiles, start: Start, stats: Option<FrameStats>, then: impl FnOnce(&mut World) + 'static) -> Result<(), Box<dyn std::error::Error>> {
    if let Start::Now(scenario) = &start {
        scenario.validate(files.get())?;
    }
    let mut files = Some(files);
    let mut stats = stats;
    let mut then = Some(then);
    App::<SimpleSceneState>::new("Sovereignty", 1600, 900)
        .add_plugin(UiPlugin)
        .with_simple_scene(move |scene, _state| {
            let files = files.take().expect("the scene is built once");
            build_scene(scene, files, &start, stats.take());
            if let Some(then) = then.take() {
                then(scene.world);
            }
        })
        .replace_update(frame)
        .run()?;
    Ok(())
}
