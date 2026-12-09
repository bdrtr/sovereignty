//! Factories (design document, section 4, "Sanayi Çağı binaları": "köylüsüz üretim: seçilen
//! kaynaktan saniyede 1 üretir, yerel depodur; oyuncu başına en fazla 3"). A finished building that
//! `produces` makes that many a second of the resource its owner picks — food until they pick
//! another — with no worker, by the step's share, rounded to the micro-unit. What it makes goes
//! where a drop-off there would go ([`super::depot::deliver`]): into the main stock near a town
//! center, else into its own store, which a full store stops. Its owner's technologies and nation
//! make it more (`Stat::Production`: Mass Production). How many a player may have is the
//! building's `limit` (placement, [`super::construction`]).

use gizmo::prelude::*;

use super::building::SimBuilding;
use super::clock::HZ;
use super::construction::Construction;
use super::economy::MICRO;
use super::ids::{SimId, SimIndex};
use super::PlayerId;
use crate::data::{GameData, Resource};

/// The resource a producing building makes, once its owner has picked one (absent: food).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Output(pub Resource);
gizmo::core::impl_component!(Output);

/// What a producing building makes before its owner picks.
pub const FIRST: Resource = Resource::Food;

/// What `building` (an entity) makes: its pick, or [`FIRST`]; `None` if it makes nothing.
pub fn output(world: &World, building: Entity) -> Option<Resource> {
    let kind = world.query::<&SimBuilding>().get(building)?.kind.clone();
    world
        .get_resource::<GameData>()?
        .buildings
        .get(&kind)?
        .produces?;
    Some(
        world
            .query::<&Output>()
            .get(building)
            .map_or(FIRST, |o| o.0),
    )
}

/// Why a factory's pick was not changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not one of the player's buildings that make something.
    NotHere,
}

/// `player` has `building` make `resource` from now on.
pub(super) fn set(
    world: &mut World,
    player: PlayerId,
    building: SimId,
    resource: Resource,
) -> Result<(), Refused> {
    let e = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(building))
        .ok_or(Refused::NotHere)?;
    let owned = world
        .query::<&SimBuilding>()
        .get(e)
        .is_some_and(|b| b.owner == player);
    if !owned || output(world, e).is_none() {
        return Err(Refused::NotHere);
    }
    world.add_component(e, Output(resource));
    Ok(())
}

/// One step of every finished producing building, in id order.
pub(super) fn step(world: &mut World) {
    let Some(data) = world.get_resource::<GameData>() else {
        return;
    };
    let Some(index) = world.get_resource::<SimIndex>() else {
        return;
    };
    let modifiers = world.get_resource::<super::Modifiers>();
    let making: Vec<(Entity, PlayerId, f32)> = {
        let buildings = world.query::<&SimBuilding>();
        let sites = world.query::<&Construction>();
        let found = index
            .iter()
            .filter(|(_, e)| sites.get(*e).is_none())
            .filter_map(|(_, e)| {
                let b = buildings.get(e)?;
                let def = data.buildings.get(&b.kind)?;
                let factor = modifiers.as_ref().map_or(1.0, |m| {
                    m.factor(
                        b.owner,
                        &super::modifiers::building_tags(def),
                        crate::data::Stat::Production,
                    )
                });
                Some((e, b.owner, def.produces? * factor))
            })
            .collect();
        found
    };
    drop(modifiers);
    drop((data, index));
    for (e, owner, rate) in making {
        let resource = world.query::<&Output>().get(e).map_or(FIRST, |o| o.0);
        let micro = (f64::from(rate) * MICRO as f64 / f64::from(HZ)).round() as u64;
        if micro > 0 && super::depot::deliver(world, owner, e, resource, micro) {
            super::stats::gathered(world, owner, resource, micro);
        }
    }
}
