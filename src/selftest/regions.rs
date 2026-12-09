//! A flag point taken and lost through the player's orders, headless: in the test duel, the first
//! player's scout is sent to the rich region in the middle and takes it (30 s once there); its ring
//! is drawn full in the player's colour. Then the scout comes home, the second player's scout is
//! sent, and it neutralises the point and takes it (30 s each). Each change of hands is told.

use std::path::Path;

use gizmo::prelude::*;

use super::FRAME_DT;
use crate::app;
use crate::sim::region::Regions;
use crate::sim::{
    self, Command, CommandKind, CommandQueue, NoticeKind, Notices, PlayerId, SimId, SimIndex,
};
use crate::view::regions::{RegionsView, DASHES_ROUND};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
/// The longest each stage may take, seconds: the walk there and 30 s on the point; 60 s on it.
const TAKE_S: f32 = 75.0;
const RETAKE_S: f32 = 100.0;

pub(super) fn regions(dir: &Path) -> bool {
    let Some(mut run) = super::headless_match(dir) else {
        return false;
    };
    let Some((middle, centre)) = run
        .world
        .get_resource::<Regions>()
        .and_then(|r| r.at(Vec2::ZERO).map(|id| (id, r.get(id).centre)))
    else {
        tracing::error!("regions: the duel has no region in its middle");
        return false;
    };
    let scout = |world: &World, player: PlayerId| -> Option<SimId> {
        let index = world.get_resource::<SimIndex>()?;
        let units = world.query::<&sim::SimUnit>();
        let found = index
            .iter()
            .find(|(_, e)| {
                units
                    .get(*e)
                    .is_some_and(|u| u.owner == player && u.kind == "scout")
            })
            .map(|(id, _)| id);
        found
    };
    let (Some(mine), Some(theirs)) = (scout(&run.world, ME), scout(&run.world, THEM)) else {
        tracing::error!("regions: a player has no scout to send");
        return false;
    };
    let order = |world: &mut World, player: PlayerId, unit: SimId, to: Vec2| {
        let step = world.get_resource::<sim::SimClock>().map_or(0, |c| c.step);
        if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
            queue.push(Command {
                player,
                step,
                kind: CommandKind::Move {
                    units: vec![unit],
                    to,
                },
            });
        }
    };
    let owner = |world: &World| {
        world
            .get_resource::<Regions>()
            .and_then(|r| r.get(middle).owner)
    };
    let until = |run: &mut gizmo::simple::HeadlessFrames,
                 seconds: f32,
                 done: &dyn Fn(&World) -> bool|
     -> Option<f32> {
        let frames = (seconds / FRAME_DT).round() as u32;
        for f in 0..frames {
            run.frame(FRAME_DT, app::frame);
            if done(&run.world) {
                return Some((f + 1) as f32 * FRAME_DT);
            }
        }
        None
    };

    order(&mut run.world, ME, mine, centre);
    let taken = until(&mut run, TAKE_S, &|w| owner(w) == Some(ME));
    // One more frame, for the view to draw what the step did.
    run.frame(FRAME_DT, app::frame);
    let ring = run
        .world
        .get_resource::<RegionsView>()
        .and_then(|v| v.rings().get(middle.0 as usize).copied());
    let told = run
        .world
        .get_resource::<Notices>()
        .and_then(|n| n.latest(ME))
        .map(|n| n.kind)
        == Some(NoticeKind::RegionTaken { who: ME });

    let home = run
        .world
        .get_resource::<sim::region::Regions>()
        .map(|r| {
            r.list
                .iter()
                .find(|r| r.owner == Some(ME) && r.id != middle)
                .map_or(Vec2::ZERO, |r| r.centre)
        })
        .unwrap_or_default();
    order(&mut run.world, ME, mine, home + Vec2::new(10.0, -10.0));
    // Gone from the point before the other scout comes, so the two do not fight over it.
    let gone = until(&mut run, 20.0, &|w| {
        let index = w.get_resource::<SimIndex>();
        let at = index.and_then(|i| i.entity(mine)).and_then(|e| {
            w.query::<&Transform>()
                .get(e)
                .map(|t| Vec2::new(t.position.x, t.position.z))
        });
        at.is_some_and(|at| at.distance(centre) > 30.0)
    });
    order(&mut run.world, THEM, theirs, centre);
    let neutral = until(&mut run, RETAKE_S, &|w| owner(w).is_none());
    let lost_told = run
        .world
        .get_resource::<Notices>()
        .and_then(|n| n.latest(ME))
        .map(|n| n.kind)
        == Some(NoticeKind::RegionLost);
    let retaken = until(&mut run, RETAKE_S, &|w| owner(w) == Some(THEM));

    let ok = taken.is_some()
        && ring == Some((Some(ME), DASHES_ROUND))
        && told
        && gone.is_some()
        && neutral.is_some()
        && lost_told
        && retaken.is_some();
    if ok {
        tracing::info!(taken = ?taken, neutralised = ?neutral, retaken = ?retaken, "regions: a flag point taken, lost and taken back by orders");
    } else {
        tracing::error!(
            ?taken,
            ?ring,
            told,
            ?gone,
            ?neutral,
            lost_told,
            ?retaken,
            "regions: the middle's flag point did not change hands as ordered"
        );
    }
    println!(
        "regions: the first scout took the middle in {:.1} s from the order, ring full in its colour {}; the second neutralised it in {:.1} s and took it {:.1} s later",
        taken.unwrap_or(f32::NAN),
        ring == Some((Some(ME), DASHES_ROUND)),
        neutral.unwrap_or(f32::NAN),
        retaken.unwrap_or(f32::NAN)
    );
    ok
}
