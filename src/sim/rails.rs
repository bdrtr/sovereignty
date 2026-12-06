//! Wagon rails (design document, section 2: "Vagon Rayı … Yalnız Atlı Vagon gider; parça başına
//! 150 can"). Laid by villagers like a road, a piece on every cell; each finished piece joins its
//! owner's rail network (`gizmo::rts::RailNetwork`: its switches and the stretches between them),
//! the only ground that player's horse wagons run on. A piece destroyed takes its cell out of the
//! network, and the line is cut there. Units walk over rails like open ground.

use std::collections::BTreeMap;

use gizmo::prelude::*;
use gizmo::rts::{PlacementGrid, RailNetwork};

use super::building::SimBuilding;
use super::PlayerId;
use crate::data::GameData;

/// Every player's rail network, made of their finished rail pieces (a resource).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rails(pub BTreeMap<PlayerId, RailNetwork>);

impl Rails {
    /// `player`'s network, if they have laid any rail.
    pub fn of(&self, player: PlayerId) -> Option<&RailNetwork> {
        self.0.get(&player)
    }
}

/// The cell of a finished rail piece and its owner; `None` for any other building.
fn piece(world: &World, building: Entity) -> Option<(PlayerId, (i32, i32))> {
    let (b, at) = world.query::<(&SimBuilding, &Transform)>().get(building).map(|(b, t)| (b.clone(), t.position))?;
    if !world.get_resource::<GameData>()?.buildings.get(&b.kind)?.rail {
        return None;
    }
    Some((b.owner, world.get_resource::<PlacementGrid>()?.cell_at(at)))
}

/// A finished rail piece joins its owner's network.
pub(super) fn lay(world: &mut World, building: Entity) {
    let Some((owner, cell)) = piece(world, building) else { return };
    let Some((origin, size)) = world.get_resource::<PlacementGrid>().map(|g| (g.origin, g.cell)) else { return };
    let mut rails = world.remove_resource::<Rails>().unwrap_or_default();
    let net = rails.0.entry(owner).or_insert_with(|| RailNetwork::new(origin, size));
    net.lay(cell);
    tracing::debug!(owner = owner.0, x = cell.0, z = cell.1, pieces = net.cells().count(), "rail laid");
    world.insert_resource(rails);
}

/// A rail piece going: its cell leaves its owner's network.
pub(super) fn lift(world: &mut World, building: Entity) {
    let Some((owner, cell)) = piece(world, building) else { return };
    let Some(mut rails) = world.get_resource_mut::<Rails>() else { return };
    if rails.0.get_mut(&owner).is_some_and(|net| net.lift(cell)) {
        tracing::debug!(owner = owner.0, x = cell.0, z = cell.1, "rail cut");
    }
}
