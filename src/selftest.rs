//! `sovereignty --test`: plays without a window or GPU and exits non-zero on what it checks — or
//! when anything, engine or game, logged an error during the run.
//!
//! 1. **An empty match.** The test duel runs 60 s with no orders through the same frame the window
//!    runs: exactly 1200 steps, every unit alive, standing where it started, and drawn.
//! 2. **Determinism.** A scripted list of orders is played twice in fresh worlds; the two runs
//!    must end in the same state hash, and the ordered units must have walked to their target.

use gizmo::prelude::*;
use gizmo::simple::HeadlessFrames;

use crate::app;
use crate::data::GameData;
use crate::sim::{self, Command, CommandKind, CommandQueue, PlayerId, Scenario, UnitIndex, UnitId};
use crate::view::ViewIndex;

/// Frames are a 60th of a second, as in a window at 60 Hz.
const FRAME_DT: f32 = 1.0 / 60.0;
const EMPTY_MATCH_S: f32 = 60.0;

pub fn run() -> bool {
    let data = match app::load_data() {
        Ok(data) => data,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    let empty = empty_match(&data);
    let deterministic = determinism(&data);
    let passed = empty && deterministic;
    println!("sovereignty --test: empty match {}, determinism {} → {}", verdict(empty), verdict(deterministic), verdict(passed));
    passed
}

fn verdict(ok: bool) -> &'static str {
    if ok { "ok" } else { "FAILED" }
}

/// A started test duel in a headless runner.
fn headless_match(data: &GameData) -> Option<HeadlessFrames> {
    let mut world = World::new();
    if let Err(e) = app::start_match(&mut world, data.clone(), &Scenario::test_duel()) {
        tracing::error!("{e}");
        return None;
    }
    Some(HeadlessFrames::new(world))
}

fn positions(world: &World) -> Vec<(UnitId, Vec3)> {
    let Some(index) = world.get_resource::<UnitIndex>() else { return Vec::new() };
    let transforms = world.query::<&Transform>();
    index.iter().filter_map(|(id, e)| transforms.get(e).map(|t| (id, t.position))).collect()
}

fn empty_match(data: &GameData) -> bool {
    let Some(mut run) = headless_match(data) else { return false };
    let start = positions(&run.world);
    let frames = (EMPTY_MATCH_S / FRAME_DT).round() as u32;
    for _ in 0..frames {
        run.frame(FRAME_DT, app::frame);
    }
    let world = &run.world;
    let steps = world.get_resource::<sim::SimClock>().map_or(0, |c| c.step);
    let expected_steps = (EMPTY_MATCH_S * sim::HZ as f32).round() as u64;
    let end = positions(world);
    let views = world.get_resource::<ViewIndex>().map_or(0, |v| v.len());
    let drift = start.iter().zip(&end).map(|((_, a), (_, b))| a.distance(*b)).fold(0.0f32, f32::max);

    let mut ok = true;
    // Steps land within one of the expected count: the frame time is not a multiple of the step.
    if steps.abs_diff(expected_steps) > 1 {
        tracing::error!(steps, expected_steps, "the fixed step did not keep time");
        ok = false;
    }
    if end.len() != start.len() || start.is_empty() {
        tracing::error!(start = start.len(), end = end.len(), "units appeared or vanished without orders");
        ok = false;
    }
    if drift > 1e-4 {
        tracing::error!(drift, "units moved without orders");
        ok = false;
    }
    if views != end.len() {
        tracing::error!(views, units = end.len(), "not every unit is drawn");
        ok = false;
    }
    tracing::info!(steps, units = end.len(), views, drift, "empty match");
    ok
}

/// The orders both determinism runs play: player 0's first three units walk to the map's centre at
/// step 20, player 1's whole line-up elsewhere at step 40, and player 0 stops one of its walkers at step 200.
fn scripted_orders(world: &World) -> Vec<Command> {
    let index = world.get_resource::<UnitIndex>().expect("match started");
    let units = world.query::<&sim::SimUnit>();
    let of = |player: u8| -> Vec<UnitId> {
        index.iter().filter(|&(_, e)| units.get(e).is_some_and(|u| u.owner == PlayerId(player))).map(|(id, _)| id).collect()
    };
    let (p0, p1) = (of(0), of(1));
    vec![
        Command { player: PlayerId(0), step: 20, kind: CommandKind::Move { units: p0[..3].to_vec(), to: Vec2::ZERO } },
        Command { player: PlayerId(1), step: 40, kind: CommandKind::Move { units: p1.clone(), to: Vec2::new(20.0, -20.0) } },
        Command { player: PlayerId(0), step: 200, kind: CommandKind::Stop { units: vec![p0[2]] } },
    ]
}

/// How a scripted run ended.
struct RunEnd {
    hash: u64,
    positions: Vec<(UnitId, Vec3)>,
    applied: Vec<Command>,
}

/// Runs the scripted orders for `seconds` of frames.
fn scripted_run(data: &GameData, seconds: f32) -> Option<RunEnd> {
    let mut run = headless_match(data)?;
    let orders = scripted_orders(&run.world);
    let mut queue = run.world.get_resource_mut::<CommandQueue>().expect("match started");
    for order in orders {
        queue.push(order);
    }
    drop(queue);
    for _ in 0..(seconds / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
    }
    let applied = run.world.get_resource::<CommandQueue>().map(|q| q.log.clone()).unwrap_or_default();
    Some(RunEnd { hash: sim::state_hash(&run.world), positions: positions(&run.world), applied })
}

fn determinism(data: &GameData) -> bool {
    const SECONDS: f32 = 40.0;
    let (Some(a), Some(b)) = (scripted_run(data, SECONDS), scripted_run(data, SECONDS)) else { return false };
    let mut ok = true;
    if a.hash != b.hash {
        tracing::error!(first = a.hash, second = b.hash, "two runs of the same orders diverged");
        ok = false;
    }
    if a.applied.len() != 3 {
        tracing::error!(applied = a.applied.len(), "not every scripted order was applied");
        ok = false;
    }
    // Player 0's first two walkers reach the centre; the stopped one does not.
    let near_centre = a.positions.iter().take(2).all(|(_, p)| Vec2::new(p.x, p.z).length() < 3.0);
    if !near_centre {
        tracing::error!(positions = ?&a.positions[..3], "ordered units did not reach their target");
        ok = false;
    }
    tracing::info!(hash = a.hash, orders = a.applied.len(), "determinism");
    ok
}
