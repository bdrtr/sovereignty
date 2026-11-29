//! Presentation: what the player sees of the simulation.
//!
//! This layer reads the simulation and never writes it. Every simulated unit gets a view entity of
//! its own (a placeholder box until models arrive); each frame the view stands between the unit's
//! previous and current step positions by the clock's blend, so movement is smooth at any frame
//! rate while the simulation runs at 20 Hz.

pub mod camera;
mod placeholder;
mod scene;

use std::collections::BTreeMap;

use gizmo::prelude::*;

use crate::data::{Colour, GameData};
use crate::sim::{PrevPosition, SimClock, SimUnit, UnitId};

pub use scene::spawn_scene;

/// The view of one simulated unit.
#[derive(Clone, Copy, Debug)]
pub struct UnitView {
    pub unit: UnitId,
    pub sim: Entity,
}
gizmo::core::impl_component!(UnitView);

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
            world.despawn(e);
        }
    }

    for (sim, unit, at) in units {
        let existing = world.get_resource::<ViewIndex>().expect("inserted above").views.get(&unit.id).copied();
        match existing {
            Some(view) => {
                if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(view) {
                    t.position = at + Vec3::Y * t.scale.y;
                }
            }
            None => {
                let view = spawn_unit_view(world, sim, &unit, at);
                world.get_resource_mut::<ViewIndex>().expect("inserted above").views.insert(unit.id, view);
            }
        }
    }
}

/// A unit's placeholder: a box in its owner's colour, sized by what it is.
fn spawn_unit_view(world: &mut World, sim: Entity, unit: &SimUnit, at: Vec3) -> Entity {
    let (half, colour) = {
        let data = world.get_resource::<GameData>().expect("sim::setup inserts the game data");
        let half = data.unit(&unit.kind).map_or(placeholder::INFANTRY_HALF_EXTENTS, |def| placeholder::half_extents(&def.tags));
        let players = &data.palette.players;
        (half, players[usize::from(unit.owner.0) % players.len()].colour)
    };
    world.spawn_bundle((
        Transform::new(at + Vec3::Y * half.y).with_scale(half),
        GlobalTransform::default(),
        MeshSource("standard_cube".into()),
        MaterialDesc::new().with_pbr(albedo(colour), 0.6, 0.0),
        MeshRenderer::new(),
        UnitView { unit: unit.id, sim },
    ))
}

/// A palette colour as the renderer's albedo (linear, opaque).
pub fn albedo(colour: Colour) -> Vec4 {
    let [r, g, b] = colour.linear();
    Vec4::new(r, g, b, 1.0)
}
