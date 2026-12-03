//! The coast test map played headless: both starts stand on land; the first player's whole start,
//! sent out into the deep sea, walks to the shore and no farther, never a step on water; a house
//! ordered on the water is not laid; and the villagers there build a harbour on the shore, half on
//! the water, without a step into it.

use std::path::Path;

use gizmo::ai::{NavGrid, Surface};
use gizmo::prelude::*;
use gizmo::simple::HeadlessFrames;
use gizmo::ui::UiPlugin;

use super::FRAME_DT;
use crate::app;
use crate::sim::{self, Command, CommandKind, CommandQueue, PlayerId, Scenario, SimIndex, SimId};

/// How long the start walks toward the sea, seconds: from the base to the shore, some 50 m, and
/// time to stand there.
const WALK_S: f32 = 40.0;
/// How near the shore the walkers end, metres: they went as far as the land goes.
const SHORE_REACH: f32 = 8.0;
/// How long the villagers have to build the harbour, seconds: its 40 s with a few at work, and the
/// walk to its site.
const HARBOUR_S: f32 = 60.0;

/// Where everything stands, by id: units, buildings, resource nodes.
fn standing(world: &World) -> Vec<(SimId, Vec3, bool)> {
    let Some(index) = world.get_resource::<SimIndex>() else { return Vec::new() };
    let (transforms, units) = (world.query::<&Transform>(), world.query::<&sim::SimUnit>());
    index.iter().filter_map(|(id, e)| transforms.get(e).map(|t| (id, t.position, units.get(e).is_some()))).collect()
}

fn on_water(nav: &NavGrid, at: Vec3) -> bool {
    nav.surface_at_world(at) != Surface::Land
}

pub(super) fn coast(dir: &Path) -> bool {
    let files = match app::load_data_from(dir) {
        Ok(files) => files,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    let scenario = Scenario::coast_duel();
    let mut world = World::new();
    world.insert_resource(WindowInfo { width: 1280.0, height: 720.0 });
    if let Err(e) = app::start_match(&mut world, files, &scenario) {
        tracing::error!("{e}");
        return false;
    }
    let mut run = HeadlessFrames::new(world).add_plugin(UiPlugin);
    run.frame(FRAME_DT, app::frame);

    // The map's own ground, cell by cell, as the match's pathfinding has it.
    let nav = scenario.map.nav_grid();
    let wet_start = standing(&run.world).into_iter().filter(|(_, at, _)| on_water(&nav, *at)).count();

    // The first player's start, all of it, sent to a point in the deep sea before their base; and
    // a house ordered on the shallows (it would have stood on its own ground: this is a dry
    // building's).
    let base = scenario.players[0].base;
    let sea = scenario.map.sea.expect("the coast map has a sea");
    let out = Vec2::new(sea.deep_at(base.y) + 10.0, base.y);
    let mine: Vec<SimId> = {
        let units = run.world.query::<&sim::SimUnit>();
        let index = run.world.get_resource::<SimIndex>().expect("the match set up");
        index.iter().filter(|(_, e)| units.get(*e).is_some_and(|u| u.owner == PlayerId(0))).map(|(id, _)| id).collect()
    };
    let wet_house = Vec2::new(sea.shore_at(base.y) + 4.0, base.y);
    let step = run.world.get_resource::<sim::SimClock>().map_or(0, |c| c.step);
    if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
        // The house first, by the villagers among them, who are then sent on with the rest.
        queue.push(Command { player: PlayerId(0), step: step + 1, kind: CommandKind::Build { units: mine.clone(), building: "house".into(), at: wet_house } });
        queue.push(Command { player: PlayerId(0), step: step + 2, kind: CommandKind::Move { units: mine.clone(), to: out } });
    }
    let mut wet_steps = 0usize;
    for _ in 0..(WALK_S / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
        wet_steps += standing(&run.world).iter().filter(|(_, at, unit)| *unit && on_water(&nav, *at)).count();
    }
    let ends: Vec<Vec3> = standing(&run.world).into_iter().filter(|(id, _, _)| mine.contains(id)).map(|(_, at, _)| at).collect();
    let farthest = ends.iter().map(|at| sea.shore_at(at.z) - at.x).fold(0.0f32, f32::max);
    let houses_on_water = {
        let buildings = run.world.query::<(&sim::SimBuilding, &Transform)>();
        buildings.iter().filter(|(_, t)| on_water(&nav, t.position)).count()
    };

    // A harbour on the shore where they stand, built by the villagers among them.
    let site = Vec2::new(sea.shore_at(ends[0].z), ends[0].z);
    let step = run.world.get_resource::<sim::SimClock>().map_or(0, |c| c.step);
    if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
        queue.push(Command { player: PlayerId(0), step: step + 1, kind: CommandKind::Build { units: mine.clone(), building: "harbour".into(), at: site } });
    }
    for _ in 0..(HARBOUR_S / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
        wet_steps += standing(&run.world).iter().filter(|(_, at, unit)| *unit && on_water(&nav, *at)).count();
    }
    let harbour = {
        let buildings = run.world.query::<(&sim::SimBuilding, &Transform, Option<&sim::Construction>)>();
        buildings.iter().find(|(b, _, _)| b.kind == "harbour").map(|(_, t, site)| (t.position, site.is_none()))
    };
    let harbour_ok = harbour.is_some_and(|(at, done)| done && on_water(&nav, at + Vec3::X * 2.0) && !on_water(&nav, at - Vec3::X * 2.0));

    let ok = wet_start == 0 && wet_steps == 0 && houses_on_water == 0 && ends.len() == mine.len() && farthest <= SHORE_REACH && harbour_ok;
    if ok {
        tracing::info!(units = ends.len(), farthest, "coast map: the start walked to the shore, stayed on land and built a harbour");
    } else {
        tracing::error!(wet_start, wet_steps, houses_on_water, units = ends.len(), sent = mine.len(), farthest, ?harbour, "coast map: something stood on water, the walkers stopped short of the shore, or no harbour stands on it");
    }
    let built = match harbour {
        Some((_, true)) => "built on the shore",
        Some((_, false)) => "NOT FINISHED",
        None => "NOT LAID",
    };
    println!("coast map: {} units walked to the shore, {farthest:.1} m from it at most; on water at the start {wet_start}, on the way {wet_steps}, buildings on water {houses_on_water}; a harbour {built}", ends.len());
    ok
}
