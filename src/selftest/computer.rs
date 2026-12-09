//! A computer opponent through the game's own frame, headless: the test duel as the window plays
//! it, the second player a computer player (`ai`), the first ordering nothing. In ten minutes the
//! computer must have reached the kingdom age with ten villagers or more and raised its drop-offs,
//! a house and a barracks, through the command queue alone. What it reached is printed.

use std::path::Path;

use gizmo::prelude::*;
use gizmo::simple::HeadlessFrames;
use gizmo::ui::UiPlugin;

use super::FRAME_DT;
use crate::ai::own::Own;
use crate::ai::AiPlayers;
use crate::app;
use crate::data::Age;
use crate::sim::{CommandQueue, PlayerId, Scenario};

const COMPUTER: PlayerId = PlayerId(1);
const MINUTES: u32 = 10;

pub(super) fn computer(dir: &Path) -> bool {
    let files = match app::load_data_from(dir) {
        Ok(files) => files,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    let mut world = World::new();
    world.insert_resource(WindowInfo {
        width: 1280.0,
        height: 720.0,
    });
    if let Err(e) = app::start_match(&mut world, files, &Scenario::test_duel()) {
        tracing::error!("{e}");
        return false;
    }
    let mut run = HeadlessFrames::new(world).add_plugin(UiPlugin);
    for _ in 0..(MINUTES as f32 * 60.0 / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
    }
    let world = &run.world;
    let Some(ai) = world
        .get_resource::<AiPlayers>()
        .and_then(|a| a.0.get(&COMPUTER).cloned())
    else {
        tracing::error!("computer opponent: the second player is not a computer player");
        return false;
    };
    let Some(own) = Own::of(world, COMPUTER, "villager") else {
        return false;
    };
    let orders = world
        .get_resource::<CommandQueue>()
        .map_or(0, |q| q.log.iter().filter(|c| c.player == COMPUTER).count());
    let mut kinds: Vec<&str> = own
        .buildings
        .iter()
        .filter(|b| b.finished)
        .map(|b| b.kind.as_str())
        .collect();
    kinds.sort_unstable();
    kinds.dedup();
    println!(
        "computer opponent ({}): {:?} age, {} villagers, {} soldiers, {orders} orders, pursuing {:?}; {}",
        ai.personality,
        own.age,
        own.villagers.len(),
        own.soldiers.len(),
        ai.priority,
        kinds.join(", ")
    );
    let mut ok = true;
    if own.age < Age::Kingdom {
        tracing::error!(age = ?own.age, "computer opponent: not in the kingdom age after ten minutes");
        ok = false;
    }
    if own.villagers.len() < 10 {
        tracing::error!(
            villagers = own.villagers.len(),
            "computer opponent: fewer than ten villagers after ten minutes"
        );
        ok = false;
    }
    let missing: Vec<&str> = ["lumber_camp", "mill", "mining_camp", "house", "barracks"]
        .into_iter()
        .filter(|k| !own.has(k))
        .collect();
    if !missing.is_empty() {
        tracing::error!(?missing, "computer opponent: buildings it did not raise");
        ok = false;
    }
    tracing::info!(age = ?own.age, villagers = own.villagers.len(), orders, "computer opponent");
    ok
}
