//! Each player's stock and population.
//!
//! Amounts are kept in micro-units — a millionth of one food, wood or gold — as integers. The
//! design document's gather rates divide into whole micro-units per 20 Hz step (0.45/s is 22 500),
//! so the economy accumulates no rounding and comes out the same, bit for bit, on every machine:
//! what multiplayer and replays stand on.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::building::SimBuilding;
use super::construction::Construction;
use super::unit::SimUnit;
use super::{PlayerId, HZ};
use crate::data::{Cost, GameData, Resource};

/// One unit of a resource, in micro-units.
pub const MICRO: u64 = 1_000_000;

/// Micro-units per step for a rate given per second.
pub fn per_step(per_second: f32) -> u64 {
    (f64::from(per_second) * MICRO as f64 / f64::from(HZ)).round() as u64
}

/// A player's resources, micro-units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Stock {
    pub food: u64,
    pub wood: u64,
    pub gold: u64,
}

impl Stock {
    /// A stock of whole units.
    pub fn from_cost(cost: Cost) -> Self {
        Self {
            food: u64::from(cost.food) * MICRO,
            wood: u64::from(cost.wood) * MICRO,
            gold: u64::from(cost.gold) * MICRO,
        }
    }

    /// What it holds of `resource`, micro-units.
    pub fn get(&self, resource: Resource) -> u64 {
        match resource {
            Resource::Food => self.food,
            Resource::Wood => self.wood,
            Resource::Gold => self.gold,
        }
    }

    pub fn add(&mut self, resource: Resource, micro: u64) {
        *self.slot(resource) += micro;
    }

    /// Whether this stock holds at least `price` of every resource.
    pub fn covers(&self, price: &Stock) -> bool {
        self.food >= price.food && self.wood >= price.wood && self.gold >= price.gold
    }

    /// Takes `price` out; what the stock does not hold is not taken (check [`covers`](Self::covers)
    /// first).
    pub fn pay(&mut self, price: &Stock) {
        self.food = self.food.saturating_sub(price.food);
        self.wood = self.wood.saturating_sub(price.wood);
        self.gold = self.gold.saturating_sub(price.gold);
    }

    /// What this stock lacks of `price`, in whole units (rounded up).
    pub fn shortfall(&self, price: &Stock) -> Shortfall {
        let short = |have: u64, need: u64| need.saturating_sub(have).div_ceil(MICRO);
        Shortfall {
            food: short(self.food, price.food),
            wood: short(self.wood, price.wood),
            gold: short(self.gold, price.gold),
        }
    }

    /// Whole units of `resource`, rounded down: what the player is shown.
    pub fn whole(&self, resource: Resource) -> u64 {
        self.get(resource) / MICRO
    }

    fn slot(&mut self, resource: Resource) -> &mut u64 {
        match resource {
            Resource::Food => &mut self.food,
            Resource::Wood => &mut self.wood,
            Resource::Gold => &mut self.gold,
        }
    }
}

/// Every player's stock (a resource), ordered by player.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stocks(pub BTreeMap<PlayerId, Stock>);

/// How much of each resource a price is short by, whole units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shortfall {
    pub food: u64,
    pub wood: u64,
    pub gold: u64,
}

/// A player's population: what their units take and what their buildings provide, the latter
/// Takes `price` from `player`'s stock if it covers it; otherwise what it lacks.
pub(super) fn charge(world: &mut World, player: PlayerId, price: &Stock) -> Result<(), Shortfall> {
    let Some(mut stocks) = world.get_resource_mut::<Stocks>() else {
        return Err(Stock::default().shortfall(price));
    };
    let stock = stocks.0.entry(player).or_default();
    if !stock.covers(price) {
        return Err(stock.shortfall(price));
    }
    stock.pay(price);
    Ok(())
}

/// capped by the match rules. Counted when asked, never stored, so it cannot drift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Population {
    pub used: u32,
    pub cap: u32,
}

pub fn population(world: &World, player: PlayerId) -> Population {
    let Some(data) = world.get_resource::<GameData>() else {
        return Population { used: 0, cap: 0 };
    };
    let modifiers = world.get_resource::<super::Modifiers>();
    let used = world
        .query::<&SimUnit>()
        .iter()
        .filter(|u| u.owner == player)
        .filter_map(|u| {
            data.unit(&u.kind)
                .map(|d| super::modifiers::pop_of(modifiers.as_deref(), player, d))
        })
        .sum::<u32>()
        + super::garrison::population(world, player, &data);
    // A building gives its room once it stands.
    let provided: u32 = world
        .query::<(&SimBuilding, Option<&Construction>)>()
        .iter()
        .filter(|(b, site)| b.owner == player && site.is_none())
        .map(|(b, _)| b)
        .filter_map(|b| data.buildings.get(&b.kind).map(|d| d.pop))
        .sum();
    Population {
        used,
        cap: provided.min(data.rules.pop_cap),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_design_rates_are_whole_micro_units_per_step() {
        for (rate, micro) in [
            (0.45, 22_500),
            (0.35, 17_500),
            (0.40, 20_000),
            (0.33, 16_500),
            (0.30, 15_000),
        ] {
            assert_eq!(per_step(rate), micro, "{rate}");
            assert_eq!(
                micro * u64::from(HZ),
                (f64::from(rate) * MICRO as f64).round() as u64,
                "{rate}/s exactly"
            );
        }
    }
}
