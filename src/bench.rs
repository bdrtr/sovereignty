//! `sovereignty --bench`: the window, with about 150 units walking and fighting, and its frame
//! times measured (roadmap, core prototype: "measure the frame rate with 150 units"). Each player
//! starts with [`VILLAGERS`] villagers, and a wave of [`WAVE`] units comes at the first player at
//! second 5; after 10 s of warm-up, 50 s of frames are taken and reported, and the window closes.
//! `--bench 600` scales every count for about 600 units (phase 4's crowd).
//!
//! The match is the repository's data with those two rules changed, in a temporary copy.

use std::path::PathBuf;

use crate::app;

const VILLAGERS: usize = 38;
/// The wave: militia, archers, light cavalry.
const WAVE: [(&str, u32); 3] = [("militia", 40), ("archer", 20), ("light_cavalry", 15)];
const WARMUP_S: f32 = 10.0;
const MEASURE_S: f32 = 50.0;

/// About how many units the bench has at its most: two starts of [`VILLAGERS`] and the [`WAVE`].
const UNITS: usize = 2 * VILLAGERS + 75;

/// Runs the measurement with about `units` units at the most (scaling every count; 150 when
/// `None`); the report is printed. `headless`: no window, nothing drawn — the game's own work
/// alone and the draw on the GPU, into a texture nobody sees, each frame timed by the wall clock.
pub fn run(units: Option<usize>, headless: bool) -> Result<(), Box<dyn std::error::Error>> {
    let scale = units.map_or(1.0, |u| u as f32 / UNITS as f32);
    let dir = bench_data(scale)?;
    let files = app::load_data_from(&dir)?;
    let result = if headless { run_headless(files) } else { app::run_window(files, app::Start::Now(crate::sim::Scenario::test_duel()), Some(app::FrameStats::new(WARMUP_S, MEASURE_S))) };
    let _ = std::fs::remove_dir_all(&dir);
    result
}

/// Frames are a 60th of a second, as in a window at 60 Hz.
const FRAME_DT: f32 = 1.0 / 60.0;

/// The bench with no window: drawn on the GPU into a texture nobody sees (`gizmo::simple::GpuFrames`),
/// each frame timed by the wall clock, the draw broken into its parts.
fn run_headless(files: app::DataFiles) -> Result<(), Box<dyn std::error::Error>> {
    let start = app::Start::Now(crate::sim::Scenario::test_duel());
    if let app::Start::Now(scenario) = &start {
        scenario.validate(files.get())?;
    }
    let mut files = Some(files);
    let mut run = gizmo::simple::GpuFrames::new(1600, 900, |scene, _| {
        let files = files.take().expect("the scene is built once");
        app::build_scene(scene, files, &start, Some(app::FrameStats::headless(WARMUP_S, MEASURE_S)));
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

/// A copy of `data/` with the bench's start and wave.
fn bench_data(scale: f32) -> std::io::Result<PathBuf> {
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
    let wave = WAVE.iter().map(|(u, n)| format!("(\"{u}\", {})", times(*n as usize))).collect::<Vec<_>>().join(", ");
    let text = format!(
        "{}start_units: [{villagers}]{}waves: [(at: 5, units: [{wave}])],{}",
        &text[..start],
        &text[start_end..waves],
        &text[waves_end..]
    );
    std::fs::write(&rules, text)?;
    Ok(to)
}
