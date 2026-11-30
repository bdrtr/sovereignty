//! Technologies (design document, section 7): what each player has researched, and what that
//! changes.
//!
//! A technology is researched at its building, in the queue the building trains units in, so a
//! building researching trains nothing (section 7). When it is done its effects go into the
//! player's [`Modifiers`] — a factor or an addition per (tag, stat) — which the systems read:
//! gathering its rates, workers their load, production its training time, a new unit its speed, a
//! farm the food its field holds. What is already on the field changes at once: units of the tag
//! walk faster from that step; every gold mine holds more.

use std::collections::{BTreeMap, BTreeSet};

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::building::SimBuilding;
use super::economy::MICRO;
use super::ids::SimIndex;
use super::production::{Job, ProductionQueue};
use super::resource::SimResource;
use super::unit::SimUnit;
use super::PlayerId;
use crate::data::{Effect, GameData, Resource, Stat, TechDef};

/// What each player has researched (a resource).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Researched(pub BTreeMap<PlayerId, BTreeSet<String>>);

impl Researched {
    /// Whether `player` has researched `tech`.
    pub fn has(&self, player: PlayerId, tech: &str) -> bool {
        self.0.get(&player).is_some_and(|s| s.contains(tech))
    }
}

/// One player's changes to stats, keyed by (tag, stat).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerModifiers {
    factor: BTreeMap<(String, Stat), f32>,
    add: BTreeMap<(String, Stat), f32>,
    /// Upgrade lines: a unit kind trained, and in the field, as another.
    converts: BTreeMap<String, String>,
}

/// Each player's changes to stats from what they have researched (a resource).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Modifiers(pub BTreeMap<PlayerId, PlayerModifiers>);

impl Modifiers {
    /// The factor on `stat` for things of `player`'s carrying any of `tags` (1 with none).
    pub fn factor(&self, player: PlayerId, tags: &[String], stat: Stat) -> f32 {
        let Some(m) = self.0.get(&player) else { return 1.0 };
        tags.iter().filter_map(|t| m.factor.get(&(t.clone(), stat))).product()
    }

    /// What is added to `stat` for things of `player`'s carrying any of `tags` (0 with none).
    pub fn bonus(&self, player: PlayerId, tags: &[String], stat: Stat) -> f32 {
        let Some(m) = self.0.get(&player) else { return 0.0 };
        tags.iter().filter_map(|t| m.add.get(&(t.clone(), stat))).sum()
    }

    /// What `player` trains when asked for `unit`: `unit` taken along the upgrade lines they have
    /// researched (militia → spearman → pikeman).
    pub fn converted(&self, player: PlayerId, unit: &str) -> String {
        let mut at = unit.to_string();
        if let Some(m) = self.0.get(&player) {
            // A line has a handful of tiers; the bound keeps a bad chain from looping.
            for _ in 0..8 {
                match m.converts.get(&at) {
                    Some(next) => at = next.clone(),
                    None => break,
                }
            }
        }
        at
    }

    /// Hashes the modifiers bit for bit, for `sim::state_hash`.
    pub fn hash_into<H: std::hash::Hasher>(&self, h: &mut H) {
        use std::hash::Hash;
        for (player, m) in &self.0 {
            player.hash(h);
            for ((tag, stat), v) in m.factor.iter().chain(m.add.iter()) {
                (tag, stat, v.to_bits()).hash(h);
            }
            m.converts.hash(h);
        }
    }
}

/// Why a technology was not queued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not a technology this building researches.
    NotHere,
    /// Already researched, or already in one of the player's queues.
    AlreadyDone,
    /// The player's age is too early for it.
    TooEarly,
    /// A technology it requires is not researched yet.
    Requires,
}

/// Whether `player` may queue `tech` at a building of kind `building` now.
pub(super) fn may_research(world: &World, player: PlayerId, building: &str, tech: &TechDef) -> Result<(), Refused> {
    if tech.building != building {
        return Err(Refused::NotHere);
    }
    let researched = world.get_resource::<Researched>();
    if researched.as_ref().is_some_and(|r| r.has(player, &tech.id)) || queued(world, player, &tech.id) {
        return Err(Refused::AlreadyDone);
    }
    if super::age::of(world, player) < tech.age {
        return Err(Refused::TooEarly);
    }
    if !tech.requires.iter().all(|r| researched.as_ref().is_some_and(|d| d.has(player, r))) {
        return Err(Refused::Requires);
    }
    Ok(())
}

/// Whether `player` can research `tech` at a building of kind `building` now (for the command
/// grid: what to offer).
pub fn available(world: &World, player: PlayerId, building: &str, tech: &TechDef) -> bool {
    may_research(world, player, building, tech).is_ok()
}

/// Whether `tech` waits or is being researched in one of `player`'s queues.
fn queued(world: &World, player: PlayerId, tech: &str) -> bool {
    let Some(index) = world.get_resource::<SimIndex>() else { return false };
    let buildings = world.query::<(&SimBuilding, &ProductionQueue)>();
    let found = index
        .iter()
        .filter_map(|(_, e)| buildings.get(e))
        .any(|(b, q)| b.owner == player && q.items.iter().any(|j| matches!(j, Job::Tech(t) if t == tech)));
    found
}

/// `tech` is done for `player`: its effects take hold.
pub(super) fn complete(world: &mut World, player: PlayerId, tech: &str) {
    let Some(def) = world.get_resource::<GameData>().and_then(|d| d.techs.get(tech).cloned()) else { return };
    world.get_resource_mut::<Researched>().expect("sim::setup inserts Researched").0.entry(player).or_default().insert(tech.to_string());
    let step = world.get_resource::<super::SimClock>().map_or(0, |c| c.step);
    tracing::debug!(step, player = player.0, tech, "technology researched");
    for effect in &def.effects {
        match effect {
            Effect::Multiply { tag, stat, by } => {
                let mut m = world.remove_resource::<Modifiers>().unwrap_or_default();
                *m.0.entry(player).or_default().factor.entry((tag.clone(), *stat)).or_insert(1.0) *= by;
                world.insert_resource(m);
                if *stat == Stat::Speed {
                    refresh_speeds(world, player);
                }
            }
            Effect::Add { tag, stat, amount } => {
                let mut m = world.remove_resource::<Modifiers>().unwrap_or_default();
                *m.0.entry(player).or_default().add.entry((tag.clone(), *stat)).or_insert(0.0) += amount;
                world.insert_resource(m);
                if *stat == Stat::Amount {
                    enrich_nodes(world, tag, *amount);
                }
            }
            Effect::Convert { from, to } => {
                let mut m = world.remove_resource::<Modifiers>().unwrap_or_default();
                m.0.entry(player).or_default().converts.insert(from.clone(), to.clone());
                world.insert_resource(m);
                convert_units(world, player, from, to);
            }
            Effect::Unlock { .. } => {
                tracing::warn!(tech, ?effect, "this kind of effect does not work yet; skipped");
            }
        }
    }
}

/// `player`'s units of kind `from` become `to` where they stand: hit points keeping their share,
/// the new kind's speed.
fn convert_units(world: &mut World, player: PlayerId, from: &str, to: &str) {
    let Some(def) = world.get_resource::<GameData>().and_then(|d| d.unit(to).cloned()) else { return };
    let units: Vec<Entity> = world.query::<(Entity, &SimUnit)>().iter().filter(|(_, u)| u.owner == player && u.kind == from).map(|(e, _)| e).collect();
    for e in &units {
        if let Some(mut u) = world.query_mut::<&mut SimUnit>().get_mut(*e) {
            u.kind = to.to_string();
        }
        if let Some(mut h) = world.query_mut::<&mut super::health::Health>().get_mut(*e) {
            let share = h.hp / h.max.max(1.0);
            h.max = def.hp;
            h.hp = def.hp * share;
        }
    }
    let step = world.get_resource::<super::SimClock>().map_or(0, |c| c.step);
    tracing::debug!(step, player = player.0, from, to, units = units.len(), "units upgraded");
    refresh_speeds(world, player);
}

/// `player`'s units walk at their kind's speed times their factor.
fn refresh_speeds(world: &mut World, player: PlayerId) {
    let units: Vec<(Entity, String)> = world.query::<(Entity, &SimUnit)>().iter().filter(|(_, u)| u.owner == player).map(|(e, u)| (e, u.kind.clone())).collect();
    for (e, kind) in units {
        let speed = unit_speed(world, player, &kind);
        if let (Some(speed), Some(mut agent)) = (speed, world.query_mut::<&mut NavAgent>().get_mut(e)) {
            agent.max_speed = speed;
        }
    }
}

/// The walking speed of a `kind` unit of `player`'s: its data's, times its factor.
pub(super) fn unit_speed(world: &World, player: PlayerId, kind: &str) -> Option<f32> {
    let data = world.get_resource::<GameData>()?;
    let def = data.unit(kind)?;
    let factor = world.get_resource::<Modifiers>().map_or(1.0, |m| m.factor(player, &def.tags, Stat::Speed));
    Some(def.speed * factor)
}

/// Every node of the map of `kind` holds `amount` more (a farm's field gets its owner's bonus
/// when it grows instead).
fn enrich_nodes(world: &mut World, kind: &str, amount: f32) {
    let more = (f64::from(amount) * MICRO as f64).round() as u64;
    for mut node in world.query_mut::<&mut SimResource>().iter_mut() {
        if node.kind == kind && node.farm.is_none() {
            node.remaining += more;
        }
    }
}

/// A worker's rate at `node`, micro-units a step: the node's, times the worker's factor for that
/// kind of work.
pub(super) fn gather_rate(world: &World, owner: PlayerId, tags: &[String], node: &SimResource) -> u64 {
    let stat = match node.resource {
        Resource::Food if node.farm.is_some() => Some(Stat::FarmGatherRate),
        Resource::Wood => Some(Stat::WoodGatherRate),
        Resource::Gold => Some(Stat::GoldGatherRate),
        Resource::Food => None,
    };
    let factor = stat.and_then(|s| world.get_resource::<Modifiers>().map(|m| m.factor(owner, tags, s))).unwrap_or(1.0);
    (node.rate as f64 * f64::from(factor)).round() as u64
}

/// What a worker of `owner`'s carrying `tags` carries beyond its kind's load, micro-units.
pub(super) fn extra_carry(world: &World, owner: PlayerId, tags: &[String]) -> u64 {
    let bonus = world.get_resource::<Modifiers>().map_or(0.0, |m| m.bonus(owner, tags, Stat::Carry));
    (f64::from(bonus.max(0.0)) * MICRO as f64).round() as u64
}
