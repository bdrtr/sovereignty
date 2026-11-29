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

    control::next_idle(world);
    control::grid::keys(world);
    let orders = gizmo::rts::rts_frame(world, dt);
    control::apply(world, &orders);
    sim::advance(world, dt);
    view::sync(world, dt);
    sync_transforms(world);
    gizmo::rts::rts_overlays(world);
    hud::update(world);
    measure(world, dt);
}

/// Takes the frame's time into the [`FrameStats`], if any, and closes the app when they are done.
fn measure(world: &mut World, dt: f32) {
    if world.get_resource::<FrameStats>().is_none() {
        return;
    }
    let units = world.query::<&sim::SimUnit>().iter().count();
    let Some(report) = world.get_resource_mut::<FrameStats>().and_then(|mut s| s.record(dt, units)) else { return };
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
}

impl FrameStats {
    pub fn new(warmup: f32, length: f32) -> Self {
        Self { warmup, length, elapsed: 0.0, frames: Vec::new(), units: Vec::new() }
    }

    /// Takes one frame's `dt` and how many units there were; `Some(report)` once the window is over.
    fn record(&mut self, dt: f32, units: usize) -> Option<String> {
        self.elapsed += dt;
        if self.elapsed > self.warmup {
            self.frames.push(dt);
            self.units.push(units);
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
        Some(format!(
            "units {most} at most, {average:.0} on average, {least} at least; {} frames in {:.0} s: {:.0} fps on average, frame {:.1} ms mean, {:.1} ms at the 95th percentile, {:.1} ms at worst",
            sorted.len(),
            self.length,
            1.0 / mean,
            mean * 1000.0,
            p95 * 1000.0,
            worst * 1000.0
        ))
    }
}

/// Opens the window and plays the test match until it is closed. The data and the scenario are
/// checked before the window opens, so a bad file ends the program with its message, not a blank window.
pub fn run_windowed() -> Result<(), Box<dyn std::error::Error>> {
    run_window(load_data()?, None)
}

/// The window, on `files`; with `stats`, the frame times are measured and the app closes when they
/// are.
pub fn run_window(files: DataFiles, stats: Option<FrameStats>) -> Result<(), Box<dyn std::error::Error>> {
    let scenario = Scenario::test_duel();
    scenario.validate(files.get())?;
    let mut files = Some(files);
    let mut stats = stats;
    App::<SimpleSceneState>::new("Sovereignty", 1600, 900)
        .add_plugin(UiPlugin)
        .with_simple_scene(move |scene, _state| {
            let files = files.take().expect("the scene is built once");
            // Before the match starts, so its first views are drawn as models.
            scene.world.insert_resource(view::UnitModels::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/models/blockout")));
            start_match(scene.world, files, &scenario).expect("the scenario was validated against this data");
            let font = scene.renderer.load_system_font().unwrap_or_else(|_| {
                scene.renderer.load_font(gizmo::renderer::text::synthetic::synthetic_face()).expect("the synthetic face always parses")
            });
            let icons = hud::Icons::load(scene.renderer, &Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/ui/icons"));
            scene.world.insert_resource(icons);
            hud::spawn(scene.world, font);
            if let Some(stats) = stats.take() {
                scene.world.insert_resource(stats);
            }
        })
        .replace_update(frame)
        .run()?;
    Ok(())
}
