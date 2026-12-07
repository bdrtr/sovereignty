//! The telegraph (design document, section 4, "Sanayi Çağı binaları": "Telgraf Kulesi: 30 m görüş;
//! bağlı bölgelerdeki düşman birlikleri mini haritada görünür"). A finished building that is a
//! `telegraph` wires the region it stands in when its owner holds that region linked to a town
//! center (section 2, "Bağlı bölge") or has a town center there: every other player's units in a
//! wired region show on its holder's minimap, fog or not. Only the minimap: the world itself stays
//! under the fog.

use std::collections::BTreeSet;

use gizmo::prelude::*;

use super::building::SimBuilding;
use super::construction::Construction;
use super::region::{RegionId, Regions};
use super::PlayerId;
use crate::data::GameData;

/// The regions `player` has wired, as of the last step.
pub fn wired(world: &World, player: PlayerId) -> BTreeSet<RegionId> {
    let (Some(data), Some(regions)) = (world.get_resource::<GameData>(), world.get_resource::<Regions>()) else { return BTreeSet::new() };
    let joined = |id: RegionId| {
        let r = regions.get(id);
        r.owner == Some(player) && (r.linked || r.home)
    };
    let sites = world.query::<&Construction>();
    let found = world
        .query::<(Entity, &SimBuilding, &Transform)>()
        .iter()
        .filter(|(e, b, _)| b.owner == player && sites.get(*e).is_none() && data.buildings.get(&b.kind).is_some_and(|d| d.telegraph))
        .filter_map(|(_, _, t)| regions.at(Vec2::new(t.position.x, t.position.z)))
        .filter(|id| joined(*id))
        .collect();
    found
}
