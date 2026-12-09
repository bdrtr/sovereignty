//! What changes a player's numbers: the effects of the technologies they have researched (design
//! document, section 7) and of their nation's bonuses (section 6), both applied by [`apply`].
//!
//! They are kept per player in [`Modifiers`] — a factor or an addition per (tag, stat), the upgrade
//! lines taken, the things opened earlier than their age — which the systems read: gathering its
//! rates, workers their load, production its training time and its prices, a new unit its speed and
//! hit points, a farm the food its field holds. What is already on the field changes at once: units
//! of the tag walk faster from that step, buildings of the tag stand stronger, every gold mine
//! holds more.
//!
//! A tag matches what carries it among its `tags` and what has it as its id ([`tags_of`]), so a
//! bonus names a whole kind (`cavalry`) or one thing (`farm`); every unit also answers to `unit`
//! and every building to `building` ([`unit_tags`], [`building_tags`]: architecture's sturdier
//! buildings).

use std::collections::BTreeMap;

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::building::SimBuilding;
use super::economy::MICRO;
use super::health::Health;
use super::resource::SimResource;
use super::unit::SimUnit;
use super::PlayerId;
use crate::data::{Age, Cost, Effect, GameData, Resource, Stat};

/// One player's changes to stats, keyed by (tag, stat).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerModifiers {
    factor: BTreeMap<(String, Stat), f32>,
    add: BTreeMap<(String, Stat), f32>,
    /// Upgrade lines: a unit kind trained, and in the field, as another.
    converts: BTreeMap<String, String>,
    /// Things available from an earlier age than their own.
    opens: BTreeMap<String, Age>,
}

/// Each player's changes to stats from what they have researched and their nation (a resource).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Modifiers(pub BTreeMap<PlayerId, PlayerModifiers>);

impl Modifiers {
    /// The factor on a region's `stat` for `player` (1 with none).
    pub fn regions(&self, player: PlayerId, stat: Stat) -> f32 {
        self.factor(player, &[ANY_REGION.to_string()], stat)
    }

    /// Whether anything changes `stat` for `player`.
    pub fn touches(&self, player: PlayerId, stat: Stat) -> bool {
        self.0
            .get(&player)
            .is_some_and(|m| m.factor.keys().chain(m.add.keys()).any(|(_, s)| *s == stat))
    }

    /// The factor on `stat` for things of `player`'s carrying any of `tags` (1 with none).
    pub fn factor(&self, player: PlayerId, tags: &[String], stat: Stat) -> f32 {
        let Some(m) = self.0.get(&player) else {
            return 1.0;
        };
        tags.iter()
            .filter_map(|t| m.factor.get(&(t.clone(), stat)))
            .product()
    }

    /// What is added to `stat` for things of `player`'s carrying any of `tags` (0 with none).
    pub fn bonus(&self, player: PlayerId, tags: &[String], stat: Stat) -> f32 {
        let Some(m) = self.0.get(&player) else {
            return 0.0;
        };
        tags.iter()
            .filter_map(|t| m.add.get(&(t.clone(), stat)))
            .sum()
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

    /// The age `player` has `id` opened from, earlier than its own; `None` where nothing opened it.
    pub fn opened(&self, player: PlayerId, id: &str) -> Option<Age> {
        self.0.get(&player)?.opens.get(id).copied()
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
            m.opens.hash(h);
        }
    }

    fn of(&mut self, player: PlayerId) -> &mut PlayerModifiers {
        self.0.entry(player).or_default()
    }
}

/// The tags a thing answers to: its id, then its own tags, each once (an archer carries the tag
/// `archer`; a bonus to archers counts for it once).
pub fn tags_of(id: &str, tags: &[String]) -> Vec<String> {
    let mut all = vec![id.to_string()];
    for t in tags {
        if !all.contains(t) {
            all.push(t.clone());
        }
    }
    all
}

/// What a unit answers to: its id, its tags, and `unit`.
pub fn unit_tags(def: &crate::data::UnitDef) -> Vec<String> {
    let mut all = tags_of(&def.id, &def.tags);
    all.push(ANY_UNIT.into());
    all
}

/// What a building answers to: its id, its tags, and `building`.
pub fn building_tags(def: &crate::data::BuildingDef) -> Vec<String> {
    let mut all = tags_of(&def.id, &def.tags);
    all.push(ANY_BUILDING.into());
    all
}

/// The tag every unit answers to.
pub const ANY_UNIT: &str = "unit";
/// The tag every region answers to: what its tax, its points and taking it are changed by.
pub const ANY_REGION: &str = "region";
/// The tag the market's barter answers to.
pub const MARKET: &str = "market";
/// The tag every building answers to.
pub const ANY_BUILDING: &str = "building";

/// `effect` holds for `player` from now on (a technology researched, a nation's bonus).
pub(super) fn apply(world: &mut World, player: PlayerId, effect: &Effect) {
    let mut m = world.remove_resource::<Modifiers>().unwrap_or_default();
    match effect {
        Effect::Multiply { tag, stat, by } => {
            *m.of(player)
                .factor
                .entry((tag.clone(), *stat))
                .or_insert(1.0) *= by;
        }
        Effect::Add { tag, stat, amount } => {
            *m.of(player).add.entry((tag.clone(), *stat)).or_insert(0.0) += amount;
        }
        Effect::Convert { from, to } => {
            m.of(player).converts.insert(from.clone(), to.clone());
        }
        Effect::Unlock { id, age } => {
            let opens = m.of(player).opens.entry(id.clone()).or_insert(*age);
            *opens = (*opens).min(*age);
        }
    }
    world.insert_resource(m);
    // What stands on the field already.
    match effect {
        Effect::Multiply {
            stat: Stat::Speed | Stat::RoadSpeed,
            ..
        }
        | Effect::Add {
            stat: Stat::Speed, ..
        } => refresh_speeds(world, player),
        Effect::Multiply { stat: Stat::Hp, .. } | Effect::Add { stat: Stat::Hp, .. } => {
            refresh_hp(world, player)
        }
        Effect::Add {
            tag,
            stat: Stat::Amount,
            amount,
        } => enrich_nodes(world, tag, *amount),
        Effect::Convert { from, to } => convert_units(world, player, from, to),
        _ => {}
    }
}

/// `player`'s units of kind `from` become `to` where they stand — or what `to` already becomes for
/// them (pikemen upgraded after the Firearm Reform go on to riflemen): hit points keeping their
/// share, the new kind's speed.
fn convert_units(world: &mut World, player: PlayerId, from: &str, to: &str) {
    let to = &world
        .get_resource::<Modifiers>()
        .map_or(to.to_string(), |m| m.converted(player, to));
    let units: Vec<Entity> = world
        .query::<(Entity, &SimUnit)>()
        .iter()
        .filter(|(_, u)| u.owner == player && u.kind == from)
        .map(|(e, _)| e)
        .collect();
    for e in &units {
        if let Some(mut u) = world.query_mut::<&mut SimUnit>().get_mut(*e) {
            u.kind = to.to_string();
        }
    }
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    tracing::debug!(
        step,
        player = player.0,
        from,
        to,
        units = units.len(),
        "units upgraded"
    );
    refresh_hp(world, player);
    refresh_speeds(world, player);
}

/// `player`'s units walk at their kind's speed times their factor, and their roads' bonus.
fn refresh_speeds(world: &mut World, player: PlayerId) {
    let units: Vec<(Entity, String)> = world
        .query::<(Entity, &SimUnit)>()
        .iter()
        .filter(|(_, u)| u.owner == player)
        .map(|(e, u)| (e, u.kind.clone()))
        .collect();
    for (e, kind) in units {
        let (speed, bonus) = (
            unit_speed(world, player, &kind),
            road_bonus(world, player, &kind),
        );
        if let (Some(speed), Some(mut agent)) =
            (speed, world.query_mut::<&mut NavAgent>().get_mut(e))
        {
            agent.max_speed = speed;
            agent.road_bonus = bonus;
        }
    }
}

/// Each step, after the regions are linked: the units of the players whose post relays (or the
/// like) speed them up in their linked regions go at their speed times that there, and at their
/// own elsewhere. Only those players' units are looked at.
pub(super) fn linked_speeds(world: &mut World) {
    let Some(m) = world.get_resource::<Modifiers>().map(|m| m.clone()) else {
        return;
    };
    let players: Vec<PlayerId> =
        m.0.keys()
            .copied()
            .filter(|p| m.touches(*p, Stat::LinkedSpeed))
            .collect();
    if players.is_empty() {
        return;
    }
    let Some(regions) = world
        .get_resource::<super::region::Regions>()
        .map(|r| r.clone())
    else {
        return;
    };
    let units: Vec<(Entity, PlayerId, String, Vec2)> = world
        .query::<(Entity, &SimUnit, &Transform)>()
        .iter()
        .filter(|(_, u, _)| players.contains(&u.owner))
        .map(|(e, u, t)| {
            (
                e,
                u.owner,
                u.kind.clone(),
                Vec2::new(t.position.x, t.position.z),
            )
        })
        .collect();
    for (e, owner, kind, at) in units {
        let Some(base) = unit_speed(world, owner, &kind) else {
            continue;
        };
        let linked = regions
            .at(at)
            .is_some_and(|id| regions.get(id).linked && regions.get(id).owner == Some(owner));
        let factor = if linked {
            world
                .get_resource::<GameData>()
                .and_then(|d| {
                    d.unit(&kind)
                        .map(|def| m.factor(owner, &unit_tags(def), Stat::LinkedSpeed))
                })
                .unwrap_or(1.0)
        } else {
            1.0
        };
        if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
            agent.max_speed = base * factor;
        }
    }
}

/// How much faster than a road makes them `player`'s units of `kind` go on it: a factor, 1 for
/// none (the Mongols' Yam: 1.1).
pub(super) fn road_bonus(world: &World, player: PlayerId, kind: &str) -> f32 {
    let Some(def) = world
        .get_resource::<GameData>()
        .and_then(|d| d.unit(kind).cloned())
    else {
        return 1.0;
    };
    world
        .get_resource::<Modifiers>()
        .map_or(1.0, |m| m.factor(player, &unit_tags(&def), Stat::RoadSpeed))
}

/// `player`'s units and buildings have their kind's hit points times their factor at the most,
/// each keeping its share.
pub(super) fn refresh_hp(world: &mut World, player: PlayerId) {
    let things: Vec<(Entity, String)> = world
        .query::<(Entity, &SimUnit)>()
        .iter()
        .filter(|(_, u)| u.owner == player)
        .map(|(e, u)| (e, u.kind.clone()))
        .chain(
            world
                .query::<(Entity, &SimBuilding)>()
                .iter()
                .filter(|(_, b)| b.owner == player)
                .map(|(e, b)| (e, b.kind.clone())),
        )
        .collect();
    for (e, kind) in things {
        let Some(max) = max_hp(world, player, &kind) else {
            continue;
        };
        if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(e) {
            let share = h.hp / h.max.max(1.0);
            h.max = max;
            h.hp = max * share;
        }
    }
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

/// The walking speed of a `kind` unit of `player`'s: its data's, times its factor, times the match
/// rules' scale.
pub(super) fn unit_speed(world: &World, player: PlayerId, kind: &str) -> Option<f32> {
    let data = world.get_resource::<GameData>()?;
    let def = data.unit(kind)?;
    let tags = unit_tags(def);
    let m = world.get_resource::<Modifiers>();
    Some(
        (def.speed
            + m.as_ref()
                .map_or(0.0, |m| m.bonus(player, &tags, Stat::Speed)))
            * m.map_or(1.0, |m| m.factor(player, &tags, Stat::Speed))
            * data.rules.speed_scale,
    )
}

/// How far a unit or building of kind `kind` of `player`'s sees: its data's and what is added.
pub fn sight(world: &World, player: PlayerId, kind: &str) -> Option<f32> {
    let data = world.get_resource::<GameData>()?;
    let (sight, tags) = match (data.unit(kind), data.buildings.get(kind)) {
        (Some(u), _) => (u.sight, unit_tags(u)),
        (None, Some(b)) => (b.sight?, building_tags(b)),
        (None, None) => return None,
    };
    Some(
        sight
            + world
                .get_resource::<Modifiers>()
                .map_or(0.0, |m| m.bonus(player, &tags, Stat::Sight)),
    )
}

/// The most hit points a unit or building of kind `kind` of `player`'s has: its data's, times its
/// factor; `None` for a kind not in the data.
pub(super) fn max_hp(world: &World, player: PlayerId, kind: &str) -> Option<f32> {
    let data = world.get_resource::<GameData>()?;
    let (hp, tags) = match (data.unit(kind), data.buildings.get(kind)) {
        (Some(u), _) => (u.hp, unit_tags(u)),
        (None, Some(b)) => (b.hp, building_tags(b)),
        (None, None) => return None,
    };
    let m = world.get_resource::<Modifiers>();
    Some(
        (hp + m.as_ref().map_or(0.0, |m| m.bonus(player, &tags, Stat::Hp)))
            * m.map_or(1.0, |m| m.factor(player, &tags, Stat::Hp)),
    )
}

/// What `id` — a unit, a building or a technology — costs `player`, as shown: its data's, times
/// its cost factor, each resource rounded to the nearest whole; nothing for what is not in the
/// data. What is paid is [`exact_price`].
pub fn price(world: &World, player: PlayerId, id: &str) -> Cost {
    let Some((cost, factor)) = cost_and_factor(world, player, id) else {
        return Cost::default();
    };
    let scaled = |n: u32| (f64::from(n) * f64::from(factor)).round() as u32;
    Cost {
        food: scaled(cost.food),
        wood: scaled(cost.wood),
        gold: scaled(cost.gold),
    }
}

/// What `player` pays for `id`: [`price`] to the micro-unit, not rounded to the whole — a
/// discount on a small price is paid in full (England's rail: 1.5 gold a piece, not 2).
pub fn exact_price(world: &World, player: PlayerId, id: &str) -> super::Stock {
    let Some((cost, factor)) = cost_and_factor(world, player, id) else {
        return super::Stock::default();
    };
    let scaled = |n: u32| (f64::from(n) * f64::from(factor) * MICRO as f64).round() as u64;
    super::Stock {
        food: scaled(cost.food),
        wood: scaled(cost.wood),
        gold: scaled(cost.gold),
    }
}

/// `id`'s cost in the data and `player`'s factor on it.
fn cost_and_factor(world: &World, player: PlayerId, id: &str) -> Option<(Cost, f32)> {
    let data = world.get_resource::<GameData>()?;
    let (cost, tags) = if let Some(u) = data.unit(id) {
        (u.cost, unit_tags(u))
    } else if let Some(b) = data.buildings.get(id) {
        (b.cost, building_tags(b))
    } else {
        let t = data.techs.get(id)?;
        (t.cost, tags_of(id, &t.tags))
    };
    Some((
        cost,
        world
            .get_resource::<Modifiers>()
            .map_or(1.0, |m| m.factor(player, &tags, Stat::Cost)),
    ))
}

/// A worker's rate at `node`, micro-units a step: the node's, times the worker's factor for that
/// kind of work.
pub(super) fn gather_rate(
    world: &World,
    owner: PlayerId,
    tags: &[String],
    node: &SimResource,
) -> u64 {
    let hunted = || {
        world
            .get_resource::<GameData>()
            .is_some_and(|d| d.resources.get(&node.kind).is_some_and(|r| r.hunted))
    };
    let stat = match node.resource {
        Resource::Food if node.farm.is_some() => Some(Stat::FarmGatherRate),
        Resource::Food if hunted() => Some(Stat::HuntGatherRate),
        Resource::Wood => Some(Stat::WoodGatherRate),
        Resource::Gold => Some(Stat::GoldGatherRate),
        Resource::Food => None,
    };
    let Some(m) = world.get_resource::<Modifiers>() else {
        return node.rate;
    };
    let factor =
        stat.map_or(1.0, |s| m.factor(owner, tags, s)) * m.factor(owner, tags, Stat::GatherRate);
    (node.rate as f64 * f64::from(factor)).round() as u64
}

/// The population a unit of `owner`'s of kind `def` takes: its own, times their factor (none for
/// the janissary once Devşirme is researched).
pub fn pop_of(modifiers: Option<&Modifiers>, owner: PlayerId, def: &crate::data::UnitDef) -> u32 {
    let factor = modifiers.map_or(1.0, |m| m.factor(owner, &unit_tags(def), Stat::Population));
    (def.pop as f32 * factor).round().max(0.0) as u32
}

/// What a worker of `owner`'s carrying `tags` carries beyond its kind's load, micro-units.
pub(super) fn extra_carry(world: &World, owner: PlayerId, tags: &[String]) -> u64 {
    let bonus = world
        .get_resource::<Modifiers>()
        .map_or(0.0, |m| m.bonus(owner, tags, Stat::Carry));
    (f64::from(bonus.max(0.0)) * MICRO as f64).round() as u64
}
