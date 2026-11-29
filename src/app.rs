//! Glue between the engine's loop and the game's layers. The same [`frame`] runs in the window and
//! in the headless test, so the test exercises what the player runs.

use std::path::Path;

use gizmo::app::hot_data::{poll_resource, HotData, Reload};
use gizmo::core::input::Input;
use gizmo::prelude::*;
use gizmo::simple::{sync_transforms, SimpleAppExt, SimpleSceneState};
use gizmo::ui::UiPlugin;

use crate::control;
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
    view::sync(world);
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
    view::hud::show_data_error(world, error.as_deref());

    control::next_idle(world);
    control::production_keys(world);
    control::stance_keys(world);
    control::start_placing(world);
    let orders = gizmo::rts::rts_frame(world, dt);
    control::apply(world, &orders);
    sim::advance(world, dt);
    view::sync(world);
    sync_transforms(world);
    gizmo::rts::rts_overlays(world);
    if let Some(player) = world.get_resource::<Viewer>().map(|v| v.player) {
        let stock = world.get_resource::<sim::Stocks>().and_then(|s| s.0.get(&player).copied()).unwrap_or_default();
        let pop = sim::population(world, player);
        let idle = sim::worker::idle_count(world, player);
        view::hud::show_stock(world, stock, pop, idle);
        view::hud::show_selection(world);
    }
}

/// Opens the window and plays the test match until it is closed. The data and the scenario are
/// checked before the window opens, so a bad file ends the program with its message, not a blank window.
pub fn run_windowed() -> Result<(), Box<dyn std::error::Error>> {
    let files = load_data()?;
    let scenario = Scenario::test_duel();
    scenario.validate(files.get())?;
    let mut files = Some(files);
    App::<SimpleSceneState>::new("Sovereignty", 1600, 900)
        .add_plugin(UiPlugin)
        .with_simple_scene(move |scene, _state| {
            let files = files.take().expect("the scene is built once");
            start_match(scene.world, files, &scenario).expect("the scenario was validated against this data");
            let font = scene.renderer.load_system_font().unwrap_or_else(|_| {
                scene.renderer.load_font(gizmo::renderer::text::synthetic::synthetic_face()).expect("the synthetic face always parses")
            });
            view::hud::spawn(scene.world, font);
        })
        .replace_update(frame)
        .run()?;
    Ok(())
}
