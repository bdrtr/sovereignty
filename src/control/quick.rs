//! The quick actions (design document, section 10; roadmap, phase 6: the buttons at the right
//! edge): the whole army selected, the next idle villager, the home base, the last alert, the
//! logistics view. The HUD's buttons call them; `.` is the next idle villager on the keyboard, and
//! L the logistics view (`view::logistics`).

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::rts::{SelectMode, Selection};

use crate::data::GameData;
use crate::sim::{Combat, Construction, SimBuilding, SimId, SimIndex, SimUnit, Worker};
use crate::view::camera::RtsCamera;
use crate::view::{alerts::Alerts, LogisticsView, SimView, Viewer};

/// The key that selects the next idle worker and brings the camera to it.
const NEXT_IDLE_KEY: &str = "period";

/// A quick action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Army,
    Idle,
    Home,
    Alert,
    Logistics,
}

/// Does `quick`.
pub fn perform(world: &mut World, quick: Quick) {
    match quick {
        Quick::Army => army(world),
        Quick::Idle => next_idle(world),
        Quick::Home => home(world),
        Quick::Alert => last_alert(world),
        Quick::Logistics => {
            let mut view = world.get_resource_mut::<LogisticsView>();
            if let Some(view) = view.as_mut() {
                view.on = !view.on;
            }
        }
    }
    tracing::debug!(?quick, "quick action");
}

/// The keys of the quick actions that have one.
pub fn keys(world: &mut World) {
    let pressed = world.get_resource::<Input>().is_some_and(|input| {
        code_from_name(NEXT_IDLE_KEY).is_some_and(|k| input.is_key_just_pressed(k))
    });
    if pressed {
        next_idle(world);
    }
}

/// Whether there is somewhere for `quick` to go now: an army, an idle villager, a base, an alert.
pub fn available(world: &World, quick: Quick) -> bool {
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return false;
    };
    match quick {
        Quick::Army => !army_views(world).is_empty(),
        Quick::Idle => !crate::sim::worker::idle(world, viewer).is_empty(),
        Quick::Home => home_base(world).is_some(),
        Quick::Alert => world
            .get_resource::<Alerts>()
            .is_some_and(|a| a.latest().is_some()),
        Quick::Logistics => true,
    }
}

/// Whether `quick` stands for something on now (the logistics view).
pub fn on(world: &World, quick: Quick) -> bool {
    quick == Quick::Logistics && world.get_resource::<LogisticsView>().is_some_and(|v| v.on)
}

/// Every one of the viewer's units that fights: not a villager, not a cart.
fn army_views(world: &World) -> Vec<Entity> {
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return Vec::new();
    };
    let data = world.get_resource::<GameData>();
    let units = world.query::<&SimUnit>();
    let fighters = world.query::<&Combat>();
    let workers = world.query::<&Worker>();
    world
        .query::<(Entity, &SimView)>()
        .iter()
        .filter(|(_, v)| {
            units.get(v.sim).is_some_and(|u| {
                u.owner == viewer
                    && !data
                        .as_ref()
                        .is_some_and(|d| d.unit(&u.kind).is_some_and(|d| d.haul.is_some()))
            }) && fighters.get(v.sim).is_some()
                && workers.get(v.sim).is_none()
        })
        .map(|(e, _)| e)
        .collect()
}

fn army(world: &mut World) {
    let army = army_views(world);
    if let Some(mut selection) = world.get_resource_mut::<Selection>() {
        selection.apply(&army, SelectMode::Replace);
    }
}

/// Selects the viewer's next idle worker — the first after the one selected, in id order, so
/// pressing again walks through them all — and centres the camera on it.
fn next_idle(world: &mut World) {
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return;
    };
    let idle = crate::sim::worker::idle(world, viewer);
    let current = {
        let selection = world.get_resource::<Selection>();
        let views = world.query::<&SimView>();
        selection
            .and_then(|s| (s.len() == 1).then(|| s.entities()[0]))
            .and_then(|e| views.get(e))
            .map(|v| v.id)
    };
    let Some(next) = idle
        .iter()
        .copied()
        .find(|id| Some(*id) > current)
        .or_else(|| idle.first().copied())
    else {
        return;
    };
    select_and_look(world, next);
    tracing::debug!(unit = next.0, idle = idle.len(), "next idle worker");
}

/// The viewer's first finished town center.
fn home_base(world: &World) -> Option<SimId> {
    let viewer = world.get_resource::<Viewer>()?.player;
    let index = world.get_resource::<SimIndex>()?;
    let buildings = world.query::<&SimBuilding>();
    let sites = world.query::<&Construction>();
    let found = index
        .iter()
        .find(|(_, e)| {
            sites.get(*e).is_none()
                && buildings
                    .get(*e)
                    .is_some_and(|b| b.owner == viewer && b.kind == "town_center")
        })
        .map(|(id, _)| id);
    found
}

fn home(world: &mut World) {
    if let Some(base) = home_base(world) {
        select_and_look(world, base);
    }
}

fn last_alert(world: &mut World) {
    let Some(alert) = world.get_resource::<Alerts>().and_then(|a| a.latest()) else {
        return;
    };
    if let Some(mut camera) = world.get_resource_mut::<RtsCamera>() {
        camera.look_at(alert.at);
    }
}

/// Selects `id`'s view and centres the camera on it.
fn select_and_look(world: &mut World, id: SimId) {
    let Some((view, at)) = crate::view::view_of(world, id) else {
        return;
    };
    if let Some(mut selection) = world.get_resource_mut::<Selection>() {
        selection.apply(&[view], SelectMode::Replace);
    }
    if let Some(mut camera) = world.get_resource_mut::<RtsCamera>() {
        camera.look_at(Vec2::new(at.x, at.z));
    }
}
