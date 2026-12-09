//! Sovereignty points (design document, section 8): every step, each player earns, for every
//! region they hold, its worth times their age's multiplier (and their factor on points from
//! regions: the Divan's 15%), and for every finished wonder of theirs the rules' points — each a
//! second, by the step's share of it:
//!
//! `points/s = Σ (region's worth × age multiplier) × region factor + wonder points × wonders`
//!
//! What wins on them, and the bar that shows them, come with the items after this one. Kept in
//! `f64`: 6,000 points in twentieths of a second stay exact enough to compare between machines,
//! and the same steps add them in the same order everywhere.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::age;
use super::building::SimBuilding;
use super::clock::DT;
use super::construction::Construction;
use super::economy::Stocks;
use super::modifiers::Modifiers;
use super::region::Regions;
use super::PlayerId;
use crate::data::{GameData, Stat};

/// Every player's points (a resource).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sovereignty(pub BTreeMap<PlayerId, f64>);

impl Sovereignty {
    pub fn of(&self, player: PlayerId) -> f64 {
        self.0.get(&player).copied().unwrap_or(0.0)
    }

    pub(super) fn hash_into<H: std::hash::Hasher>(&self, h: &mut H) {
        use std::hash::Hash;
        for (player, points) in &self.0 {
            (player, points.to_bits()).hash(h);
        }
    }
}

/// What `player` earns a second now.
pub fn rate(world: &World, player: PlayerId) -> f64 {
    let (Some(data), Some(regions)) = (
        world.get_resource::<GameData>(),
        world.get_resource::<Regions>(),
    ) else {
        return 0.0;
    };
    let rules = &data.rules;
    let multiplier = rules
        .sovereignty
        .age
        .get(&age::of(world, player))
        .copied()
        .unwrap_or(1.0) as f64
        * world
            .get_resource::<Modifiers>()
            .map_or(1.0, |m| m.regions(player, Stat::RegionPoints)) as f64;
    let held: f64 = regions
        .list
        .iter()
        .filter(|r| r.owner == Some(player))
        .map(|r| regions.value(r.id, &rules.regions) as f64)
        .sum();
    let sites = world.query::<&Construction>();
    let wonders = world
        .query::<(Entity, &SimBuilding)>()
        .iter()
        .filter(|(e, b)| {
            b.owner == player
                && sites.get(*e).is_none()
                && data
                    .buildings
                    .get(&b.kind)
                    .is_some_and(|d| d.tags.iter().any(|t| t == "wonder"))
        })
        .count();
    held * multiplier + rules.sovereignty.wonder as f64 * wonders as f64
}

pub(super) fn step(world: &mut World) {
    let players: Vec<PlayerId> = world
        .get_resource::<Stocks>()
        .map(|s| s.0.keys().copied().collect())
        .unwrap_or_default();
    let earned: Vec<(PlayerId, f64)> = players
        .into_iter()
        .map(|p| (p, rate(world, p) * DT as f64))
        .collect();
    let Some(mut points) = world.get_resource_mut::<Sovereignty>() else {
        return;
    };
    for (player, gain) in earned {
        *points.0.entry(player).or_default() += gain;
    }
}
