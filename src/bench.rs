//! `sovereignty --bench`: the window, with about 150 units walking and fighting, and its frame
//! times measured (roadmap, core prototype: "measure the frame rate with 150 units"). Each player
//! starts with [`VILLAGERS`] villagers, and a wave of [`WAVE`] units comes at the first player at
//! second 5; after 10 s of warm-up, 50 s of frames are taken and reported, and the window closes.
//! `--bench 600` scales every count for about 600 units (phase 4's crowd). `--ships 30` plays it
//! on the coast instead, each player starting with half of that many [`SHIP`]s afloat before
//! their base (`start_ships`), and at second 5 the second player's fleet goes for the first's
//! (phase 4's gate: "600 units and 30 ships").
//!
//! `--bench 400 --sim` times the simulation alone, step by step, with nothing drawn and no window
//! (roadmap, phase 6: "a simulation step ≤ 8 ms"; the design document's budget is 4 ms on PC, 8 ms
//! on Android): [`run_sim`].
//!
//! The match is the repository's data with those rules changed as it is loaded, so it runs where
//! the data is packed too: on a phone, `adb shell setprop debug.sovereignty.bench 400` before the
//! app starts runs it there (`android/`, `tools/android-bench.sh`).

use gizmo::prelude::*;

use crate::app;
use crate::data::{GameData, Wave};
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
pub fn run(
    units: Option<usize>,
    ships: usize,
    headless: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let scale = units.map_or(1.0, |u| u as f32 / UNITS as f32);
    let each = ships / 2;
    let files = app::load_data_changed(&crate::data::default_dir(), move |data| {
        bench_rules(data, scale, each)
    })?;
    let scenario = if ships > 0 {
        Scenario::coast_duel()
    } else {
        Scenario::test_duel()
    };
    if headless {
        run_headless(files, scenario)
    } else {
        app::run_window_then(
            files,
            app::Start::Now(Box::new(scenario), app::Opponents::Nobody),
            Some(app::FrameStats::new(WARMUP_S, MEASURE_S)),
            send_fleet,
        )
    }
}

/// The simulation alone: the bench's match, [`WARMUP_S`] of steps, then [`MEASURE_S`] of them each
/// timed by the wall clock; the report is printed and logged. Every unit fights or walks as in the
/// bench with a window — the views, the HUD and the draw are what is left out.
pub fn run_sim(units: Option<usize>, ships: usize) -> Result<(), Box<dyn std::error::Error>> {
    let scale = units.map_or(1.0, |u| u as f32 / UNITS as f32);
    let mut data = GameData::load(&crate::data::default_dir())?;
    bench_rules(&mut data, scale, ships / 2);
    let scenario = if ships > 0 {
        Scenario::coast_duel()
    } else {
        Scenario::test_duel()
    };
    let mut world = World::new();
    crate::sim::setup(&mut world, data, &scenario)?;
    send_fleet(&mut world);
    let steps = |s: f32| (s * crate::sim::HZ as f32) as usize;
    let mut times = Vec::with_capacity(steps(MEASURE_S));
    let mut units = Vec::with_capacity(steps(MEASURE_S));
    for step in 0..steps(WARMUP_S) + steps(MEASURE_S) {
        let start = std::time::Instant::now();
        crate::sim::step(&mut world);
        if step >= steps(WARMUP_S) {
            times.push(start.elapsed().as_secs_f64() * 1000.0);
            units.push(world.query::<&SimUnit>().iter().count());
        }
    }
    // What the match came to: an optimisation that changes nothing it should not leaves it alone.
    let hash = crate::sim::state_hash(&world);
    let line = format!("{}; state hash {hash:016x}", sim_report(&mut times, &units));
    println!("sovereignty --bench --sim: {line}");
    tracing::info!("{line}");
    Ok(())
}

/// The steps' times (ms, sorted here) and the units each had, as one line.
fn sim_report(times: &mut [f64], units: &[usize]) -> String {
    times.sort_by(f64::total_cmp);
    let n = times.len().max(1);
    let mean = times.iter().sum::<f64>() / n as f64;
    let at = |q: f64| {
        times
            .get(((n as f64 * q) as usize).min(n - 1))
            .copied()
            .unwrap_or(0.0)
    };
    let (most, mean_units) = (
        units.iter().max().copied().unwrap_or(0),
        units.iter().sum::<usize>() as f64 / units.len().max(1) as f64,
    );
    format!(
        "units {most} at most, {mean_units:.0} on average; {} steps: {mean:.2} ms mean, {:.2} ms median, {:.2} ms at the 95th percentile, {:.2} ms at worst",
        times.len(),
        at(0.5),
        at(0.95),
        at(1.0)
    )
}

/// Frames are a 60th of a second, as in a window at 60 Hz.
const FRAME_DT: f32 = 1.0 / 60.0;

/// The bench with no window: drawn on the GPU into a texture nobody sees (`gizmo::simple::GpuFrames`),
/// each frame timed by the wall clock, the draw broken into its parts.
fn run_headless(
    files: app::DataFiles,
    scenario: Scenario,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = app::Start::Now(Box::new(scenario), app::Opponents::Nobody);
    if let app::Start::Now(scenario, _) = &start {
        scenario.validate(files.get())?;
    }
    let mut files = Some(files);
    let mut run = gizmo::simple::GpuFrames::new(1600, 900, |scene, _| {
        let files = files.take().expect("the scene is built once");
        app::build_scene(
            scene,
            files,
            &start,
            Some(app::FrameStats::headless(WARMUP_S, MEASURE_S)),
        );
        send_fleet(scene.world);
    })?
    .add_plugin(gizmo::ui::UiPlugin);
    // The draw's laps, the GPU's among them (where the device has timestamps), land in it.
    run.world.insert_resource(gizmo::core::FrameProfiler::new());
    let (mut sum, mut counted) = (gizmo::simple::GpuFrameTimes::default(), 0u32);
    while run
        .world
        .get_resource::<gizmo::core::window::AppExit>()
        .is_none()
    {
        let t = run.frame(FRAME_DT, app::frame);
        if run.elapsed > WARMUP_S {
            sum.prepare += t.prepare;
            sum.record += t.record;
            sum.gpu += t.gpu;
            counted += 1;
        }
    }
    let ms = |d: std::time::Duration| d.as_secs_f32() * 1000.0 / counted.max(1) as f32;
    let line = format!(
        "the engine's part of a mean frame, ms: sync point {:.1}, recording {:.1}, the GPU {:.1}",
        ms(sum.prepare),
        ms(sum.record),
        ms(sum.gpu)
    );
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
        for scope in frame
            .scopes
            .iter()
            .filter(|s| s.name.starts_with("gpu.") == gpu && s.name != "gpu.between")
        {
            *sums
                .entry(scope.name.trim_start_matches("gpu."))
                .or_default() += scope.duration_ms();
        }
    }
    if sums.is_empty() {
        return None;
    }
    let mut parts: Vec<(&str, f64)> = sums
        .into_iter()
        .map(|(n, ms)| (n, ms / frames.len() as f64))
        .collect();
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    Some(
        parts
            .iter()
            .filter(|(_, ms)| *ms >= 0.05)
            .map(|(n, ms)| format!("{n} {ms:.1}"))
            .collect::<Vec<_>>()
            .join(", "),
    )
}

/// Orders the second player's ships to go for the first player's first ship at
/// [`FLEET_ORDERED`], through the command queue; nothing without fleets.
fn send_fleet(world: &mut World) {
    let ships: Vec<(PlayerId, SimId)> = {
        let Some(data) = world.get_resource::<crate::data::GameData>() else {
            return;
        };
        world
            .query::<&SimUnit>()
            .iter()
            .filter(|u| data.unit(&u.kind).is_some_and(|d| d.water.is_some()))
            .map(|u| (u.owner, u.id))
            .collect()
    };
    let (Some(&(_, target)), attackers) = (
        ships.iter().find(|(p, _)| *p == PlayerId(0)),
        ships
            .iter()
            .filter(|(p, _)| *p == PlayerId(1))
            .map(|(_, id)| *id)
            .collect::<Vec<_>>(),
    ) else {
        return;
    };
    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        queue.push(Command {
            player: PlayerId(1),
            step: FLEET_ORDERED,
            kind: CommandKind::Attack {
                units: attackers,
                target,
            },
        });
    }
}

/// The bench's start and wave in `data`, scaled by `scale`, and `ships` [`SHIP`]s for each player.
fn bench_rules(data: &mut GameData, scale: f32, ships: usize) {
    let times = |n: usize| ((n as f32 * scale).round() as usize).max(1);
    data.rules.start_units = vec!["villager".to_string(); times(VILLAGERS)];
    data.rules.start_ships = vec![SHIP.to_string(); ships];
    data.rules.waves = vec![Wave {
        at: 5.0,
        units: WAVE
            .iter()
            .map(|(u, n)| (u.to_string(), times(*n as usize) as u32))
            .collect(),
    }];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bench_scales_its_start_and_its_wave() {
        let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        bench_rules(&mut data, 400.0 / UNITS as f32, 15);
        let wave: u32 = data
            .rules
            .waves
            .iter()
            .flat_map(|w| w.units.iter().map(|u| u.1))
            .sum();
        let units = 2 * data.rules.start_units.len() + wave as usize;
        assert!((390..=410).contains(&units), "about 400 units: {units}");
        assert_eq!(data.rules.start_ships.len(), 15);
        assert!(
            data.rules.start_units.iter().all(|u| u == "villager") && data.units.contains_key(SHIP)
        );
    }
}
