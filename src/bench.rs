//! `sovereignty --bench`: the window, with about 150 units walking and fighting, and its frame
//! times measured (roadmap, core prototype: "measure the frame rate with 150 units"). Each player
//! starts with [`VILLAGERS`] villagers, and a wave of [`WAVE`] units comes at the first player at
//! second 5; after 10 s of warm-up, 50 s of frames are taken and reported, and the window closes.
//! `--bench 600` scales every count for about 600 units (phase 4's crowd). `--ships 30` plays it
//! on the coast instead, each player starting with half of that many [`SHIP`]s afloat before
//! their base (`start_ships`), and at second 5 the second player's fleet goes for the first's
//! (phase 4's gate: "600 units and 30 ships").
//!
//! The match is the repository's data with those rules changed, in a temporary copy.

use std::path::PathBuf;

use gizmo::prelude::*;

use crate::app;
use crate::sim::{Command, CommandKind, CommandQueue, PlayerId, Scenario, SimId, SimUnit};

const VILLAGERS: usize = 38;
/// The wave: militia, archers, light cavalry.
const WAVE: [(&str, u32); 3] = [("militia", 40), ("archer", 20), ("light_cavalry", 15)];
/// The ship each fleet is made of.
const SHIP: &str = "galley";
/// When the second player's fleet is sent at the first's, simulation steps (second 5).
const FLEET_ORDERED: u64 = 100;
const WARMUP_S: f32 = 10.0;
const MEASURE_S: f32 = 50.0;

/// About how many units the bench has at its most: two starts of [`VILLAGERS`] and the [`WAVE`].
const UNITS: usize = 2 * VILLAGERS + 75;

/// Runs the measurement with about `units` units at the most (scaling every count; 150 when
/// `None`); the report is printed. `headless`: no window, nothing drawn — the game's own work
/// alone and the draw on the GPU, into a texture nobody sees, each frame timed by the wall clock.
/// `ships` in all, half to each player, on the coast; on the duel's map with none.
pub fn run(units: Option<usize>, ships: usize, headless: bool) -> Result<(), Box<dyn std::error::Error>> {
    let scale = units.map_or(1.0, |u| u as f32 / UNITS as f32);
    let dir = bench_data(scale, ships / 2)?;
    let files = app::load_data_from(&dir)?;
    let scenario = if ships > 0 { Scenario::coast_duel() } else { Scenario::test_duel() };
    let result = if headless {
        run_headless(files, scenario)
    } else {
        app::run_window_then(files, app::Start::Now(scenario, app::Opponents::Nobody), Some(app::FrameStats::new(WARMUP_S, MEASURE_S)), send_fleet)
    };
    let _ = std::fs::remove_dir_all(&dir);
    result
}

/// Frames are a 60th of a second, as in a window at 60 Hz.
const FRAME_DT: f32 = 1.0 / 60.0;

/// The bench with no window: drawn on the GPU into a texture nobody sees (`gizmo::simple::GpuFrames`),
/// each frame timed by the wall clock, the draw broken into its parts.
fn run_headless(files: app::DataFiles, scenario: Scenario) -> Result<(), Box<dyn std::error::Error>> {
    let start = app::Start::Now(scenario, app::Opponents::Nobody);
    if let app::Start::Now(scenario, _) = &start {
        scenario.validate(files.get())?;
    }
    let mut files = Some(files);
    let mut run = gizmo::simple::GpuFrames::new(1600, 900, |scene, _| {
        let files = files.take().expect("the scene is built once");
        app::build_scene(scene, files, &start, Some(app::FrameStats::headless(WARMUP_S, MEASURE_S)));
        send_fleet(scene.world);
    })?
    .add_plugin(gizmo::ui::UiPlugin);
    // The draw's laps, the GPU's among them (where the device has timestamps), land in it.
    run.world.insert_resource(gizmo::core::FrameProfiler::new());
    let (mut sum, mut counted) = (gizmo::simple::GpuFrameTimes::default(), 0u32);
    while run.world.get_resource::<gizmo::core::window::AppExit>().is_none() {
        let t = run.frame(FRAME_DT, app::frame);
        if run.elapsed > WARMUP_S {
            sum.prepare += t.prepare;
            sum.record += t.record;
            sum.gpu += t.gpu;
            counted += 1;
        }
    }
    let ms = |d: std::time::Duration| d.as_secs_f32() * 1000.0 / counted.max(1) as f32;
    let line = format!("the engine's part of a mean frame, ms: sync point {:.1}, recording {:.1}, the GPU {:.1}", ms(sum.prepare), ms(sum.record), ms(sum.gpu));
    println!("sovereignty --bench: {line}");
    tracing::info!("{line}");
    for (what, gpu) in [("the GPU's parts", true), ("the engine's CPU laps", false)] {
        if let Some(parts) = profile_parts(&run.world, gpu) {
            println!("sovereignty --bench: {what} of a mean frame, ms: {parts}");
            tracing::info!("{what} of a mean frame, ms: {parts}");
        }
    }
    Ok(())
}

/// The time of each of the engine's laps over the profiler's last frames, largest first: the
/// GPU's passes (its `gpu.*` scopes, from the renderer's timestamps), or the CPU's laps of the sync
/// point and the draw; `None` without any.
fn profile_parts(world: &gizmo::prelude::World, gpu: bool) -> Option<String> {
    let profiler = world.get_resource::<gizmo::core::FrameProfiler>()?;
    let frames = profiler.history();
    let mut sums: std::collections::BTreeMap<&str, f64> = std::collections::BTreeMap::new();
    for frame in frames {
        for scope in frame.scopes.iter().filter(|s| s.name.starts_with("gpu.") == gpu && s.name != "gpu.between") {
            *sums.entry(scope.name.trim_start_matches("gpu.")).or_default() += scope.duration_ms();
        }
    }
    if sums.is_empty() {
        return None;
    }
    let mut parts: Vec<(&str, f64)> = sums.into_iter().map(|(n, ms)| (n, ms / frames.len() as f64)).collect();
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    Some(parts.iter().filter(|(_, ms)| *ms >= 0.05).map(|(n, ms)| format!("{n} {ms:.1}")).collect::<Vec<_>>().join(", "))
}

/// Orders the second player's ships to go for the first player's first ship at
/// [`FLEET_ORDERED`], through the command queue; nothing without fleets.
fn send_fleet(world: &mut World) {
    let ships: Vec<(PlayerId, SimId)> = {
        let Some(data) = world.get_resource::<crate::data::GameData>() else { return };
        world.query::<&SimUnit>().iter().filter(|u| data.unit(&u.kind).is_some_and(|d| d.water.is_some())).map(|u| (u.owner, u.id)).collect()
    };
    let (Some(&(_, target)), attackers) = (ships.iter().find(|(p, _)| *p == PlayerId(0)), ships.iter().filter(|(p, _)| *p == PlayerId(1)).map(|(_, id)| *id).collect::<Vec<_>>()) else { return };
    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        queue.push(Command { player: PlayerId(1), step: FLEET_ORDERED, kind: CommandKind::Attack { units: attackers, target } });
    }
}

/// A copy of `data/` with the bench's start and wave, and `ships` [`SHIP`]s for each player.
fn bench_data(scale: f32, ships: usize) -> std::io::Result<PathBuf> {
    let times = |n: usize| ((n as f32 * scale).round() as usize).max(1);
    let from = crate::data::default_dir();
    let to = std::env::temp_dir().join(format!("sovereignty-bench-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&to);
    std::fs::create_dir_all(to.join("nations"))?;
    for entry in std::fs::read_dir(&from)? {
        let path = entry?.path();
        if path.is_file() {
            std::fs::copy(&path, to.join(path.file_name().expect("a file has a name")))?;
        }
    }
    for entry in std::fs::read_dir(from.join("nations"))? {
        let path = entry?.path();
        std::fs::copy(&path, to.join("nations").join(path.file_name().expect("a file has a name")))?;
    }
    let rules = to.join("match.ron");
    let text = std::fs::read_to_string(&rules)?;
    let bad = || std::io::Error::new(std::io::ErrorKind::InvalidData, "match.ron is not as the bench expects");
    let start = text.find("start_units:").ok_or_else(bad)?;
    let start_end = start + text[start..].find(']').ok_or_else(bad)? + 1;
    let waves = text.find("waves: [").ok_or_else(bad)?;
    let waves_end = waves + text[waves..].find("\n    ],").ok_or_else(bad)? + 7;
    let villagers = vec!["\"villager\""; times(VILLAGERS)].join(", ");
    let fleet = vec![format!("\"{SHIP}\""); ships].join(", ");
    let wave = WAVE.iter().map(|(u, n)| format!("(\"{u}\", {})", times(*n as usize))).collect::<Vec<_>>().join(", ");
    let text = format!(
        "{}start_units: [{villagers}],\n    start_ships: [{fleet}]{}waves: [(at: 5, units: [{wave}])],{}",
        &text[..start],
        &text[start_end..waves],
        &text[waves_end..]
    );
    std::fs::write(&rules, text)?;
    Ok(to)
}
