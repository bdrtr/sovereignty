//! Caravans and trade ships (design document, sections 2 and 7): sent to another of its owner's
//! buildings it trades at — a caravan's market, a trade ship's harbour — a trader goes there and
//! back to its own, and each time it comes home brings gold in proportion to the distance between
//! the two (the match rules' `gold_per_metre`, times its owner's Trade Routes and its own
//! `trade_gold`: a trade ship's 30% more). It keeps going until it is given another order. With
//! allied markets (a later phase) a caravan will bring 30% more.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::building::{SimBuilding, STAND_OFF};
use super::economy::{Stocks, MICRO};
use super::ids::{SimId, SimIndex};
use super::unit::SimUnit;
use super::PlayerId;
use crate::data::{GameData, Resource, Stat};

/// How close to a market's footprint a caravan counts as there, metres (a ship a cell farther: it
/// stops on the water before the harbour's pier).
const ARRIVED: f32 = 1.5;

/// A caravan's run between two markets (a component).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Trader {
    /// The market it is paid at.
    pub home: SimId,
    /// The one it goes to and back from.
    pub away: SimId,
    /// Walking home (paid when it gets there), else out.
    pub homeward: bool,
}
gizmo::core::impl_component!(Trader);

/// The building id `unit` trades at, if it is a trader.
pub(super) fn trades_at(world: &World, unit: Entity) -> Option<String> {
    let kind = world.query::<&SimUnit>().get(unit)?.kind.clone();
    world
        .get_resource::<GameData>()?
        .unit(&kind)?
        .trades_at
        .clone()
}

/// Whether `building` is one of `player`'s finished buildings of id `kind`.
fn post(world: &World, player: PlayerId, building: SimId, kind: &str) -> bool {
    let Some(e) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(building))
    else {
        return false;
    };
    world
        .query::<&SimBuilding>()
        .get(e)
        .is_some_and(|b| b.owner == player && b.kind == kind)
        && world.query::<&super::Construction>().get(e).is_none()
}

/// Sends `unit` (a trader of `player`'s) trading between its nearest building of the kind it trades
/// at and `away`. Nothing happens if it has none of its owner's but `away`, or `away` is not one.
pub(super) fn start(world: &mut World, player: PlayerId, unit: Entity, away: SimId) {
    let Some(kind) = trades_at(world, unit) else {
        return;
    };
    if !post(world, player, away, &kind) {
        return;
    }
    let Some(at) = world.query::<&Transform>().get(unit).map(|t| t.position) else {
        return;
    };
    // Home: the owner's market nearest the caravan, other than where it is going; ties by id.
    let home = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let buildings = world.query::<(&SimBuilding, &Transform)>();
        let found = index
            .iter()
            .filter(|(id, _)| *id != away && post(world, player, *id, &kind))
            .filter_map(|(id, e)| buildings.get(e).map(|(_, t)| (id, t.position.distance(at))))
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
            .map(|(id, _)| id);
        found
    };
    let Some(home) = home else { return };
    world.add_component(
        unit,
        Trader {
            home,
            away,
            homeward: false,
        },
    );
    walk_to(world, unit, away);
}

/// A move, a stop or any other order ends the run.
pub(super) fn stop(world: &mut World, unit: Entity) {
    if world.query::<&Trader>().get(unit).is_some() {
        world.remove_component::<Trader>(unit);
    }
}

/// One step of every caravan's run, in id order.
pub(super) fn step(world: &mut World) {
    let traders: Vec<(Entity, Trader)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let traders = world.query::<&Trader>();
        index
            .iter()
            .filter_map(|(_, e)| traders.get(e).map(|t| (e, *t)))
            .collect()
    };
    for (unit, trader) in traders {
        let goal = if trader.homeward {
            trader.home
        } else {
            trader.away
        };
        let (Some(goal_at), Some(other_at)) = (
            market_at(world, goal),
            market_at(
                world,
                if trader.homeward {
                    trader.away
                } else {
                    trader.home
                },
            ),
        ) else {
            // A market is gone: the run is over.
            stop(world, unit);
            continue;
        };
        let at = world
            .query::<&Transform>()
            .get(unit)
            .map_or(Vec3::ZERO, |t| t.position);
        let afloat = if super::combat::afloat(world, unit) {
            crate::grid::CELL_SIZE
        } else {
            0.0
        };
        if goal_at.0.distance_to(goal_at.1, at) > STAND_OFF + ARRIVED + afloat {
            continue;
        }
        if trader.homeward {
            pay(world, unit, goal_at.1.distance(other_at.1));
        }
        if let Some(mut t) = world.query_mut::<&mut Trader>().get_mut(unit) {
            t.homeward = !t.homeward;
        }
        walk_to(
            world,
            unit,
            if trader.homeward {
                trader.away
            } else {
                trader.home
            },
        );
    }
}

/// The caravan is home from a run of `distance` metres each way: its owner gets the gold.
fn pay(world: &mut World, unit: Entity, distance: f32) {
    let Some((owner, kind)) = world
        .query::<&SimUnit>()
        .get(unit)
        .map(|u| (u.owner, u.kind.clone()))
    else {
        return;
    };
    let Some(data) = world.get_resource::<GameData>() else {
        return;
    };
    let tags = data.unit(&kind).map(|u| u.tags.clone()).unwrap_or_default();
    let own = data.unit(&kind).and_then(|u| u.trade_gold).unwrap_or(1.0);
    let per_metre = data.rules.market.gold_per_metre;
    drop(data);
    let factor = own
        * world
            .get_resource::<super::Modifiers>()
            .map_or(1.0, |m| m.factor(owner, &tags, Stat::TradeGold));
    let gold = (f64::from(distance) * f64::from(per_metre) * f64::from(factor) * MICRO as f64)
        .round() as u64;
    if let Some(mut stocks) = world.get_resource_mut::<Stocks>() {
        stocks.0.entry(owner).or_default().add(Resource::Gold, gold);
    }
    super::stats::count(world, owner, |r| r.earned += gold);
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    tracing::debug!(step, owner = owner.0, unit = %kind, distance, gold = gold / MICRO, "trader home with gold");
}

fn market_at(world: &World, market: SimId) -> Option<(SimBuilding, Vec3)> {
    let e = world.get_resource::<SimIndex>()?.entity(market)?;
    world
        .query::<(&SimBuilding, &Transform)>()
        .get(e)
        .map(|(b, t)| (b.clone(), t.position))
}

fn walk_to(world: &mut World, unit: Entity, market: SimId) {
    let Some((b, centre)) = market_at(world, market) else {
        return;
    };
    let from = world
        .query::<&Transform>()
        .get(unit)
        .map_or(centre, |t| t.position);
    let spot = b.stand_spot(centre, from);
    let Some(who) = world.query::<&NavAgent>().get(unit).map(|a| a.mover()) else {
        return;
    };
    // A ship goes to the water nearest that side.
    let spot = if who.travel == gizmo::ai::Travel::Land {
        spot
    } else {
        super::march::nearest_open(world, who, spot)
    };
    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(unit) {
        agent.set_target(spot);
    }
}
