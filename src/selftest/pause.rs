//! Pausing a match played: the test duel with its HUD. Space stops it — for two seconds no step is
//! taken, the engine's clock stands still, the company holds where it stood — and a right click
//! given meanwhile waits; Space again and the order is carried out, the company walking to the
//! click. The pause's button stops it and goes on with it as Space does, and the settings menu
//! stops it while it is open.

use std::path::Path;

use gizmo::core::input::mouse;
use gizmo::prelude::*;

use super::{click_node, headless_match, own_views, press, select_company, FRAME_DT};
use crate::sim::{CommandKind, CommandQueue, SimClock};
use crate::{app, hud, sim};

/// Frames played while stopped: two seconds.
const STOPPED: u32 = 120;

fn step(world: &World) -> u64 {
    world.get_resource::<SimClock>().map_or(0, |c| c.step)
}

fn clock_rate(world: &World) -> f32 {
    world
        .get_resource::<gizmo::core::time::Time>()
        .map_or(-1.0, |t| t.time_scale())
}

fn moves(world: &World) -> usize {
    world.get_resource::<CommandQueue>().map_or(0, |q| {
        q.log
            .iter()
            .filter(|c| matches!(c.kind, CommandKind::Move { .. }))
            .count()
    })
}

fn frames(run: &mut gizmo::simple::HeadlessFrames, n: u32) {
    for _ in 0..n {
        run.frame(FRAME_DT, app::frame);
    }
}

pub(super) fn pause(dir: &Path) -> bool {
    let Some(mut run) = headless_match(dir) else {
        return false;
    };
    hud::spawn(
        &mut run.world,
        hud::Fonts::NONE,
        &sim::Scenario::test_duel().map,
    );
    run.frame(FRAME_DT, app::frame);
    let mut ok = true;
    let mut fail = |what: String| {
        tracing::error!("pause: {what}");
        ok = false;
    };
    let Some(own) = select_company(&mut run) else {
        return false;
    };

    // Space: stopped, and an order given while it is.
    press(&mut run, "space", false);
    let (from, rate) = (step(&run.world), clock_rate(&run.world));
    let centre = own.iter().map(|(_, p)| *p).sum::<Vec3>() / own.len() as f32;
    let target = centre + Vec3::new(8.0, 0.0, -6.0);
    let Some(aim) = gizmo::pointer::world_to_screen(&run.world, target) else {
        fail("the target is not in view".into());
        return ok;
    };
    run.input.set_mouse_position(aim.x, aim.y);
    run.input.on_mouse_button_pressed(mouse::RIGHT);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_released(mouse::RIGHT);
    frames(&mut run, STOPPED);
    let stood = own_views(&run.world);
    let (still, waited) = (step(&run.world) == from, moves(&run.world) == 0);
    if !still || rate != 0.0 || !waited {
        fail(format!("Space stopped it: steps {from} → {}, the engine's clock at ×{rate}; the right click waited: {waited}", step(&run.world)));
    }
    let held = stood
        .iter()
        .zip(&own)
        .all(|((_, now), (_, was))| now.distance(*was) < 0.01);
    if !held {
        fail("the company moved while the match was stopped".into());
    }

    // Space again: it goes on, and the order is carried out.
    press(&mut run, "space", false);
    frames(&mut run, 3 * 60);
    let mean = |at: &[(Entity, Vec3)]| {
        at.iter()
            .map(|(_, p)| Vec3::new(p.x, 0.0, p.z).distance(target))
            .sum::<f32>()
            / at.len().max(1) as f32
    };
    let closer = mean(&own) - mean(&own_views(&run.world));
    if step(&run.world) <= from
        || clock_rate(&run.world) != 1.0
        || moves(&run.world) != 1
        || closer < 2.0
    {
        fail(format!(
            "Space went on: step {}, the clock at ×{}, moves {}, the company {closer:.1} m closer",
            step(&run.world),
            clock_rate(&run.world),
            moves(&run.world)
        ));
    }

    // The button, as Space.
    let Some(button) = hud::pause_button(&run.world) else {
        fail("there is no pause button".into());
        return ok;
    };
    click_node(&mut run, button);
    let at = step(&run.world);
    frames(&mut run, 30);
    let stopped = step(&run.world) == at;
    click_node(&mut run, button);
    frames(&mut run, 30);
    if !stopped || step(&run.world) == at {
        fail(format!(
            "the button stopped it: {stopped}; and went on: {}",
            step(&run.world) != at
        ));
    }

    // The settings menu, while it is open.
    press(&mut run, "f9", false);
    let at = step(&run.world);
    frames(&mut run, 30);
    let under_menu = step(&run.world) == at;
    press(&mut run, "escape", false);
    frames(&mut run, 30);
    if !under_menu || step(&run.world) == at {
        fail(format!(
            "the settings menu stopped it: {under_menu}; shut, it went on: {}",
            step(&run.world) != at
        ));
    }
    if ok {
        println!("pause: stopped by Space for {STOPPED} frames at step {from}, the order given then carried out after ({closer:.1} m closer); the button and the settings menu stop it too");
    }
    ok
}
