//! Glue between the engine's loop and the game's layers. The same [`frame`] runs in the window and
//! in the headless test, so the test exercises what the player runs.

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

/// Loads `data/`, logging what was read.
pub fn load_data() -> Result<GameData, DataError> {
    let dir = crate::data::default_dir();
    let data = GameData::load(&dir)?;
    tracing::info!(
        dir = %dir.display(),
        units = data.units.len(),
        buildings = data.buildings.len(),
        techs = data.techs.len(),
        nations = data.nations.len(),
        "game data loaded"
    );
    Ok(data)
}

/// Builds a match and its scene in `world`, seen by the scenario's first player. Needs no window
/// or GPU.
pub fn start_match(world: &mut World, data: GameData, scenario: &Scenario) -> Result<(), StartError> {
    let palette = data.palette.clone();
    sim::setup(world, data, scenario)?;
    let first = scenario.players.first();
    world.insert_resource(Viewer { player: first.map_or(sim::PlayerId(0), |p| p.player) });
    let camera = RtsCamera::new(first.map_or(Vec2::ZERO, |p| p.base), scenario.map.half_extent());
    view::spawn_scene(world, &scenario.map, &palette, &camera);
    world.insert_resource(camera);
    gizmo::rts::rts_setup(world);
    view::sync(world);
    tracing::info!(
        players = scenario.players.len(),
        units = world.get_resource::<sim::UnitIndex>().map_or(0, |i| i.len()),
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
    let orders = gizmo::rts::rts_frame(world, dt);
    control::apply(world, &orders);
    sim::advance(world, dt);
    view::sync(world);
    sync_transforms(world);
    gizmo::rts::rts_overlays(world);
}

/// Opens the window and plays the test match until it is closed. The data and the scenario are
/// checked before the window opens, so a bad file ends the program with its message, not a blank window.
pub fn run_windowed() -> Result<(), Box<dyn std::error::Error>> {
    let data = load_data()?;
    let scenario = Scenario::test_duel();
    scenario.validate(&data)?;
    App::<SimpleSceneState>::new("Sovereignty", 1600, 900)
        .add_plugin(UiPlugin)
        .with_simple_scene(move |scene, _state| {
            start_match(scene.world, data.clone(), &scenario).expect("the scenario was validated against this data");
        })
        .replace_update(frame)
        .run()?;
    Ok(())
}
