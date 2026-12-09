//! The match played with fingers (roadmap, phase 6: touch controls), through the same `Input` a
//! phone's touch screen feeds: a finger held and dragged boxes the company, a tap on open ground
//! walks it there, one finger dragging moves the view, two spreading bring it closer, and a house
//! is put where a finger left its ghost by the confirm button.

use std::path::Path;

use gizmo::core::input::touch::TouchPhase;
use gizmo::prelude::*;
use gizmo::rts::{PlacementGrid, Placing, RtsTouch, Selection};
use gizmo::simple::HeadlessFrames;

use super::FRAME_DT;
use crate::app;
use crate::control::grid::{self, Action};
use crate::sim::{CommandKind, CommandQueue};
use crate::view::camera::RtsCamera;

pub(super) fn touch(dir: &Path) -> bool {
    let Some(mut run) = super::headless_match(dir) else {
        return false;
    };
    run.frame(FRAME_DT, app::frame);
    let own = super::own_views(&run.world);
    let screen: Vec<Vec2> = own
        .iter()
        .filter_map(|&(_, at)| gizmo::pointer::world_to_screen(&run.world, at))
        .collect();
    if screen.len() != own.len() || own.is_empty() {
        tracing::error!(
            visible = screen.len(),
            own = own.len(),
            "the player's company is not all in view at the start"
        );
        return false;
    }
    let mut ok = true;

    // Held a moment, then dragged across the company: a box.
    let lo = screen
        .iter()
        .fold(Vec2::splat(f32::INFINITY), |a, &p| a.min(p))
        - Vec2::splat(30.0);
    let hi = screen
        .iter()
        .fold(Vec2::splat(f32::NEG_INFINITY), |a, &p| a.max(p))
        + Vec2::splat(30.0);
    run.input.on_touch(1, TouchPhase::Started, lo.x, lo.y);
    frames(&mut run, 0.4);
    run.input.on_touch(1, TouchPhase::Moved, hi.x, hi.y);
    run.frame(FRAME_DT, app::frame);
    run.input.on_touch(1, TouchPhase::Ended, hi.x, hi.y);
    run.frame(FRAME_DT, app::frame);
    let mut got: Vec<Entity> = run
        .world
        .get_resource::<Selection>()
        .map(|s| s.entities().to_vec())
        .unwrap_or_default();
    let mut expected: Vec<Entity> = own.iter().map(|(e, _)| *e).collect();
    got.sort();
    expected.sort();
    if !run
        .world
        .get_resource::<RtsTouch>()
        .is_some_and(|t| t.active())
        || got != expected
    {
        tracing::error!(
            selected = got.len(),
            own = own.len(),
            "a held finger dragged across the company did not box it"
        );
        ok = false;
    }

    // A tap on open ground a little east of it: one Move.
    let centre = own.iter().map(|(_, p)| *p).sum::<Vec3>() / own.len() as f32;
    let moves_before = count(&run, |k| matches!(k, CommandKind::Move { .. }));
    match gizmo::pointer::world_to_screen(&run.world, centre + Vec3::new(8.0, 0.0, -6.0)) {
        Some(aim) => {
            tap(&mut run, 2, aim);
            // (a command is applied at the next simulation step)
            frames(&mut run, 0.2);
        }
        None => {
            tracing::error!("the tap's target is not in view");
            ok = false;
        }
    }
    let moves = count(&run, |k| matches!(k, CommandKind::Move { .. })) - moves_before;
    if moves != 1 {
        tracing::error!(
            moves,
            "a tap on the ground did not become exactly one Move command"
        );
        ok = false;
    }

    // One finger dragged left looks further east; two spreading come closer.
    let camera = |run: &HeadlessFrames| {
        run.world
            .get_resource::<RtsCamera>()
            .map(|c| (c.focus, c.height))
            .unwrap_or_default()
    };
    let (focus, height) = camera(&run);
    run.input.on_touch(3, TouchPhase::Started, 640.0, 300.0);
    run.frame(FRAME_DT, app::frame);
    for x in [600.0, 540.0, 480.0, 440.0] {
        run.input.on_touch(3, TouchPhase::Moved, x, 300.0);
        run.frame(FRAME_DT, app::frame);
    }
    run.input.on_touch(3, TouchPhase::Ended, 440.0, 300.0);
    run.frame(FRAME_DT, app::frame);
    let (panned, _) = camera(&run);
    run.input.on_touch(4, TouchPhase::Started, 600.0, 360.0);
    run.input.on_touch(5, TouchPhase::Started, 680.0, 360.0);
    run.frame(FRAME_DT, app::frame);
    run.input.on_touch(4, TouchPhase::Moved, 560.0, 360.0);
    run.input.on_touch(5, TouchPhase::Moved, 720.0, 360.0);
    run.frame(FRAME_DT, app::frame);
    run.input.on_touch(4, TouchPhase::Ended, 560.0, 360.0);
    run.input.on_touch(5, TouchPhase::Ended, 720.0, 360.0);
    run.frame(FRAME_DT, app::frame);
    let (_, closer) = camera(&run);
    let selected_after = run.world.get_resource::<Selection>().map_or(0, |s| s.len());
    if panned.x - focus.x < 5.0 || closer >= height || selected_after != own.len() {
        tracing::error!(
            east = panned.x - focus.x,
            height,
            closer,
            selected_after,
            "dragging and pinching did not move the view alone"
        );
        ok = false;
    }

    ok &= house_by_touch(&mut run, centre);
    // The quick buttons, in a match of their own: its villagers stand idle.
    ok &= super::headless_match(dir).is_some_and(|mut run| {
        run.frame(FRAME_DT, app::frame);
        quick_actions(&mut run)
    });
    tracing::info!(
        selected = got.len(),
        moves,
        east = panned.x - focus.x,
        height = closer,
        "touch controls"
    );
    ok
}

/// A house's ghost put where a tap leaves it, then the confirm button: one Build command.
fn house_by_touch(run: &mut HeadlessFrames, centre: Vec3) -> bool {
    grid::perform(&mut run.world, &Action::Place("house".into()), false);
    let Some(placing) = run.world.get_resource::<Placing>().map(|p| *p) else {
        tracing::error!("the house's placing did not start");
        return false;
    };
    // The first spot near the company with room for it, on screen.
    let spot = {
        let Some(grid) = run.world.get_resource::<PlacementGrid>() else {
            return false;
        };
        [
            (-10.0, 8.0),
            (10.0, 8.0),
            (-12.0, -8.0),
            (14.0, 0.0),
            (0.0, 14.0),
            (-16.0, 0.0),
        ]
        .into_iter()
        .map(|(x, z)| centre + Vec3::new(x, 0.0, z))
        .find(|&at| {
            placing
                .cells(&grid, at)
                .iter()
                .all(|c| grid.fits(*c, placing.footing))
        })
    };
    let Some(aim) = spot.and_then(|at| gizmo::pointer::world_to_screen(&run.world, at)) else {
        tracing::error!("no room in view for a house");
        return false;
    };
    let before = count(run, |k| matches!(k, CommandKind::Build { .. }));
    tap(run, 6, aim);
    frames(run, 0.2);
    if count(run, |k| matches!(k, CommandKind::Build { .. })) != before {
        tracing::error!("a tap put the house down without the confirm button");
        return false;
    }
    if let Some(mut touch) = run.world.get_resource_mut::<RtsTouch>() {
        touch.confirm = true;
    }
    frames(run, 0.2);
    let built = count(run, |k| matches!(k, CommandKind::Build { .. })) - before;
    if built != 1 || run.world.get_resource::<Placing>().is_some() {
        tracing::error!(
            built,
            "the confirm button did not put the house down where the finger left it"
        );
        return false;
    }
    true
}

/// The quick buttons' actions: Home selects the town center and looks at it; Next idle villager
/// selects one villager.
fn quick_actions(run: &mut HeadlessFrames) -> bool {
    use crate::control::quick::{perform, Quick};
    let selected = |run: &HeadlessFrames| -> Vec<String> {
        let Some(selection) = run.world.get_resource::<Selection>() else {
            return Vec::new();
        };
        let views = run.world.query::<&crate::view::SimView>();
        let units = run.world.query::<&crate::sim::SimUnit>();
        let buildings = run.world.query::<&crate::sim::SimBuilding>();
        selection
            .entities()
            .iter()
            .filter_map(|&e| views.get(e))
            .filter_map(|v| {
                units
                    .get(v.sim)
                    .map(|u| u.kind.clone())
                    .or_else(|| buildings.get(v.sim).map(|b| b.kind.clone()))
            })
            .collect()
    };
    perform(&mut run.world, Quick::Home);
    let home = selected(run);
    perform(&mut run.world, Quick::Idle);
    let idle = selected(run);
    let ok = home == ["town_center"] && idle.len() == 1 && idle[0] == "villager";
    if !ok {
        tracing::error!(
            ?home,
            ?idle,
            "Home and Next idle villager did not select the town center and a villager"
        );
    }
    ok
}

fn tap(run: &mut HeadlessFrames, id: u64, at: Vec2) {
    run.input.on_touch(id, TouchPhase::Started, at.x, at.y);
    run.frame(FRAME_DT, app::frame);
    run.input.on_touch(id, TouchPhase::Ended, at.x, at.y);
    run.frame(FRAME_DT, app::frame);
}

fn frames(run: &mut HeadlessFrames, seconds: f32) {
    for _ in 0..(seconds / FRAME_DT).ceil() as u32 {
        run.frame(FRAME_DT, app::frame);
    }
}

fn count(run: &HeadlessFrames, kind: impl Fn(&CommandKind) -> bool) -> usize {
    run.world
        .get_resource::<CommandQueue>()
        .map_or(0, |q| q.log.iter().filter(|c| kind(&c.kind)).count())
}
