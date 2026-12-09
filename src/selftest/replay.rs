//! A match kept as a replay and watched again, through the game's own frame, headless: the test duel
//! against a computer opponent for three minutes, then the player surrenders. The match has a
//! winner, so its replay is written to the replay folder (a temporary one here); read back from the
//! file, it is watched at ×4 — in a quarter of the frames, every checkpoint matching, the surrender
//! and the computer's win played again from the commands alone, and the watcher's own order not
//! taken — and ends in the state the match ended in.

use std::path::Path;

use gizmo::prelude::*;
use gizmo::simple::HeadlessFrames;
use gizmo::ui::UiPlugin;

use super::FRAME_DT;
use crate::app::{self, replays};
use crate::sim::replay::{self, Watching};
use crate::sim::{self, Command, CommandKind, CommandQueue, Outcome, PlayerId, Scenario, SimClock};
use crate::view::Pace;

const PLAYER: PlayerId = PlayerId(0);
const COMPUTER: PlayerId = PlayerId(1);
const MINUTES: f32 = 3.0;
const SPEED: u32 = 4;

pub(super) fn replay(dir: &Path) -> bool {
    let folder = std::env::temp_dir().join(format!("sovereignty-replays-{}", std::process::id()));
    let ok = played_and_watched(dir, &folder);
    std::fs::remove_dir_all(&folder).ok();
    ok
}

fn played_and_watched(dir: &Path, folder: &Path) -> bool {
    let load = || {
        app::load_data_from(dir)
            .map_err(|e| tracing::error!("{e}"))
            .ok()
    };
    // The match, played and given up.
    let Some(files) = load() else { return false };
    let mut world = World::new();
    world.insert_resource(WindowInfo {
        width: 1280.0,
        height: 720.0,
    });
    if let Err(e) = app::start_match(&mut world, files, &Scenario::test_duel()) {
        tracing::error!("{e}");
        return false;
    }
    world.insert_resource(replays::ReplayFolder(folder.to_path_buf()));
    let mut run = HeadlessFrames::new(world).add_plugin(UiPlugin);
    let mut frames = 0u64;
    while frames < (MINUTES * 60.0 / FRAME_DT) as u64 {
        run.frame(FRAME_DT, app::frame);
        frames += 1;
    }
    let step = run.world.get_resource::<SimClock>().map_or(0, |c| c.step);
    if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
        queue.push(Command {
            player: PLAYER,
            step,
            kind: CommandKind::Surrender,
        });
    }
    while replay::recorded(&run.world).is_some() && frames < (MINUTES * 60.0 / FRAME_DT) as u64 + 60
    {
        run.frame(FRAME_DT, app::frame);
        frames += 1;
    }
    let (end, end_step) = (
        sim::state_hash(&run.world),
        run.world.get_resource::<SimClock>().map_or(0, |c| c.step),
    );
    let winner = run.world.get_resource::<Outcome>().and_then(|o| o.winner);
    let kept: Vec<_> = std::fs::read_dir(folder)
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    let [path] = kept.as_slice() else {
        tracing::error!(
            kept = kept.len(),
            ?winner,
            "replay: the match's end did not keep exactly one replay"
        );
        return false;
    };
    let recorded = match replays::load(path) {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("replay: the kept replay does not read back: {e}");
            return false;
        }
    };
    let commands = recorded.commands.len();

    // Watched again, at ×4, the watcher ordering their units about.
    let Some(files) = load() else { return false };
    let mut world = World::new();
    world.insert_resource(WindowInfo {
        width: 1280.0,
        height: 720.0,
    });
    if let Err(e) = app::watch_replay(&mut world, files, recorded) {
        tracing::error!("{e}");
        return false;
    }
    world.insert_resource(Pace {
        speed: SPEED,
        paused: false,
    });
    let mut run = HeadlessFrames::new(world).add_plugin(UiPlugin);
    let mut watched = 0u64;
    while replay::steps_left(&run.world).is_some_and(|left| left > 0) && watched < frames {
        if watched == 600 {
            if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
                queue.push(Command {
                    player: PLAYER,
                    step: 0,
                    kind: CommandKind::Stop { units: Vec::new() },
                });
            }
        }
        run.frame(FRAME_DT, app::frame);
        watched += 1;
    }
    let world = &run.world;
    let diverged = world.get_resource::<Watching>().and_then(|w| w.diverged());
    let applied = world
        .get_resource::<CommandQueue>()
        .map_or(0, |q| q.log.len());
    let again = world.get_resource::<Outcome>().and_then(|o| o.winner);
    let (hash, step) = (
        sim::state_hash(world),
        world.get_resource::<SimClock>().map_or(0, |c| c.step),
    );
    println!(
        "replay: {} steps, {commands} orders kept in {}; watched at ×{SPEED} in {watched} frames of {frames}, the winner {again:?}",
        end_step,
        path.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()),
    );
    let mut ok = true;
    let mut fail = |what: String| {
        tracing::error!("replay: {what}");
        ok = false;
    };
    if winner != Some(COMPUTER) || again != winner {
        fail(format!(
            "the match was won by {winner:?}, watched again by {again:?}"
        ));
    }
    if let Some(wrong) = diverged {
        fail(format!("{wrong}"));
    }
    if (hash, step) != (end, end_step) {
        fail(format!("watched to step {step} with state {hash:016x}, the match ended at step {end_step} with {end:016x}"));
    }
    if applied != commands {
        fail(format!(
            "{applied} orders applied watching, {commands} recorded: the watcher's own was taken"
        ));
    }
    if watched.abs_diff(frames / u64::from(SPEED)) > 2 {
        fail(format!("×{SPEED} took {watched} frames for {frames}"));
    }
    ok
}
