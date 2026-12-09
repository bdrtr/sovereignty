//! An attack the player does not see, told: the test duel with its HUD, in Turkish, the camera over
//! the rival's half of the map, the player's town center losing health as if struck. The HUD must
//! say "Üssün saldırı altında!" ("Your base is under attack!") under the sovereignty bar and show
//! the edge arrow; a click on the arrow takes the camera to the fight, and with the fight on the
//! screen the arrow goes. (What strikes does not matter to the HUD: the alerts read health lost.)
//! Every word the HUD asked for on the way must be in the tables.

use std::path::Path;

use gizmo::prelude::*;

use super::{click_node, headless_match, FRAME_DT};
use crate::sim::{self, Health, PlayerId, SimBuilding, TOWN_CENTER};
use crate::view::alerts::Alerts;
use crate::view::camera::RtsCamera;
use crate::{app, hud, lang};

/// How long the HUD may take to say so, seconds.
const WITHIN_S: f32 = 2.0;

pub(super) fn attack(dir: &Path) -> bool {
    let Some(mut run) = headless_match(dir) else {
        return false;
    };
    run.world.insert_resource(lang::locale("tr"));
    let map = sim::Scenario::test_duel().map;
    hud::spawn(&mut run.world, hud::Fonts::NONE, &map);
    let centre = run
        .world
        .query::<(Entity, &SimBuilding, &Transform)>()
        .iter()
        .find(|(_, b, _)| b.owner == PlayerId(0) && b.kind == TOWN_CENTER)
        .map(|(e, _, t)| (e, Vec2::new(t.position.x, t.position.z)));
    let Some((building, centre)) = centre else {
        tracing::error!("attack alert: the player has no town center");
        return false;
    };
    if let Some(mut camera) = run.world.get_resource_mut::<RtsCamera>() {
        camera.look_at(-centre);
    }
    let mut told = (None, None);
    let mut frames = 0;
    while frames < (WITHIN_S / FRAME_DT) as u32 {
        if let Some(mut health) = run.world.query_mut::<&mut Health>().get_mut(building) {
            health.hp -= 1.0;
        }
        run.frame(FRAME_DT, app::frame);
        frames += 1;
        told = hud::attack_warning(&run.world);
        if told.0.is_some() && told.1.is_some() {
            break;
        }
    }
    let (said, arrow) = told;
    let alert = run.world.get_resource::<Alerts>().and_then(|a| a.latest());
    let mut ok = true;
    let mut fail = |what: String| {
        tracing::error!("attack alert: {what}");
        ok = false;
    };
    let base = lang::text(&run.world, "attack.base");
    if said.as_deref() != Some(base.as_str())
        || base == lang::text(&World::new(), "attack.base")
        || alert.is_none_or(|a| !a.base)
    {
        fail(format!(
            "an attack at the base off the screen was said as {said:?} (the alert {alert:?})"
        ));
    }
    let Some(arrow) = arrow else {
        fail("no edge arrow pointed to it".into());
        return ok;
    };
    if !click_node(&mut run, arrow) {
        fail("the arrow could not be clicked".into());
        return ok;
    }
    let focus = run.world.get_resource::<RtsCamera>().map(|c| c.focus);
    let latest = run.world.get_resource::<Alerts>().and_then(|a| a.latest());
    if !latest
        .zip(focus)
        .is_some_and(|(a, f)| a.at.distance(f) < 0.5)
    {
        fail(format!(
            "the arrow took the camera to {focus:?}, the fight is at {:?}",
            latest.map(|a| a.at)
        ));
    }
    // The camera's move and the HUD's layout each show a frame later.
    for _ in 0..3 {
        run.frame(FRAME_DT, app::frame);
    }
    if hud::attack_warning(&run.world).1.is_some() {
        fail("the arrow still shows with the fight on the screen".into());
    }
    let missing = lang::missing(&run.world);
    if !missing.is_empty() {
        fail(format!("the HUD asked for words no table has: {missing:?}"));
    }
    println!("attack alert: said \"{}\" {frames} frames after the first blow, the arrow took the camera to the fight", said.unwrap_or_default());
    ok
}
