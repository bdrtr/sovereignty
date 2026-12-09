//! Region tax (design document, section 8: "elde tutulan her bölge 0,5 altın/sn verir"): every step,
//! each player is paid, into their main stock, the rules' gold a second for every region they hold
//! — 25% more for one linked to their town center (section 2) — times their tax factor (the tax
//! ledger, banking, the Byzantines), by the step's share of it, rounded to the micro-unit. Nothing
//! to carry home: a region's tax is not gathered.

use gizmo::prelude::*;

use super::clock::HZ;
use super::economy::{Stocks, MICRO};
use super::modifiers::Modifiers;
use super::region::Regions;
use super::PlayerId;
use crate::data::{GameData, Resource, Stat};

/// What `player`'s regions pay them now, gold a second.
pub fn rate(world: &World, player: PlayerId) -> f64 {
    let (Some(data), Some(regions)) = (
        world.get_resource::<GameData>(),
        world.get_resource::<Regions>(),
    ) else {
        return 0.0;
    };
    let rules = &data.rules.regions;
    let factor = world
        .get_resource::<Modifiers>()
        .map_or(1.0, |m| m.regions(player, Stat::Tax)) as f64;
    let each: f64 = regions
        .list
        .iter()
        .filter(|r| r.owner == Some(player))
        .map(|r| {
            rules.tax as f64
                * if r.linked {
                    rules.linked_tax as f64
                } else {
                    1.0
                }
        })
        .sum();
    each * factor
}

pub(super) fn step(world: &mut World) {
    let Some(players) = world
        .get_resource::<Stocks>()
        .map(|s| s.0.keys().copied().collect::<Vec<PlayerId>>())
    else {
        return;
    };
    let paid: Vec<(PlayerId, u64)> = players
        .into_iter()
        .map(|p| {
            (
                p,
                (rate(world, p) * MICRO as f64 / HZ as f64).round() as u64,
            )
        })
        .collect();
    let paid: Vec<(PlayerId, u64)> = paid.into_iter().filter(|(_, m)| *m > 0).collect();
    if let Some(mut stocks) = world.get_resource_mut::<Stocks>() {
        for &(player, micro) in &paid {
            stocks
                .0
                .entry(player)
                .or_default()
                .add(Resource::Gold, micro);
        }
    }
    for (player, micro) in paid {
        super::stats::count(world, player, |r| r.earned += micro);
    }
}
