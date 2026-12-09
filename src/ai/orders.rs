//! A computer player's orders of one weighing, gathered before they go into the command queue:
//! what it has left to spend (a step it cannot pay for keeps its price back from the later ones,
//! so the stock is saved for it) and which villagers already have an order.

use std::collections::BTreeSet;

use gizmo::prelude::*;

use super::own::{Own, Villager};
use crate::data::Cost;
use crate::sim::{CommandKind, SimId, SimIndex, Stock, Task};

/// The orders and what is left.
pub struct Orders {
    pub given: Vec<CommandKind>,
    stock: Stock,
    busy: BTreeSet<SimId>,
    /// What the steps it could not pay for were short of, together.
    pub short: Stock,
}

impl Orders {
    pub fn new(stock: Stock) -> Self {
        Self {
            given: Vec::new(),
            stock,
            busy: BTreeSet::new(),
            short: Stock::default(),
        }
    }

    /// Pays `price` out of what is left if it covers it, and says so; if not, keeps it back
    /// (what is left of each resource goes down by it, to none) and says no.
    pub fn pay(&mut self, price: Cost) -> bool {
        let price = Stock::from_cost(price);
        if self.stock.covers(&price) {
            self.stock.pay(&price);
            true
        } else {
            self.short.food += price.food.saturating_sub(self.stock.food);
            self.short.wood += price.wood.saturating_sub(self.stock.wood);
            self.short.gold += price.gold.saturating_sub(self.stock.gold);
            self.stock = Stock {
                food: self.stock.food.saturating_sub(price.food),
                wood: self.stock.wood.saturating_sub(price.wood),
                gold: self.stock.gold.saturating_sub(price.gold),
            };
            false
        }
    }

    /// Its villagers free for an order: not building, not ordered this weighing; the nearest
    /// `at` first, ties by id.
    pub fn spare<'a>(&self, own: &'a Own, at: Vec2) -> Vec<&'a Villager> {
        let mut free: Vec<&Villager> = own
            .villagers
            .iter()
            .filter(|v| !matches!(v.task, Task::Build(_)) && !self.busy.contains(&v.id))
            .collect();
        free.sort_by(|a, b| {
            a.at.distance(at)
                .total_cmp(&b.at.distance(at))
                .then(a.id.cmp(&b.id))
        });
        free
    }

    /// Gives `order` to `villagers` (who are then busy).
    pub fn give(&mut self, order: CommandKind, villagers: &[SimId]) {
        self.busy.extend(villagers.iter().copied());
        self.given.push(order);
    }

    /// Keeps `unit` out of the orders still to be given: it has its own to carry on with.
    pub fn hold(&mut self, unit: SimId) {
        self.busy.insert(unit);
    }

    /// Whether `villager` already has an order this weighing.
    pub fn is_busy(&self, villager: SimId) -> bool {
        self.busy.contains(&villager)
    }
}

/// `order` to move or attack with only the units that can get there (`sim::reach`): a unit on
/// foot is not sent over the water to an island, or across a river with no ford or bridge, where
/// its route would fail on every search; it stays where it is for the next weighing. `None` when
/// none of them can. Any other order as it is.
pub fn within_reach(world: &World, order: CommandKind) -> Option<CommandKind> {
    let index = world.get_resource::<SimIndex>()?;
    let place = |id: SimId| {
        index
            .entity(id)
            .and_then(|e| world.query::<&Transform>().get(e).map(|t| t.position))
    };
    let (units, to) = match &order {
        CommandKind::Move { units, to } => (units, Some(Vec3::new(to.x, 0.0, to.y))),
        CommandKind::Attack { units, target } => (units, place(*target)),
        _ => return Some(order),
    };
    let Some(to) = to else { return Some(order) };
    let kept: Vec<SimId> = units
        .iter()
        .copied()
        .filter(|&u| {
            index
                .entity(u)
                .is_none_or(|e| crate::sim::reach::can_get_to(world, e, to))
        })
        .collect();
    if kept.len() == units.len() {
        return Some(order);
    }
    tracing::debug!(
        units = units.len(),
        kept = kept.len(),
        x = to.x,
        z = to.z,
        "a computer order left out those who cannot get there"
    );
    match order {
        _ if kept.is_empty() => None,
        CommandKind::Move { to, .. } => Some(CommandKind::Move { units: kept, to }),
        CommandKind::Attack { target, .. } => Some(CommandKind::Attack {
            units: kept,
            target,
        }),
        other => Some(other),
    }
}
