//! The river test map played headless: both starts stand on land; with the first player's
//! villagers selected, the bridge's button and a drag released over the water lay nothing, and a
//! drag from one bank to the other lays one bridge, as long as the crossing; the villagers build it
//! from the bank. Then the start, sent across, walks over it — not round by the ford, and never a
//! step into the water. In a copy of `data/` where the bridge needs no age and the stock pays for
//! it.

use std::path::Path;

use gizmo::ai::Surface;
use gizmo::core::input::mouse;
use gizmo::prelude::*;
use gizmo::rts::{SelectMode, Selection};
use gizmo::simple::HeadlessFrames;
use gizmo::ui::UiPlugin;

use super::FRAME_DT;
use crate::app;
use crate::control::grid::{perform, Action};
use crate::sim::{self, Command, CommandKind, CommandQueue, PlayerId, Scenario, SimId, SimIndex};
use crate::view::{camera::RtsCamera, SimView};

/// Where the bridge goes: across the river at this x, from this far north and south of its middle.
const BRIDGE_X: f32 = 20.0;
const DRAG_FROM: f32 = 9.0;
/// How long the villagers have to build it, seconds: its 45 with four at work, and the walk there.
const BRIDGE_S: f32 = 70.0;
/// How long the start has to cross, seconds, and how near the point they were sent to they end,
/// metres.
const CROSS_S: f32 = 45.0;
/// Where they are sent, from the bridge: east and south of it, out of the other start's way.
const FAR_BANK: Vec2 = Vec2::new(10.0, 16.0);
const ACROSS_NEAR: f32 = 10.0;

pub(super) fn river(dir: &Path) -> bool {
    let copy = match super::copy_data(dir) {
        Ok(copy) => copy,
        Err(e) => {
            tracing::error!("cannot copy the data for the test: {e}");
            return false;
        }
    };
    let (rules, buildings) = (copy.join("match.ron"), copy.join("buildings.ron"));
    let written = std::fs::read_to_string(&rules)
        .and_then(|text| {
            std::fs::write(
                &rules,
                text.replacen("wood: 200, gold: 100", "wood: 400, gold: 200", 1),
            )
        })
        .and_then(|()| std::fs::read_to_string(&buildings))
        .and_then(|text| {
            std::fs::write(
                &buildings,
                text.replacen(
                    "age: Kingdom,\n        cost: (wood: 150, gold: 75),",
                    "age: Tribal,\n        cost: (wood: 150, gold: 75),",
                    1,
                ),
            )
        });
    let ok = match written {
        Ok(()) => river_run(&copy),
        Err(e) => {
            tracing::error!("cannot write the data for the test: {e}");
            false
        }
    };
    let _ = std::fs::remove_dir_all(&copy);
    ok
}

fn river_run(dir: &Path) -> bool {
    let files = match app::load_data_from(dir) {
        Ok(files) => files,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    let scenario = Scenario::river_duel();
    let river = scenario
        .map
        .river
        .clone()
        .expect("the river map has a river");
    let mut world = World::new();
    world.insert_resource(WindowInfo {
        width: 1280.0,
        height: 720.0,
    });
    if let Err(e) = app::start_match_against(&mut world, files, &scenario, app::Opponents::Nobody) {
        tracing::error!("{e}");
        return false;
    }
    let mut run = HeadlessFrames::new(world).add_plugin(UiPlugin);
    run.frame(FRAME_DT, app::frame);
    let nav = scenario.map.nav_grid();
    let wet_start = units(&run.world, None)
        .iter()
        .filter(|(_, at)| nav.surface_at_world(*at) != Surface::Land)
        .count();

    // The villagers selected; the bridge's button; a drag that stops over the water, then one from
    // bank to bank.
    let mine: Vec<SimId> = units(&run.world, Some(PlayerId(0)))
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let villagers: Vec<SimId> = {
        let index = run
            .world
            .get_resource::<SimIndex>()
            .expect("the match set up");
        let sims = run.world.query::<&sim::SimUnit>();
        mine.iter()
            .copied()
            .filter(|&id| {
                index
                    .entity(id)
                    .and_then(|e| sims.get(e))
                    .is_some_and(|u| u.kind == "villager")
            })
            .collect()
    };
    let middle = river.middle_at(BRIDGE_X);
    let near = Vec3::new(BRIDGE_X, 0.0, middle + DRAG_FROM);
    select(&mut run, &villagers);
    perform(&mut run.world, &Action::Place("bridge".into()), false);
    let short = drag(&mut run, near, Vec3::new(BRIDGE_X, 0.0, middle));
    let laid_short = spans(&run.world);
    select(&mut run, &villagers);
    perform(&mut run.world, &Action::Place("bridge".into()), false);
    let long = drag(&mut run, near, Vec3::new(BRIDGE_X, 0.0, middle - DRAG_FROM));
    frames(&mut run, BRIDGE_S);
    let bridge = {
        let found = run
            .world
            .query::<(&sim::SimBuilding, &Transform, Option<&sim::Construction>)>()
            .iter()
            .find(|(b, _, _)| b.kind == "bridge")
            .map(|(b, t, site)| (t.position, b.footprint, site.is_none()));
        found
    };
    let bridge_ok = bridge.is_some_and(|(at, size, done)| {
        done && size.y > river.width && (at.x - BRIDGE_X).abs() < 3.0 && size.x == 4.0
    });

    // The whole start sent to the far bank, across and on a little, clear of the other base.
    let to = Vec2::new(BRIDGE_X + FAR_BANK.x, middle - FAR_BANK.y);
    let step = run
        .world
        .get_resource::<sim::SimClock>()
        .map_or(0, |c| c.step);
    if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
        queue.push(Command {
            player: PlayerId(0),
            step: step + 1,
            kind: CommandKind::Move {
                units: mine.clone(),
                to,
            },
        });
    }
    let (mut wet_steps, mut over_bridge, mut by_ford) = (0usize, 0usize, 0usize);
    for _ in 0..(CROSS_S / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
        for (_, at) in units(&run.world, Some(PlayerId(0))) {
            match nav.surface_at_world(at) {
                Surface::Shallow if (at.x - BRIDGE_X).abs() < 3.0 => over_bridge += 1,
                Surface::Ford => by_ford += 1,
                Surface::Land => {}
                _ => wet_steps += 1,
            }
        }
    }
    let across = units(&run.world, Some(PlayerId(0)))
        .iter()
        .filter(|(_, at)| Vec2::new(at.x, at.z).distance(to) <= ACROSS_NEAR)
        .count();
    let (span_commands, line_commands) =
        run.world
            .get_resource::<CommandQueue>()
            .map_or((0, 0), |q| {
                (
                    q.log
                        .iter()
                        .filter(|c| matches!(c.kind, CommandKind::BuildSpan { .. }))
                        .count(),
                    q.log
                        .iter()
                        .filter(|c| matches!(c.kind, CommandKind::BuildLine { .. }))
                        .count(),
                )
            });
    let ok = wet_start == 0
        && short
        && long
        && laid_short == 0
        && span_commands == 1
        && line_commands == 0
        && bridge_ok
        && wet_steps == 0
        && over_bridge > 0
        && by_ford == 0
        && across == mine.len();
    if ok {
        tracing::info!(
            units = across,
            "river map: a bridge laid by a drag, built, and the start across it"
        );
    } else {
        tracing::error!(
            wet_start,
            laid_short,
            span_commands,
            line_commands,
            ?bridge,
            wet_steps,
            over_bridge,
            by_ford,
            across,
            sent = mine.len(),
            "river map: no bridge laid from bank to bank, or the start did not cross by it"
        );
    }
    let built = match bridge {
        Some((_, size, true)) => format!("{} m long, built from the bank", size.y),
        Some((_, _, false)) => "NOT FINISHED".into(),
        None => "NOT LAID".into(),
    };
    println!(
        "river map: a drag stopping on the water laid {laid_short}, one from bank to bank a bridge {built}; {across}/{} units crossed by it ({over_bridge} unit-frames over the river, by the ford {by_ford}, in the water {wet_steps})",
        mine.len()
    );
    ok
}

/// Where everyone's (or `owner`'s) units stand, by id.
fn units(world: &World, owner: Option<PlayerId>) -> Vec<(SimId, Vec3)> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let (transforms, sims) = (world.query::<&Transform>(), world.query::<&sim::SimUnit>());
    index
        .iter()
        .filter(|(_, e)| {
            sims.get(*e)
                .is_some_and(|u| owner.is_none_or(|o| u.owner == o))
        })
        .filter_map(|(id, e)| transforms.get(e).map(|t| (id, t.position)))
        .collect()
}

fn spans(world: &World) -> usize {
    world
        .query::<&sim::SimBuilding>()
        .iter()
        .filter(|b| b.kind == "bridge")
        .count()
}

fn frames(run: &mut HeadlessFrames, seconds: f32) {
    for _ in 0..(seconds / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
    }
}

/// The views of `units` become the selection.
fn select(run: &mut HeadlessFrames, units: &[SimId]) {
    let views: Vec<Entity> = run
        .world
        .query::<(Entity, &SimView)>()
        .iter()
        .filter(|(_, v)| units.contains(&v.id))
        .map(|(e, _)| e)
        .collect();
    if let Some(mut selection) = run.world.get_resource_mut::<Selection>() {
        selection.apply(&views, SelectMode::Replace);
    }
}

/// The camera over the middle of `from` and `to`, and a drag with the left button from one to the
/// other. False when either is not in view.
fn drag(run: &mut HeadlessFrames, from: Vec3, to: Vec3) -> bool {
    if let Some(mut camera) = run.world.get_resource_mut::<RtsCamera>() {
        let mid = (from + to) * 0.5;
        camera.look_at(Vec2::new(mid.x, mid.z));
    }
    run.frame(FRAME_DT, app::frame);
    let (Some(a), Some(b)) = (
        gizmo::pointer::world_to_screen(&run.world, from),
        gizmo::pointer::world_to_screen(&run.world, to),
    ) else {
        tracing::error!(?from, ?to, "the drag is not in view");
        return false;
    };
    run.input.set_mouse_position(a.x, a.y);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_pressed(mouse::LEFT);
    run.frame(FRAME_DT, app::frame);
    run.input.set_mouse_position(b.x, b.y);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_released(mouse::LEFT);
    run.frame(FRAME_DT, app::frame);
    true
}
