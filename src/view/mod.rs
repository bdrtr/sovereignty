//! Presentation: what the player sees of the simulation.
//!
//! This layer reads the simulation and never writes it. Every simulated unit gets a view of its
//! own: a root on the ground, which the player selects (`gizmo::rts`), with the body as its child
//! (a placeholder box until models arrive). Each frame the root stands between the unit's previous
//! and current step positions by the clock's blend, so movement is smooth at any frame rate while
//! the simulation runs at 20 Hz.

pub mod camera;
pub mod hud;
mod placeholder;
mod scene;

use std::collections::BTreeMap;

use gizmo::core::hierarchy::HierarchyExt;
use gizmo::prelude::*;
use gizmo::rts::{RingColour, Selectable};

use crate::data::{Colour, GameData};
use crate::sim::{PlayerId, PrevPosition, SimClock, SimUnit, UnitId};

pub use scene::spawn_scene;

/// The view of one simulated unit, on its root entity.
#[derive(Clone, Copy, Debug)]
pub struct UnitView {
    /// The unit it shows.
    pub unit: UnitId,
    /// The unit's simulation entity, read but never written.
    pub sim: Entity,
}
gizmo::core::impl_component!(UnitView);

/// Whose eyes the screen is (a resource): the player whose units a box selects and whose orders
/// the input gives. A presentation fact — the simulation, and later the server, has no viewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewer {
    /// The player the screen belongs to.
    pub player: PlayerId,
}

/// Which view draws which unit (a resource).
#[derive(Default)]
pub struct ViewIndex {
    views: BTreeMap<UnitId, Entity>,
}

impl ViewIndex {
    pub fn len(&self) -> usize {
        self.views.len()
    }

    pub fn is_empty(&self) -> bool {
        self.views.is_empty()
    }
}

/// Brings the views up to date with the simulation: a view for every new unit, none for a unit
/// that is gone, and every view at its unit's blended position.
pub fn sync(world: &mut World) {
    if world.get_resource::<ViewIndex>().is_none() {
        world.insert_resource(ViewIndex::default());
    }
    let alpha = world.get_resource::<SimClock>().map_or(1.0, |clock| clock.alpha());
    let units: Vec<(Entity, SimUnit, Vec3)> = world
        .query::<(Entity, &SimUnit, &Transform, &PrevPosition)>()
        .iter()
        .map(|(e, u, t, prev)| (e, u.clone(), prev.0.lerp(t.position, alpha)))
        .collect();

    let stale: Vec<(UnitId, Entity)> = {
        let index = world.get_resource::<ViewIndex>().expect("inserted above");
        let alive: std::collections::BTreeSet<UnitId> = units.iter().map(|(_, u, _)| u.id).collect();
        index.views.iter().filter(|(id, _)| !alive.contains(id)).map(|(&id, &e)| (id, e)).collect()
    };
    for (id, view) in stale {
        world.get_resource_mut::<ViewIndex>().expect("inserted above").views.remove(&id);
        if let Some(e) = world.live(view) {
            world.despawn_recursive(e);
        }
    }

    for (sim, unit, at) in units {
        let existing = world.get_resource::<ViewIndex>().expect("inserted above").views.get(&unit.id).copied();
        match existing {
            Some(view) => {
                if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(view) {
                    t.position = at;
                }
            }
            None => {
                let view = spawn_unit_view(world, sim, &unit, at);
                world.get_resource_mut::<ViewIndex>().expect("inserted above").views.insert(unit.id, view);
            }
        }
    }
}

/// A unit's view: a root on the ground the player can select, ringed in its owner's colour, and a
/// placeholder body (a box sized by what the unit is) as its child.
fn spawn_unit_view(world: &mut World, sim: Entity, unit: &SimUnit, at: Vec3) -> Entity {
    let viewer = world.get_resource::<Viewer>().map(|v| v.player);
    let (half, colour, kind) = {
        let data = world.get_resource::<GameData>().expect("sim::setup inserts the game data");
        let half = data.unit(&unit.kind).map_or(placeholder::INFANTRY_HALF_EXTENTS, |def| placeholder::half_extents(&def.tags));
        let players = &data.palette.players;
        // The unit type's place in units.ron: what a double click selects together.
        let kind = data.units.keys().position(|k| *k == unit.kind).unwrap_or(usize::MAX) as u32;
        (half, players[usize::from(unit.owner.0) % players.len()].colour, kind)
    };
    let radius = half.x.max(half.z) + 0.15;
    let selectable = if viewer == Some(unit.owner) {
        Selectable::unit(kind, radius, half.y)
    } else {
        Selectable::click_only(kind, radius, half.y)
    };
    let root = world.spawn_bundle((
        Transform::new(at),
        GlobalTransform::default(),
        UnitView { unit: unit.id, sim },
        selectable,
        RingColour(albedo(colour)),
    ));
    let body = world.spawn_bundle((
        Transform::new(Vec3::Y * half.y).with_scale(half),
        GlobalTransform::default(),
        MeshSource("standard_cube".into()),
        MaterialDesc::new().with_pbr(albedo(colour), 0.6, 0.0),
        MeshRenderer::new(),
    ));
    world.add_child(root, body);
    root
}

/// A palette colour as the renderer's albedo (linear, opaque).
pub fn albedo(colour: Colour) -> Vec4 {
    let [r, g, b] = colour.linear();
    Vec4::new(r, g, b, 1.0)
}
