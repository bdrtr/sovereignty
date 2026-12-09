//! Farms: a field that grows on a finished farm, and the mill's queue of reseeds (design document,
//! section 4: "a farm gives 300 food, then is reseeded"; the mill keeps the reseed queue).
//!
//! A farm is a building units walk over. Finished, it grows a field: a resource node on it that
//! only its owner works. When the field runs out the farm is reseeded at once if its owner has a
//! reseed queued — paid in advance at a mill, a farm's price each — and the farmer works on;
//! otherwise the farm is gone and its ground free.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::building::SimBuilding;
use super::construction::Construction;
use super::economy::{charge, Shortfall, Stock};
use super::ids::{SimId, SimIndex};
use super::resource::{self, SimResource};
use super::PlayerId;
use crate::data::GameData;
use crate::grid::CELL_SIZE;

/// Each player's reseeds paid for and not yet used (a resource).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Reseeds(pub BTreeMap<PlayerId, u32>);

impl Reseeds {
    /// How many `player` has queued.
    pub fn of(&self, player: PlayerId) -> u32 {
        self.0.get(&player).copied().unwrap_or(0)
    }
}

/// Why reseeds were not queued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not the player's building, or not one that keeps the reseed queue.
    NotAMill,
    /// Still going up.
    NotBuilt,
    CannotAfford(Shortfall),
}

/// Grows the field of `farm`, a building just finished, if its kind grows one.
pub(super) fn grow(world: &mut World, farm: Entity) {
    let Some((id, owner, kind, at)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(farm)
        .map(|(b, t)| (b.id, b.owner, b.kind.clone(), t.position))
    else {
        return;
    };
    let field = {
        let data = world
            .get_resource::<GameData>()
            .expect("sim::setup inserts the GameData");
        data.buildings
            .get(&kind)
            .and_then(|b| b.field.clone())
            .and_then(|f| data.resources.get(&f).cloned())
    };
    if let Some(mut def) = field {
        // The owner's technologies add to what the field holds (Plow, Three-Field System).
        let bonus = world.get_resource::<super::Modifiers>().map_or(0.0, |m| {
            m.bonus(
                owner,
                std::slice::from_ref(&def.id),
                crate::data::Stat::Amount,
            )
        });
        def.amount += bonus.max(0.0).round() as u32;
        let node = resource::spawn_field(world, &def, id, owner, at);
        tracing::debug!(farm = id.0, owner = owner.0, node = node.0, "field grown");
    }
}

/// `farm`'s field ran out: reseeded if `owner` has a reseed queued, else the farm is gone.
pub(super) fn run_out(world: &mut World, farm: SimId, owner: PlayerId) {
    let Some(entity) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(farm))
    else {
        return;
    };
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    let queued = world.get_resource::<Reseeds>().map_or(0, |r| r.of(owner));
    if queued > 0 {
        if let Some(mut r) = world.get_resource_mut::<Reseeds>() {
            r.0.insert(owner, queued - 1);
        }
        tracing::debug!(
            step,
            farm = farm.0,
            owner = owner.0,
            left = queued - 1,
            "farm reseeded"
        );
        return grow(world, entity);
    }
    tracing::debug!(step, farm = farm.0, owner = owner.0, "farm ran out");
    let Some((b, at)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(entity)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return;
    };
    let cells = world.get_resource::<gizmo::rts::PlacementGrid>().map(|g| {
        g.footprint_at(
            at,
            (
                (b.footprint.x / CELL_SIZE).round() as u32,
                (b.footprint.y / CELL_SIZE).round() as u32,
            ),
        )
    });
    if let Some(cells) = cells {
        super::building::free_ground(world, &b, cells);
    }
    world
        .get_resource_mut::<SimIndex>()
        .expect("sim::setup")
        .remove(farm);
    if let Some(e) = world.live(entity) {
        world.despawn(e);
    }
}

/// Takes away the field of `farm` (destroyed): nothing grows on rubble.
pub(super) fn remove_field(world: &mut World, farm: SimId) {
    let field = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let nodes = world.query::<&SimResource>();
        let found = index
            .iter()
            .find(|(_, e)| {
                nodes
                    .get(*e)
                    .is_some_and(|n| n.farm.is_some_and(|(f, _)| f == farm))
            })
            .map(|(_, e)| e);
        found
    };
    if let Some(e) = field {
        resource::remove(world, e);
    }
}

/// Queues `count` reseeds at `player`'s `mill`, paying a farm's price for each.
pub(super) fn queue(
    world: &mut World,
    player: PlayerId,
    mill: SimId,
    count: u32,
) -> Result<(), Refused> {
    let entity = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(mill))
        .ok_or(Refused::NotAMill)?;
    let price = {
        let data = world
            .get_resource::<GameData>()
            .expect("sim::setup inserts the GameData");
        let b = world
            .query::<&SimBuilding>()
            .get(entity)
            .filter(|b| b.owner == player)
            .ok_or(Refused::NotAMill)?
            .kind
            .clone();
        if !data.buildings.get(&b).is_some_and(|d| d.reseeds) {
            return Err(Refused::NotAMill);
        }
        let farm = data
            .buildings
            .values()
            .find(|d| d.field.is_some())
            .ok_or(Refused::NotAMill)?
            .id
            .clone();
        let one = super::modifiers::exact_price(world, player, &farm);
        Stock {
            food: one.food * u64::from(count),
            wood: one.wood * u64::from(count),
            gold: one.gold * u64::from(count),
        }
    };
    if world.query::<&Construction>().get(entity).is_some() {
        return Err(Refused::NotBuilt);
    }
    charge(world, player, &price).map_err(Refused::CannotAfford)?;
    let mut reseeds = world.remove_resource::<Reseeds>().unwrap_or_default();
    *reseeds.0.entry(player).or_default() += count;
    world.insert_resource(reseeds);
    Ok(())
}
