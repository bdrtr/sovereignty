//! The rail line played headless, through the player's controls: the first player's villagers,
//! half to each, build two stations on a row east of their town center — one beside it, one 60 m farther — and,
//! selected, lay rails between them with the wagon rail's button and a drag from the near
//! station's west corner to the far one's east. The near station trains two horse wagons; selected,
//! a right click on the far station gives them their route: load there, unload at the nearest
//! store writing to the main stock (the near station). The far station's store is filled to begin
//! with. Then: every wagon on the line at every frame, never two moving nearer than the rail gap,
//! and loads of 150 brought home. In a copy of `data/` where all of it is open from the start and
//! quick to build, the stock pays for it, and no region pays tax.

use std::path::Path;

use gizmo::core::input::mouse;
use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid, SelectMode, Selection};
use gizmo::simple::HeadlessFrames;
use gizmo::ui::UiPlugin;

use super::FRAME_DT;
use crate::app;
use crate::control::grid::{perform, Action};
use crate::sim::{
    self, Command, CommandKind, CommandQueue, PlayerId, Scenario, SimId, SimIndex, Stock,
};
use crate::view::{camera::RtsCamera, SimView};

const ME: PlayerId = PlayerId(0);
/// Where the stations stand: east of the town center, and how far apart, metres.
const NEAR_EAST: f32 = 16.0;
const APART: f32 = 60.0;
/// How long the villagers have to build the stations, and to lay the line, seconds.
const STATIONS_S: f32 = 40.0;
const RAILS_S: f32 = 60.0;
/// How long the wagons are trained, and how long they haul, seconds.
const TRAIN_S: f32 = 15.0;
const HAUL_S: f32 = 90.0;
/// What the far station holds to begin with: gold.
const FILLED: u64 = 1500;

pub(super) fn rails(dir: &Path) -> bool {
    let copy = match super::copy_data(dir) {
        Ok(copy) => copy,
        Err(e) => {
            tracing::error!("cannot copy the data for the test: {e}");
            return false;
        }
    };
    let edit = |file: &str, from: &str, to: &str| -> std::io::Result<()> {
        let path = copy.join(file);
        let text = std::fs::read_to_string(&path)?;
        if !text.contains(from) {
            return Err(std::io::Error::other(format!("{file} has no \"{from}\"")));
        }
        std::fs::write(&path, text.replacen(from, to, 1))
    };
    // No region tax: the gold counted is what the wagons bring.
    let written = edit("match.ron", "wood: 200, gold: 100", "wood: 2000, gold: 1000")
        .and_then(|()| edit("match.ron", "tax: 0.5,", "tax: 0.0,"))
        .and_then(|()| edit("buildings.ron", "age: Empire,\n        cost: (wood: 4, gold: 2),\n        hp: 150,\n        build_time: 6,", "age: Tribal,\n        cost: (wood: 4, gold: 2),\n        hp: 150,\n        build_time: 1,"))
        .and_then(|()| edit("buildings.ron", "age: Empire,\n        cost: (wood: 200, gold: 100),\n        hp: 1200,\n        build_time: 50,", "age: Tribal,\n        cost: (wood: 200, gold: 100),\n        hp: 1200,\n        build_time: 5,"))
        .and_then(|()| edit("units.ron", "age: Empire,\n        cost: (wood: 80, gold: 60),", "age: Tribal,\n        cost: (wood: 80, gold: 60),"))
        .and_then(|()| edit("units.ron", "rails: true,\n        // Section 2 gives no training time: the ox cart's (phase 4, 2026-12-06).\n        train_time: 30,", "rails: true,\n        train_time: 5,"));
    let ok = match written {
        Ok(()) => rails_run(&copy),
        Err(e) => {
            tracing::error!("cannot write the data for the test: {e}");
            false
        }
    };
    let _ = std::fs::remove_dir_all(&copy);
    ok
}

fn rails_run(dir: &Path) -> bool {
    let files = match app::load_data_from(dir) {
        Ok(files) => files,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    let scenario = Scenario::test_duel();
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

    // The two stations, by the villagers.
    let villagers = units(&run.world, "villager");
    let base = scenario.players[0].base;
    let near_at = Vec2::new(base.x + NEAR_EAST, base.y);
    let far_at = near_at + Vec2::new(APART, 0.0);
    let step = run
        .world
        .get_resource::<sim::SimClock>()
        .map_or(0, |c| c.step);
    if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
        // Half the villagers to each.
        let (first, second) = villagers.split_at(villagers.len() / 2);
        for (k, (at, crew)) in [(near_at, first), (far_at, second)].into_iter().enumerate() {
            queue.push(Command {
                player: ME,
                step: step + 1 + k as u64,
                kind: CommandKind::Build {
                    units: crew.to_vec(),
                    building: "station".into(),
                    at,
                },
            });
        }
    }
    frames(&mut run, STATIONS_S);
    let (Some(near), Some(far)) = (station(&run.world, near_at), station(&run.world, far_at))
    else {
        tracing::error!("rail line: the villagers did not build both stations");
        println!("rail line: the stations were NOT BUILT");
        return false;
    };

    // The rails: the button, and a drag along the row south of both stations.
    let (from, to, row) = {
        let grid = run
            .world
            .get_resource::<PlacementGrid>()
            .expect("the match set up");
        let rect = |at: Vec2| grid.footprint_at(Vec3::new(at.x, 0.0, at.y), (3, 3));
        let (a, b) = (rect(near_at), rect(far_at));
        let centre = |x: i32| {
            grid.centre_of(CellRect {
                x,
                z: a.z - 1,
                width: 1,
                depth: 1,
            })
        };
        let row: Vec<(i32, i32)> = (a.x..b.x + b.width as i32).map(|x| (x, a.z - 1)).collect();
        (centre(a.x), centre(b.x + b.width as i32 - 1), row)
    };
    select(&mut run, &villagers);
    perform(&mut run.world, &Action::Place("wagon_rail".into()), false);
    let dragged = drag(&mut run, from, to);
    frames(&mut run, RAILS_S);
    // Every cell of the row has rail, joined end to end (the drag may reach a cell past a corner).
    let laid = run.world.get_resource::<sim::Rails>().and_then(|r| {
        r.of(ME).map(|n| {
            (
                n.cells().count(),
                row.iter().all(|&c| n.has(c)) && n.route(row[0], row[row.len() - 1]).is_some(),
            )
        })
    });

    // Two wagons from the near station; selected, a right click on the far one.
    let step = run
        .world
        .get_resource::<sim::SimClock>()
        .map_or(0, |c| c.step);
    if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
        for k in 0..2 {
            queue.push(Command {
                player: ME,
                step: step + 1 + k,
                kind: CommandKind::Train {
                    building: near,
                    unit: "horse_wagon".into(),
                },
            });
        }
    }
    frames(&mut run, TRAIN_S);
    if let Some(e) = run
        .world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(far))
    {
        run.world.add_component(
            e,
            sim::Store {
                held: Stock {
                    gold: FILLED * sim::economy::MICRO,
                    ..Stock::default()
                },
            },
        );
    }
    let wagons = units(&run.world, "horse_wagon");
    select(&mut run, &wagons);
    let far_centre = Vec3::new(far_at.x, 0.0, far_at.y);
    let clicked = right_click(&mut run, far_centre);
    let gold = |world: &World| {
        world
            .get_resource::<sim::Stocks>()
            .map_or(0, |s| s.0[&ME].gold / sim::economy::MICRO)
    };
    let before = gold(&run.world);
    let gap = run
        .world
        .get_resource::<crate::data::GameData>()
        .map_or(0.0, |d| d.rules.rail_gap);
    let platforms: Vec<(i32, i32)> = [near, far]
        .iter()
        .filter_map(|&id| {
            run.world
                .get_resource::<SimIndex>()
                .and_then(|i| i.entity(id))
        })
        .filter_map(|e| sim::rails::platform(&run.world, e))
        .collect();
    let (mut off, mut closest) = (0usize, f32::MAX);
    for _ in 0..(HAUL_S / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
        let at: Vec<Vec3> = positions(&run.world, &wagons);
        let grid = run
            .world
            .get_resource::<PlacementGrid>()
            .expect("the match set up");
        off += at
            .iter()
            .filter(|p| !row.contains(&grid.cell_at(**p)))
            .count();
        // Two standing at one platform stand together.
        let platform = |p: &Vec3| platforms.contains(&grid.cell_at(*p));
        if at.len() == 2 && !platform(&at[0]) && !platform(&at[1]) {
            closest = closest.min(at[0].distance(at[1]));
        }
    }
    let brought = gold(&run.world) - before;
    let hauls = run.world.get_resource::<CommandQueue>().map_or(0, |q| {
        q.log
            .iter()
            .filter(|c| matches!(c.kind, CommandKind::Haul { .. }))
            .count()
    });
    // Then a line from the near station to the far one by the Line button and two taps.
    let line = line_by_taps(
        &mut run,
        &wagons,
        (near, Vec3::new(near_at.x, 0.0, near_at.y)),
        (far, far_centre),
    );
    let ok = dragged
        && laid.is_some_and(|(n, joined)| n >= row.len() && joined)
        && wagons.len() == 2
        && clicked
        && hauls == 1
        && off == 0
        && closest >= gap - 0.01
        && brought >= 150 * 4
        && brought % 150 == 0
        && line;
    if ok {
        tracing::info!(
            pieces = row.len(),
            brought,
            "rail line: laid by a drag, two wagons hauling on it"
        );
    } else {
        tracing::error!(
            dragged,
            ?laid,
            pieces = row.len(),
            wagons = wagons.len(),
            clicked,
            hauls,
            off,
            closest,
            brought,
            line,
            "rail line: not laid end to end, or the wagons left it, met, or brought nothing home"
        );
    }
    let laid = laid.map_or("NONE".to_string(), |(n, joined)| {
        format!(
            "{n} pieces{}",
            if joined {
                ", end to end"
            } else {
                ", NOT JOINED"
            }
        )
    });
    println!(
        "rail line: a drag between two stations laid {laid}; {} wagons hauled {brought} gold home in {HAUL_S} s (off the rails {off}, nearest two moving {closest:.1} m, the gap {gap} m)",
        wagons.len()
    );
    ok
}

/// `ME`'s units of `kind`, by id.
fn units(world: &World, kind: &str) -> Vec<SimId> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let sims = world.query::<&sim::SimUnit>();
    index
        .iter()
        .filter(|(_, e)| {
            sims.get(*e)
                .is_some_and(|u| u.owner == ME && u.kind == kind)
        })
        .map(|(id, _)| id)
        .collect()
}

fn positions(world: &World, units: &[SimId]) -> Vec<Vec3> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let transforms = world.query::<&Transform>();
    units
        .iter()
        .filter_map(|&id| {
            index
                .entity(id)
                .and_then(|e| transforms.get(e))
                .map(|t| t.position)
        })
        .collect()
}

/// `ME`'s finished station standing at `at`.
fn station(world: &World, at: Vec2) -> Option<SimId> {
    let index = world.get_resource::<SimIndex>()?;
    let buildings = world.query::<(&sim::SimBuilding, &Transform, Option<&sim::Construction>)>();
    let found = index.iter().find(|(_, e)| {
        buildings.get(*e).is_some_and(|(b, t, site)| {
            b.owner == ME
                && b.kind == "station"
                && site.is_none()
                && Vec2::new(t.position.x, t.position.z).distance(at) < 3.0
        })
    });
    found.map(|(id, _)| id)
}

fn frames(run: &mut HeadlessFrames, seconds: f32) {
    for _ in 0..(seconds / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
    }
}

/// The views of `units` become the selection.
/// With `units` selected, the command grid's Line button and a tap on each of two stores, `from`
/// then `to` (ids and centres): one Haul from the first to the second.
fn line_by_taps(
    run: &mut HeadlessFrames,
    units: &[SimId],
    from: (SimId, Vec3),
    to: (SimId, Vec3),
) -> bool {
    use gizmo::core::input::touch::TouchPhase;
    select(run, units);
    perform(&mut run.world, &Action::Line, false);
    if let Some(mut camera) = run.world.get_resource_mut::<RtsCamera>() {
        let mid = (from.1 + to.1) * 0.5;
        camera.look_at(Vec2::new(mid.x, mid.z));
    }
    run.frame(FRAME_DT, app::frame);
    for (id, (_, at)) in [(21, from), (22, to)] {
        let Some(p) = gizmo::pointer::world_to_screen(&run.world, at) else {
            tracing::error!(x = at.x, z = at.z, "a station to tap is not in view");
            return false;
        };
        run.input.on_touch(id, TouchPhase::Started, p.x, p.y);
        run.frame(FRAME_DT, app::frame);
        run.input.on_touch(id, TouchPhase::Ended, p.x, p.y);
        run.frame(FRAME_DT, app::frame);
    }
    frames(run, 0.2);
    let found = run.world.get_resource::<CommandQueue>().is_some_and(|q| {
        q.log.iter().any(|c| matches!(&c.kind, CommandKind::Haul { from: f, to: Some(t), .. } if *f == from.0 && *t == to.0))
    });
    if !found {
        tracing::error!(
            "the Line button and two taps on the stations gave no haul line between them"
        );
    }
    found
}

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

/// The camera over world `at`, and a right click there.
fn right_click(run: &mut HeadlessFrames, at: Vec3) -> bool {
    if let Some(mut camera) = run.world.get_resource_mut::<RtsCamera>() {
        camera.look_at(Vec2::new(at.x, at.z));
    }
    run.frame(FRAME_DT, app::frame);
    let Some(aim) = gizmo::pointer::world_to_screen(&run.world, at) else {
        tracing::error!(x = at.x, z = at.z, "the point to click is not in view");
        return false;
    };
    run.input.set_mouse_position(aim.x, aim.y);
    run.input.on_mouse_button_pressed(mouse::RIGHT);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_released(mouse::RIGHT);
    run.frame(FRAME_DT, app::frame);
    true
}
