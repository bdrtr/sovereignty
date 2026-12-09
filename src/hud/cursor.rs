//! What a right click would do, beside the pointer: with the viewer's units selected, a small icon
//! over what is under the pointer — an axe over a tree, a sickle over a bush, a spear and bow over a
//! deer, a pick over gold, a hammer over one of their foundations, crossed swords over an enemy.
//! Over open ground, or with nothing of theirs selected, nothing.
//!
//! "Under the pointer" is the engine's pick, the one the click itself makes
//! (`gizmo::rts::under_pointer`), so the icon never promises what the click will not do.

use gizmo::core::input::Input;
use gizmo::prelude::*;
use gizmo::rts::Selection;

use super::{node, place, set_icon};
use crate::data::{GameData, Resource};
use crate::sim::{Construction, SimBuilding, SimResource, SimUnit, Worker};
use crate::view::{SimView, Viewer};

/// The icon's size and its offset from the pointer, pixels.
const SIZE: f32 = 36.0;
const OFFSET: Vec2 = Vec2::new(14.0, 14.0);

pub(super) struct Cursor {
    icon: Entity,
}

impl Cursor {
    pub(super) fn spawn(world: &mut World) -> Self {
        Self {
            icon: node(world, Vec4::ZERO, 0.0),
        }
    }

    pub(super) fn update(&self, world: &mut World, room: super::Room) {
        // Under a finger there is no pointer to stand beside.
        let shown = action(world).filter(|_| !super::touch_first(world));
        let pointer = world.get_resource::<Input>().map_or(Vec2::ZERO, |i| {
            let (x, y) = i.mouse_position();
            Vec2::new(x, y)
        });
        place(
            world,
            self.icon,
            room.from_window(pointer) + OFFSET,
            Vec2::splat(SIZE),
            shown.is_some(),
        );
        set_icon(world, self.icon, shown);
    }
}

/// The icon for what a right click under the pointer would do, if it is more than a walk.
fn action(world: &World) -> Option<&'static str> {
    let viewer = world.get_resource::<Viewer>()?.player;
    let (units, workers) = selected_units(world, viewer);
    if units == 0 {
        return None;
    }
    let under = gizmo::rts::under_pointer(world)?;
    let sim = world.query::<&SimView>().get(under)?.sim;
    if let Some(node) = world.query::<&SimResource>().get(sim) {
        if workers == 0 {
            return None;
        }
        let hunted = world
            .get_resource::<GameData>()
            .and_then(|d| d.resources.get(&node.kind).map(|r| r.hunted))
            .unwrap_or(false);
        return Some(match node.resource {
            Resource::Wood => "chop",
            Resource::Gold => "mine",
            Resource::Food if hunted => "hunt",
            Resource::Food => "gather",
        });
    }
    let owner = world
        .query::<&SimUnit>()
        .get(sim)
        .map(|u| u.owner)
        .or_else(|| world.query::<&SimBuilding>().get(sim).map(|b| b.owner))?;
    if owner != viewer {
        return Some("attack");
    }
    if world.query::<&Construction>().get(sim).is_some() {
        return (workers > 0).then_some("build");
    }
    shelters(world, viewer, sim).then_some("garrison")
}

/// Whether the building `sim` takes one of the viewer's selected units in, or the ship `sim` takes
/// one aboard.
fn shelters(world: &World, viewer: crate::sim::PlayerId, sim: gizmo::prelude::Entity) -> bool {
    let (Some(data), Some(selection)) = (
        world.get_resource::<GameData>(),
        world.get_resource::<Selection>(),
    ) else {
        return false;
    };
    let views = world.query::<&SimView>();
    let units = world.query::<&SimUnit>();
    let building = world
        .query::<&SimBuilding>()
        .get(sim)
        .map(|b| b.kind.clone());
    let ship = units
        .get(sim)
        .filter(|s| s.owner == viewer)
        .map(|s| s.kind.clone());
    let takes = |kind: &str| match (&building, &ship) {
        (Some(b), _) => crate::sim::garrison::takes(&data, b, kind),
        (None, Some(s)) => crate::sim::transport::holds(&data, s, kind),
        (None, None) => false,
    };
    selection
        .entities()
        .iter()
        .filter_map(|&e| views.get(e).and_then(|v| units.get(v.sim)))
        .any(|u| u.owner == viewer && takes(&u.kind))
}

/// How many of the viewer's units are selected, and how many of them are workers.
fn selected_units(world: &World, viewer: crate::sim::PlayerId) -> (usize, usize) {
    let Some(selection) = world.get_resource::<Selection>() else {
        return (0, 0);
    };
    let views = world.query::<&SimView>();
    let units = world.query::<&SimUnit>();
    let workers = world.query::<&Worker>();
    selection
        .entities()
        .iter()
        .filter_map(|&e| views.get(e).map(|v| v.sim))
        .filter(|&sim| units.get(sim).is_some_and(|u| u.owner == viewer))
        .fold((0, 0), |(n, w), sim| {
            (n + 1, w + usize::from(workers.get(sim).is_some()))
        })
}
