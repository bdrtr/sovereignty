//! Winning and losing (design document, section 8, "Kazanma koşulları"):
//!
//! - **Conquest**, always on: a player with none of the buildings the rules keep them in the match
//!   by (every town center and castle) and no soldier left is defeated; the last one standing wins.
//! - **Sovereignty**: the first to reach the target wins (`sim::sovereignty` counts the points; two
//!   reaching it in the same step, the one with more, then the first player).
//! - **Wonder**: a finished wonder standing the rules' time (five minutes) wins for its owner;
//!   everyone is told when one is finished, so they can go and pull it down.
//!
//! Once someone has won, the match is over and nothing here changes again. A soldier is a unit
//! with an attack that the rules do not leave out (villagers).

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

use gizmo::prelude::*;

use super::building::SimBuilding;
use super::clock::HZ;
use super::construction::Construction;
use super::economy::Stocks;
use super::ids::{SimId, SimIndex};
use super::notice::{tell, NoticeKind};
use super::sovereignty::Sovereignty;
use super::unit::SimUnit;
use super::{PlayerId, SimClock};
use crate::data::GameData;

/// How a match was won.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Victory {
    Conquest,
    Sovereignty,
    Wonder,
}

/// How the match stands (a resource).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub defeated: BTreeSet<PlayerId>,
    /// The winner, once there is one, and how they won.
    pub winner: Option<PlayerId>,
    pub how: Option<Victory>,
    /// The finished wonders standing: whose, and the step each was finished.
    pub wonders: BTreeMap<SimId, (PlayerId, u64)>,
}

impl Outcome {
    pub(super) fn hash_into<H: Hasher>(&self, h: &mut H) {
        self.defeated.hash(h);
        (self.winner, self.how).hash(h);
        self.wonders.hash(h);
    }

    /// The steps left until the first finished wonder standing wins, and whose it is.
    pub fn wonder_countdown(&self, now: u64, hold: f32) -> Option<(PlayerId, u64)> {
        let hold = (hold * HZ as f32).round() as u64;
        self.wonders.values().map(|(p, at)| (*p, (at + hold).saturating_sub(now))).min_by_key(|(p, left)| (*left, *p))
    }
}

pub(super) fn step(world: &mut World) {
    if world.get_resource::<Outcome>().is_none_or(|o| o.winner.is_some()) {
        return;
    }
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let players: Vec<PlayerId> = world.get_resource::<Stocks>().map(|s| s.0.keys().copied().collect()).unwrap_or_default();
    let Some((rules, target)) = world.get_resource::<GameData>().map(|d| (d.rules.victory.clone(), d.rules.sovereignty.target)) else { return };

    // Who still stands: a building the rules keep them by, or a soldier.
    let (standing, wonders): (BTreeSet<PlayerId>, BTreeMap<SimId, PlayerId>) = {
        let data = world.get_resource::<GameData>().expect("read above");
        let sites = world.query::<&Construction>();
        let buildings = world.query::<&SimBuilding>();
        let mut standing: BTreeSet<PlayerId> = buildings.iter().filter(|b| rules.keeps.contains(&b.kind)).map(|b| b.owner).collect();
        let soldier = |kind: &str| data.unit(kind).is_some_and(|d| d.attack.is_some() && !d.tags.iter().any(|t| rules.not_soldiers.contains(t)));
        standing.extend(world.query::<&SimUnit>().iter().filter(|u| soldier(&u.kind)).map(|u| u.owner));
        let wonder = |kind: &str| data.buildings.get(kind).is_some_and(|d| d.tags.iter().any(|t| t == "wonder"));
        let wonders = world
            .get_resource::<SimIndex>()
            .map(|index| {
                index
                    .iter()
                    .filter_map(|(id, e)| buildings.get(e).filter(|b| sites.get(e).is_none() && wonder(&b.kind)).map(|b| (id, b.owner)))
                    .collect()
            })
            .unwrap_or_default();
        (standing, wonders)
    };
    let points: Vec<(PlayerId, f64)> = world.get_resource::<Sovereignty>().map(|s| players.iter().map(|p| (*p, s.of(*p))).collect()).unwrap_or_default();

    let mut told = Vec::new();
    {
        let mut outcome = world.get_resource_mut::<Outcome>().expect("checked above");
        // Conquest.
        for &player in &players {
            if !standing.contains(&player) && outcome.defeated.insert(player) {
                tracing::info!(step, player = player.0, "player defeated: no town center, castle or soldier left");
            }
        }
        // The wonders: a new one is timed from now, a fallen one forgotten.
        outcome.wonders.retain(|id, _| wonders.contains_key(id));
        for (id, owner) in wonders {
            if let std::collections::btree_map::Entry::Vacant(v) = outcome.wonders.entry(id) {
                v.insert((owner, step));
                tracing::info!(step, player = owner.0, wonder = id.0, "wonder finished: it wins if it stands");
                told.push(owner);
            }
        }
        let left: Vec<PlayerId> = players.iter().copied().filter(|p| !outcome.defeated.contains(p)).collect();
        let reached = points.iter().filter(|(p, n)| *n >= f64::from(target) && !outcome.defeated.contains(p)).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        let won = if let Some(&(p, _)) = reached {
            Some((p, Victory::Sovereignty))
        } else if let Some((p, 0)) = outcome.wonder_countdown(step, rules.wonder_hold) {
            Some((p, Victory::Wonder))
        } else if !outcome.defeated.is_empty() && left.len() == 1 {
            Some((left[0], Victory::Conquest))
        } else {
            None
        };
        if let Some((winner, how)) = won {
            outcome.winner = Some(winner);
            outcome.how = Some(how);
            tracing::info!(step, player = winner.0, ?how, "match won");
        }
    }
    for who in told {
        for &p in &players {
            tell(world, p, NoticeKind::WonderStanding { who });
        }
    }
}
