//! The market's barter (design document, section 2): food and wood are bought and sold for gold in
//! lots; each trade moves that resource's price — what is bought dearer, what is sold cheaper — and
//! the price drifts back to balance over the match rules' `recovery` seconds. Each player has their
//! own prices.
//!
//! Prices are kept in milli-gold a lot, integers, so they come out the same on every machine.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::building::SimBuilding;
use super::clock::HZ;
use super::construction::Construction;
use super::economy::{charge, Shortfall, Stock, Stocks, MICRO};
use super::ids::{SimId, SimIndex};
use super::PlayerId;
use crate::data::{GameData, MarketRules, Resource};

/// A milli-gold.
const MILLI: u64 = 1000;

/// One resource's price for one player: where it stands and how fast it drifts back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Price {
    /// Milli-gold a lot.
    pub now: u64,
    /// Milli-gold a step it moves back toward balance: set at each trade so the whole way back
    /// takes `recovery` seconds.
    pub drift: u64,
}

/// Every player's food and wood prices (a resource); a player who has not traded is at balance.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Prices(pub BTreeMap<(PlayerId, Resource), Price>);

impl Prices {
    /// `player`'s price of a lot of `resource` now, whole gold, rounded to the nearest.
    pub fn gold(&self, rules: &MarketRules, player: PlayerId, resource: Resource) -> u64 {
        (self.price(rules, player, resource).now + MILLI / 2) / MILLI
    }

    fn price(&self, rules: &MarketRules, player: PlayerId, resource: Resource) -> Price {
        self.0.get(&(player, resource)).copied().unwrap_or(Price {
            now: balance(rules),
            drift: 0,
        })
    }
}

fn balance(rules: &MarketRules) -> u64 {
    u64::from(rules.price) * MILLI
}

/// A lot's price at balance, milli-gold.
#[cfg(test)]
pub(super) fn balance_price(rules: &MarketRules) -> u64 {
    balance(rules)
}

/// Why a trade did not happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not the player's finished market, or gold traded for gold.
    NotHere,
    CannotAfford(Shortfall),
}

/// `player` buys (or sells) a lot of `resource` at `market`.
pub(super) fn barter(
    world: &mut World,
    player: PlayerId,
    market: SimId,
    resource: Resource,
    buy: bool,
) -> Result<u64, Refused> {
    let rules = world
        .get_resource::<GameData>()
        .map(|d| d.rules.market)
        .ok_or(Refused::NotHere)?;
    if resource == Resource::Gold || !is_market(world, player, market) {
        return Err(Refused::NotHere);
    }
    let price = world.get_resource::<Prices>().map_or(
        Price {
            now: balance(&rules),
            drift: 0,
        },
        |p| p.price(&rules, player, resource),
    );
    let gold = (price.now + MILLI / 2) / MILLI;
    let lot = u64::from(rules.lot) * MICRO;
    let mut goods = Stock::default();
    goods.add(resource, lot);
    let mut coin = Stock::default();
    coin.add(Resource::Gold, gold * MICRO);
    if buy {
        charge(world, player, &coin).map_err(Refused::CannotAfford)?;
        world
            .get_resource_mut::<Stocks>()
            .expect("sim::setup")
            .0
            .entry(player)
            .or_default()
            .add(resource, lot);
    } else {
        charge(world, player, &goods).map_err(Refused::CannotAfford)?;
        world
            .get_resource_mut::<Stocks>()
            .expect("sim::setup")
            .0
            .entry(player)
            .or_default()
            .add(Resource::Gold, gold * MICRO);
    }
    // What is bought dearer, what is sold cheaper; back to balance over `recovery`.
    let share = rules.slip
        + world
            .get_resource::<super::modifiers::Modifiers>()
            .map_or(0.0, |m| {
                m.bonus(
                    player,
                    &[super::modifiers::MARKET.to_string()],
                    crate::data::Stat::Slip,
                )
            });
    let slip = (price.now as f64 * f64::from(share.max(0.0))).round() as u64;
    let now = if buy {
        price.now + slip
    } else {
        price.now.saturating_sub(slip).max(MILLI)
    };
    let steps = (f64::from(rules.recovery) * f64::from(HZ)).round().max(1.0) as u64;
    let drift = now.abs_diff(balance(&rules)).div_ceil(steps);
    world
        .get_resource_mut::<Prices>()
        .expect("sim::setup inserts Prices")
        .0
        .insert((player, resource), Price { now, drift });
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    tracing::debug!(
        step,
        player = player.0,
        ?resource,
        buy,
        gold,
        price = now,
        "bartered"
    );
    Ok(gold)
}

/// One step: every price a step back toward balance.
pub(super) fn step(world: &mut World) {
    let Some(rules) = world.get_resource::<GameData>().map(|d| d.rules.market) else {
        return;
    };
    let Some(mut prices) = world.get_resource_mut::<Prices>() else {
        return;
    };
    let target = balance(&rules);
    for p in prices.0.values_mut() {
        p.now = if p.now > target {
            (p.now - p.drift).max(target)
        } else {
            (p.now + p.drift).min(target)
        };
        if p.now == target {
            p.drift = 0;
        }
    }
    prices.0.retain(|_, p| p.now != target);
}

/// Whether `market` is one of `player`'s finished buildings that trade.
pub(super) fn is_market(world: &World, player: PlayerId, market: SimId) -> bool {
    let Some(e) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(market))
    else {
        return false;
    };
    let Some(b) = world
        .query::<&SimBuilding>()
        .get(e)
        .filter(|b| b.owner == player)
        .map(|b| b.kind.clone())
    else {
        return false;
    };
    world.query::<&Construction>().get(e).is_none()
        && world
            .get_resource::<GameData>()
            .is_some_and(|d| d.buildings.get(&b).is_some_and(|d| d.trades))
}
