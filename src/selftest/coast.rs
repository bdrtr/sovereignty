//! The coast test map played headless: both starts stand on land; the first player's whole start,
//! sent out into the deep sea, walks to the shore and no farther, never a step on water; a house
//! ordered on the water is not laid; and the villagers there build a harbour on the shore, half on
//! the water, without a step into it. Then, in a copy of `data/` with the wood for it, the harbour
//! trains a transport; a right click on it with the start selected takes them aboard, and a right
//! click on the shore farther down with the transport selected puts them ashore there.

use std::path::Path;

use gizmo::ai::{NavGrid, Surface};
use gizmo::core::input::mouse;
use gizmo::prelude::*;
use gizmo::rts::{SelectMode, Selection};
use gizmo::simple::HeadlessFrames;
use gizmo::ui::UiPlugin;

use super::FRAME_DT;
use crate::app;
use crate::sim::{self, Command, CommandKind, CommandQueue, PlayerId, Scenario, SimId, SimIndex};
use crate::view::{camera::RtsCamera, SimView};

/// How long the start walks toward the sea, seconds: from the base to the shore, some 50 m, and
/// time to stand there.
const WALK_S: f32 = 40.0;
/// How near the shore the walkers end, metres: they went as far as the land goes.
const SHORE_REACH: f32 = 8.0;
/// How long the villagers have to build the harbour, seconds: its 40 s with a few at work, and the
/// walk to its site.
const HARBOUR_S: f32 = 60.0;
/// The starting wood in the copy of `data/`: the harbour's 150 and a transport's 125, with room.
const WOOD: &str = "wood: 400";
/// How long the harbour has to train the transport, seconds: its 35.
const TRANSPORT_S: f32 = 40.0;
/// How long the start has to board, seconds: the transport comes in, they walk to it.
const BOARD_S: f32 = 25.0;
/// How far down the coast the transport lands them, metres, and how long it has to, seconds: the
/// sail there, and ten units ashore in five.
const LANDING_DOWN: f32 = 30.0;
const LANDING_S: f32 = 30.0;
/// How near the point clicked those landed stand, metres.
const LANDED_NEAR: f32 = 12.0;

/// Where everything of the land stands, by id: units, buildings, resource nodes — not the fish,
/// which lie on the water.
fn standing(world: &World) -> Vec<(SimId, Vec3, bool)> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let (transforms, units, nodes) = (
        world.query::<&Transform>(),
        world.query::<&sim::SimUnit>(),
        world.query::<&sim::SimResource>(),
    );
    index
        .iter()
        .filter(|(_, e)| nodes.get(*e).is_none_or(|n| !n.afloat))
        .filter_map(|(id, e)| {
            transforms
                .get(e)
                .map(|t| (id, t.position, units.get(e).is_some()))
        })
        .collect()
}

fn on_water(nav: &NavGrid, at: Vec3) -> bool {
    nav.surface_at_world(at) != Surface::Land
}

pub(super) fn coast(dir: &Path) -> bool {
    let copy = match super::copy_data(dir) {
        Ok(copy) => copy,
        Err(e) => {
            tracing::error!("cannot copy the data for the test: {e}");
            return false;
        }
    };
    let rules = copy.join("match.ron");
    let written = std::fs::read_to_string(&rules)
        .and_then(|text| std::fs::write(&rules, text.replacen("wood: 200", WOOD, 1)));
    let ok = match written {
        Ok(()) => coast_run(&copy),
        Err(e) => {
            tracing::error!("cannot write the data for the test: {e}");
            false
        }
    };
    let _ = std::fs::remove_dir_all(&copy);
    ok
}

fn coast_run(dir: &Path) -> bool {
    let files = match app::load_data_from(dir) {
        Ok(files) => files,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    let scenario = Scenario::coast_duel();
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

    // The map's own ground, cell by cell, as the match's pathfinding has it.
    let nav = scenario.map.nav_grid();
    let wet_start = standing(&run.world)
        .into_iter()
        .filter(|(_, at, _)| on_water(&nav, *at))
        .count();

    // The first player's start, all of it, sent to a point in the deep sea before their base; and
    // a house ordered on the shallows (it would have stood on its own ground: this is a dry
    // building's).
    let base = scenario.players[0].base;
    let sea = scenario.map.sea.expect("the coast map has a sea");
    let out = Vec2::new(sea.deep_at(base.y) + 10.0, base.y);
    let mine: Vec<SimId> = {
        let units = run.world.query::<&sim::SimUnit>();
        let index = run
            .world
            .get_resource::<SimIndex>()
            .expect("the match set up");
        index
            .iter()
            .filter(|(_, e)| units.get(*e).is_some_and(|u| u.owner == PlayerId(0)))
            .map(|(id, _)| id)
            .collect()
    };
    let wet_house = Vec2::new(sea.shore_at(base.y) + 4.0, base.y);
    let step = run
        .world
        .get_resource::<sim::SimClock>()
        .map_or(0, |c| c.step);
    if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
        // The house first, by the villagers among them, who are then sent on with the rest.
        queue.push(Command {
            player: PlayerId(0),
            step: step + 1,
            kind: CommandKind::Build {
                units: mine.clone(),
                building: "house".into(),
                at: wet_house,
            },
        });
        queue.push(Command {
            player: PlayerId(0),
            step: step + 2,
            kind: CommandKind::Move {
                units: mine.clone(),
                to: out,
            },
        });
    }
    let mut wet_steps = 0usize;
    for _ in 0..(WALK_S / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
        wet_steps += standing(&run.world)
            .iter()
            .filter(|(_, at, unit)| *unit && on_water(&nav, *at))
            .count();
    }
    let ends: Vec<Vec3> = standing(&run.world)
        .into_iter()
        .filter(|(id, _, _)| mine.contains(id))
        .map(|(_, at, _)| at)
        .collect();
    let farthest = ends
        .iter()
        .map(|at| sea.shore_at(at.z) - at.x)
        .fold(0.0f32, f32::max);
    let houses_on_water = {
        let buildings = run.world.query::<(&sim::SimBuilding, &Transform)>();
        buildings
            .iter()
            .filter(|(_, t)| on_water(&nav, t.position))
            .count()
    };

    // A harbour on the shore before the base, between its fish, built by the villagers among them:
    // where the shore slants, a metre or two out from it, to have half its ground on the water.
    let site = {
        let grid = run
            .world
            .get_resource::<gizmo::rts::PlacementGrid>()
            .expect("the match set up");
        (0..6)
            .map(|k| Vec2::new(sea.shore_at(base.y) + k as f32, base.y))
            .find(|p| {
                grid.fits(
                    grid.footprint_at(Vec3::new(p.x, 0.0, p.y), (4, 4)),
                    gizmo::rts::Footing::Shore,
                )
            })
            .unwrap_or(Vec2::new(sea.shore_at(base.y), base.y))
    };
    let step = run
        .world
        .get_resource::<sim::SimClock>()
        .map_or(0, |c| c.step);
    if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
        queue.push(Command {
            player: PlayerId(0),
            step: step + 1,
            kind: CommandKind::Build {
                units: mine.clone(),
                building: "harbour".into(),
                at: site,
            },
        });
    }
    for _ in 0..(HARBOUR_S / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
        wet_steps += standing(&run.world)
            .iter()
            .filter(|(_, at, unit)| *unit && on_water(&nav, *at))
            .count();
    }
    let harbour = {
        let buildings = run
            .world
            .query::<(&sim::SimBuilding, &Transform, Option<&sim::Construction>)>();
        buildings
            .iter()
            .find(|(b, _, _)| b.kind == "harbour")
            .map(|(_, t, site)| (t.position, site.is_none()))
    };
    // Its water half out on the water and its land half on land, three metres out each way (a
    // cell's width short of its 4 m: the shore may run through the cell beside the centre).
    let harbour_ok = harbour.is_some_and(|(at, done)| {
        done && on_water(&nav, at + Vec3::X * 3.0) && !on_water(&nav, at - Vec3::X * 3.0)
    });

    let landed = harbour_ok && landing(&mut run, &nav, &mine);
    let ok = wet_start == 0
        && wet_steps == 0
        && houses_on_water == 0
        && ends.len() == mine.len()
        && farthest <= SHORE_REACH
        && harbour_ok
        && landed;
    if ok {
        tracing::info!(
            units = ends.len(),
            farthest,
            "coast map: the start walked to the shore, stayed on land and built a harbour"
        );
    } else {
        tracing::error!(wet_start, wet_steps, houses_on_water, units = ends.len(), sent = mine.len(), farthest, ?harbour, "coast map: something stood on water, the walkers stopped short of the shore, or no harbour stands on it");
    }
    let built = match harbour {
        Some((_, true)) => "built on the shore",
        Some((_, false)) => "NOT FINISHED",
        None => "NOT LAID",
    };
    let landed = if landed {
        "a transport took them aboard and landed them down the coast"
    } else {
        "the landing FAILED"
    };
    println!(
        "coast map: {} units walked to the shore, {farthest:.1} m from it at most; on water at the start {wet_start}, on the way {wet_steps}, buildings on water {houses_on_water}; a harbour {built}; {landed}",
        ends.len()
    );
    ok
}

/// The harbour trains a transport; the start (`mine`, those it takes) boards it by a right click on
/// it, and lands by a right click on the shore down the coast with the transport selected: one
/// Board and one Unload command, everyone aboard and then everyone ashore near the click, on land.
fn landing(run: &mut HeadlessFrames, nav: &NavGrid, mine: &[SimId]) -> bool {
    let found = {
        let index = run
            .world
            .get_resource::<SimIndex>()
            .expect("the match set up");
        let buildings = run.world.query::<&sim::SimBuilding>();
        let harbour = index
            .iter()
            .find(|(_, e)| {
                buildings
                    .get(*e)
                    .is_some_and(|b| b.kind == "harbour" && b.owner == PlayerId(0))
            })
            .map(|(id, _)| id);
        harbour
    };
    let Some(harbour) = found else { return false };
    let step = run
        .world
        .get_resource::<sim::SimClock>()
        .map_or(0, |c| c.step);
    if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
        queue.push(Command {
            player: PlayerId(0),
            step: step + 1,
            kind: CommandKind::Train {
                building: harbour,
                unit: "transport".into(),
            },
        });
    }
    frames(run, TRANSPORT_S);
    let ship = {
        let units = run.world.query::<(Entity, &sim::SimUnit, &Transform)>();
        let found = units
            .iter()
            .find(|(_, u, _)| u.owner == PlayerId(0) && u.kind == "transport")
            .map(|(e, u, t)| (e, u.id, t.position));
        found
    };
    let Some((ship, ship_id, ship_at)) = ship else {
        tracing::error!("the harbour trained no transport");
        return false;
    };
    // The start, those it takes, selected; a right click on the transport.
    let data = run
        .world
        .get_resource::<crate::data::GameData>()
        .map(|d| d.clone())
        .expect("the match set up");
    let passengers: Vec<SimId> = {
        let index = run
            .world
            .get_resource::<SimIndex>()
            .expect("the match set up");
        let units = run.world.query::<&sim::SimUnit>();
        let taken: Vec<SimId> = mine
            .iter()
            .copied()
            .filter(|&id| {
                index
                    .entity(id)
                    .and_then(|e| units.get(e))
                    .is_some_and(|u| sim::transport::holds(&data, "transport", &u.kind))
            })
            .collect();
        taken.into_iter().take(10).collect()
    };
    select(run, &passengers);
    if !right_click(run, ship_at) {
        return false;
    }
    frames(run, BOARD_S);
    let aboard = sim::garrison::filled(&run.world, ship).map_or(0, |(n, _)| n) as usize;
    // The transport selected; a right click on the land behind the shore down the coast.
    let sea = Scenario::coast_duel()
        .map
        .sea
        .expect("the coast map has a sea");
    let z = ship_at.z - LANDING_DOWN;
    let point = Vec3::new(sea.shore_at(z) - 3.0, 0.0, z);
    select(run, &[ship_id]);
    if !right_click(run, point) {
        return false;
    }
    frames(run, LANDING_S);
    let ashore: Vec<Vec3> = {
        let index = run
            .world
            .get_resource::<SimIndex>()
            .expect("the match set up");
        let transforms = run.world.query::<&Transform>();
        passengers
            .iter()
            .filter_map(|&id| {
                index
                    .entity(id)
                    .and_then(|e| transforms.get(e))
                    .map(|t| t.position)
            })
            .collect()
    };
    let near = ashore
        .iter()
        .filter(|p| {
            nav.surface_at_world(**p) == Surface::Land
                && Vec2::new(p.x, p.z).distance(Vec2::new(point.x, point.z)) <= LANDED_NEAR
        })
        .count();
    let (boards, unloads) = run
        .world
        .get_resource::<CommandQueue>()
        .map_or((0, 0), |q| {
            (
                q.log
                    .iter()
                    .filter(|c| matches!(c.kind, CommandKind::Board { .. }))
                    .count(),
                q.log
                    .iter()
                    .filter(|c| matches!(c.kind, CommandKind::Unload { .. }))
                    .count(),
            )
        });
    let ok = boards == 1
        && unloads == 1
        && !passengers.is_empty()
        && aboard == passengers.len()
        && near == passengers.len();
    if ok {
        tracing::info!(
            passengers = passengers.len(),
            "coast map: boarded and landed by right clicks"
        );
    } else {
        tracing::error!(
            boards,
            unloads,
            passengers = passengers.len(),
            aboard,
            ashore = ashore.len(),
            near,
            "coast map: the start did not board the transport and land down the coast"
        );
    }
    ok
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
