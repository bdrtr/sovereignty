//! Winning and losing (design document, section 8, "Kazanma koşulları"):
//!
//! - **Conquest**, always on: a player with none of the buildings the rules keep them in the match
//!   by (every town center and castle) and no soldier left is defeated; the last one standing wins.
//! - **Sovereignty**: the first to reach the target wins (`sim::sovereignty` counts the points; two
//!   reaching it in the same step, the one with more, then the first player).
//! - **Wonder**: a finished wonder standing the rules' time (five minutes) wins for its owner;
//!   everyone is told when one is finished, so they can go and pull it down.
//!
//! The match's settings (`sim::settings`) can turn the last two off: with no target no one wins by
//! points and no one is warned near it; with no wonder victory no wonder is timed.
//!
//! Once someone has won, the match is over and nothing here changes again. A soldier is a unit
//! with an attack that the rules do not leave out (villagers).
//!
//! And section 8's balance rules: a player reaching the rules' share of the target (75%) is
//! announced to everyone, once, and their town center shows on everyone's map for a minute
//! ([`Outcome::revealed`], which `sim::sight` reads); a player who surrenders is defeated at once
//! (alone; in a team game their units would go to a teammate, and there are no teams yet); and one
//! holding at most one region while another holds more trains units faster ([`resistance`]).

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

use gizmo::prelude::*;

use super::building::SimBuilding;
use super::clock::HZ;
use super::construction::Construction;
use super::economy::Stocks;
use super::ids::{SimId, SimIndex};
use super::notice::{tell, NoticeKind};
use super::region::Regions;
use super::sovereignty::Sovereignty;
use super::unit::SimUnit;
use super::{PlayerId, SimClock};
use crate::data::GameData;

/// How a match was won.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Victory {
    Conquest,
    /// The others surrendered.
    Surrender,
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
    /// Those who gave up.
    pub surrendered: BTreeSet<PlayerId>,
    /// Those announced near the target, and the step until which their town center shows.
    pub revealed: BTreeMap<PlayerId, u64>,
}

impl Outcome {
    pub(super) fn hash_into<H: Hasher>(&self, h: &mut H) {
        self.defeated.hash(h);
        (self.winner, self.how).hash(h);
        self.wonders.hash(h);
        self.surrendered.hash(h);
        self.revealed.hash(h);
    }

    /// The steps left until the first finished wonder standing wins, and whose it is.
    pub fn wonder_countdown(&self, now: u64, hold: f32) -> Option<(PlayerId, u64)> {
        let hold = (hold * HZ as f32).round() as u64;
        self.wonders
            .values()
            .map(|(p, at)| (*p, (at + hold).saturating_sub(now)))
            .min_by_key(|(p, left)| (*left, *p))
    }
}

/// `player` gives up: defeated now, everyone told.
pub(super) fn surrender(world: &mut World, player: PlayerId) {
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    {
        let Some(mut outcome) = world.get_resource_mut::<Outcome>() else {
            return;
        };
        if outcome.winner.is_some() || !outcome.surrendered.insert(player) {
            return;
        }
        outcome.defeated.insert(player);
    }
    tracing::info!(step, player = player.0, "player surrendered");
    let players: Vec<PlayerId> = world
        .get_resource::<Stocks>()
        .map(|s| s.0.keys().copied().collect())
        .unwrap_or_default();
    for p in players {
        tell(world, p, NoticeKind::Surrendered { who: player });
    }
}

/// The factor on `player`'s training speed from section 8's "Direniş": the rules' while they hold
/// at most the rules' regions and another holds more, 1 otherwise.
pub fn resistance(world: &World, player: PlayerId) -> f32 {
    let (Some(data), Some(regions)) = (
        world.get_resource::<GameData>(),
        world.get_resource::<Regions>(),
    ) else {
        return 1.0;
    };
    let rules = &data.rules.sovereignty;
    let mut held: BTreeMap<PlayerId, u32> = BTreeMap::new();
    for r in &regions.list {
        if let Some(o) = r.owner {
            *held.entry(o).or_default() += 1;
        }
    }
    let mine = held.get(&player).copied().unwrap_or(0);
    let behind =
        mine <= rules.resistance_regions && held.iter().any(|(p, n)| *p != player && *n > mine);
    if behind {
        rules.resistance_train
    } else {
        1.0
    }
}

pub(super) fn step(world: &mut World) {
    if world
        .get_resource::<Outcome>()
        .is_none_or(|o| o.winner.is_some())
    {
        return;
    }
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let players: Vec<PlayerId> = world
        .get_resource::<Stocks>()
        .map(|s| s.0.keys().copied().collect())
        .unwrap_or_default();
    let Some((rules, target, warn_at, reveal)) = world.get_resource::<GameData>().map(|d| {
        let s = &d.rules.sovereignty;
        (
            d.rules.victory.clone(),
            s.target,
            s.warn_at,
            (s.reveal * HZ as f32).round() as u64,
        )
    }) else {
        return;
    };
    // The match's settings: no target, no sovereignty victory and no warning; no wonder victory,
    // no wonder timed.
    let settings = world
        .get_resource::<super::settings::MatchSettings>()
        .map(|s| (s.target.is_some(), s.wonder_victory));
    let (by_points, by_wonder) = settings.unwrap_or((true, true));

    // Who still stands: a building the rules keep them by, or a soldier.
    let (standing, wonders): (BTreeSet<PlayerId>, BTreeMap<SimId, PlayerId>) = {
        let data = world.get_resource::<GameData>().expect("read above");
        let sites = world.query::<&Construction>();
        let buildings = world.query::<&SimBuilding>();
        let mut standing: BTreeSet<PlayerId> = buildings
            .iter()
            .filter(|b| rules.keeps.contains(&b.kind))
            .map(|b| b.owner)
            .collect();
        let soldier = |kind: &str| {
            data.unit(kind).is_some_and(|d| {
                d.attack.is_some() && !d.tags.iter().any(|t| rules.not_soldiers.contains(t))
            })
        };
        standing.extend(
            world
                .query::<&SimUnit>()
                .iter()
                .filter(|u| soldier(&u.kind))
                .map(|u| u.owner),
        );
        let wonder = |kind: &str| {
            data.buildings
                .get(kind)
                .is_some_and(|d| d.tags.iter().any(|t| t == "wonder"))
        };
        let wonders = world
            .get_resource::<SimIndex>()
            .map(|index| {
                index
                    .iter()
                    .filter_map(|(id, e)| {
                        buildings
                            .get(e)
                            .filter(|b| sites.get(e).is_none() && wonder(&b.kind))
                            .map(|b| (id, b.owner))
                    })
                    .collect()
            })
            .unwrap_or_default();
        (standing, if by_wonder { wonders } else { BTreeMap::new() })
    };
    let points: Vec<(PlayerId, f64)> = world
        .get_resource::<Sovereignty>()
        .map(|s| players.iter().map(|p| (*p, s.of(*p))).collect())
        .unwrap_or_default();

    let mut told = Vec::new();
    let mut near = Vec::new();
    {
        let mut outcome = world.get_resource_mut::<Outcome>().expect("checked above");
        // Conquest.
        for &player in &players {
            if !standing.contains(&player) && outcome.defeated.insert(player) {
                tracing::info!(
                    step,
                    player = player.0,
                    "player defeated: no town center, castle or soldier left"
                );
            }
        }
        // The wonders: a new one is timed from now, a fallen one forgotten.
        outcome.wonders.retain(|id, _| wonders.contains_key(id));
        for (id, owner) in wonders {
            if let std::collections::btree_map::Entry::Vacant(v) = outcome.wonders.entry(id) {
                v.insert((owner, step));
                tracing::info!(
                    step,
                    player = owner.0,
                    wonder = id.0,
                    "wonder finished: it wins if it stands"
                );
                told.push(owner);
            }
        }
        // Three quarters of the way: once each.
        for &(p, n) in points.iter().filter(|_| by_points) {
            if n >= f64::from(target) * f64::from(warn_at) && !outcome.revealed.contains_key(&p) {
                outcome.revealed.insert(p, step + reveal);
                tracing::info!(
                    step,
                    player = p.0,
                    points = n,
                    "near the sovereignty target: everyone warned"
                );
                near.push(p);
            }
        }
        let left: Vec<PlayerId> = players
            .iter()
            .copied()
            .filter(|p| !outcome.defeated.contains(p))
            .collect();
        let reached = points
            .iter()
            .filter(|(p, n)| by_points && *n >= f64::from(target) && !outcome.defeated.contains(p))
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        let won = if let Some(&(p, _)) = reached {
            Some((p, Victory::Sovereignty))
        } else if let Some((p, 0)) = outcome.wonder_countdown(step, rules.wonder_hold) {
            Some((p, Victory::Wonder))
        } else if !outcome.defeated.is_empty() && left.len() == 1 {
            let gave_up = outcome
                .defeated
                .iter()
                .all(|p| outcome.surrendered.contains(p));
            Some((
                left[0],
                if gave_up {
                    Victory::Surrender
                } else {
                    Victory::Conquest
                },
            ))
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
    for who in near {
        for &p in &players {
            tell(world, p, NoticeKind::NearSovereignty { who });
        }
    }
}
