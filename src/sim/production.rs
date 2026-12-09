//! Production (design document, sections 2, 7 and 13). A finished building that trains units or
//! researches technologies has a [`ProductionQueue`]: up to the match rules' `queue_limit` jobs,
//! each paid for when it joins the queue and done one after another — a unit in its `train_time`, a
//! technology in its `time` (so a building researching trains nothing, section 7). A unit that would pass the population
//! cap waits at the door, trained, until there is room. A new unit walks to the building's rally
//! point — onto a resource node, a worker starts gathering it. In repeat mode the building queues
//! its last unit again whenever its queue runs empty, as soon as the stock pays for it.

use std::collections::VecDeque;

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::building::SimBuilding;
use super::clock::HZ;
use super::construction::Construction;
use super::economy::{population, Shortfall, Stock};
use super::ids::{SimId, SimIndex};
use super::resource::SimResource;
use super::worker::Worker;
use super::{gather, unit, PlayerId};
use crate::data::{Age, GameData};

/// Where a building's new units go.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Rally {
    /// A point on the ground, world `(x, z)`.
    Ground(Vec2),
    /// A resource node: workers gather it, other units walk to it.
    Node(SimId),
}

/// One job in a queue.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Job {
    /// A unit, its id in `data/units.ron`.
    Unit(String),
    /// A technology, its id in `data/techs.ron`.
    Tech(String),
    /// Advancing into an age.
    Advance(Age),
    /// Turning the building into another kind where it stands (id in `data/buildings.ron`).
    Upgrade(String),
}

impl Job {
    /// Its id in the data (an age has none).
    pub fn id(&self) -> &str {
        match self {
            Job::Unit(id) | Job::Tech(id) => id,
            Job::Advance(_) => "",
            Job::Upgrade(id) => id,
        }
    }
}

/// What a building is training or researching (a component on buildings that do either).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProductionQueue {
    /// Jobs paid for, the first in hand.
    pub items: VecDeque<Job>,
    /// Steps the first item has been in training.
    pub progress: u64,
    pub rally: Option<Rally>,
    /// Keep training the last unit queued: whenever the queue runs empty, it is queued again as
    /// soon as the stock pays for it.
    pub repeat: bool,
    /// The last unit queued here, the one repeat mode trains (the building's first unit if none
    /// has been queued yet).
    pub last: Option<String>,
    /// The first item is trained and waits — for room under the population cap, or for rails
    /// beside the building (a unit on rails); the player has been told.
    pub housed: bool,
    /// How many units have come out: each steps out a little beside the one before.
    pub trained: u32,
}
gizmo::core::impl_component!(ProductionQueue);

impl ProductionQueue {
    /// How far the first item is, 0 to 1, given its training time in steps.
    pub fn fraction(&self, total_steps: u64) -> f32 {
        (self.progress as f32 / total_steps.max(1) as f32).min(1.0)
    }
}

/// Why a unit was not queued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not one of the player's buildings.
    NotABuilding,
    /// Still going up.
    NotBuilt,
    /// This building does not train that unit (or the unit has no training time).
    DoesNotTrain,
    /// The queue holds `queue_limit` units already.
    Full,
    /// The player's stock does not cover the unit's cost by this much.
    CannotAfford(Shortfall),
    /// The unit belongs to an age the player is not in yet.
    TooEarly,
    /// The player has as many of the unit as they may (a super unit's limit), counting those in
    /// training.
    AtLimit(u32),
    /// The unit waits for a technology the player has not researched.
    NeedsTech,
    /// The technology cannot be researched now, and why.
    Research(super::tech::Refused),
    /// The player cannot advance now, and why.
    Advance(super::age::Refused),
}

/// `unit`'s limit if `player` has that many already — standing, sheltering or in training.
pub fn at_limit(world: &World, player: PlayerId, unit: &str) -> Option<u32> {
    let limit = world.get_resource::<GameData>()?.unit(unit)?.limit?;
    (fielded(world, player, unit) >= limit).then_some(limit)
}

/// How many `unit`s `player` has: standing, sheltering, or paid for in a queue.
pub fn fielded(world: &World, player: PlayerId, unit: &str) -> u32 {
    let standing = world
        .query::<&super::unit::SimUnit>()
        .iter()
        .filter(|u| u.owner == player && u.kind == unit)
        .count();
    let sheltering = super::garrison::held(world, player)
        .iter()
        .filter(|s| s.kind == unit)
        .count();
    let training = world
        .query::<(&SimBuilding, &ProductionQueue)>()
        .iter()
        .filter(|(b, _)| b.owner == player)
        .flat_map(|(_, q)| q.items.iter())
        .filter(|j| matches!(j, Job::Unit(u) if u == unit))
        .count();
    (standing + sheltering + training) as u32
}

/// The training time of `unit`, steps; `None` if it has none.
pub fn train_steps(data: &GameData, unit: &str) -> Option<u64> {
    let seconds = data.unit(unit)?.train_time?;
    Some(((seconds * HZ as f32).round() as u64).max(1))
}

/// How long `job` takes `owner`, steps: a unit's training time over the owner's training-speed
/// factor for it, a technology's research time.
pub fn job_steps(world: &World, owner: PlayerId, job: &Job) -> u64 {
    let Some(data) = world.get_resource::<GameData>() else {
        return 1;
    };
    match job {
        Job::Unit(unit) => {
            let base = train_steps(&data, unit).unwrap_or(1);
            let tags = data
                .unit(unit)
                .map(super::modifiers::unit_tags)
                .unwrap_or_default();
            let factor = world.get_resource::<super::Modifiers>().map_or(1.0, |m| {
                m.factor(owner, &tags, crate::data::Stat::TrainSpeed)
            }) * super::victory::resistance(world, owner);
            ((base as f64 / f64::from(factor.max(0.01))).round() as u64).max(1)
        }
        Job::Tech(tech) => data
            .techs
            .get(tech)
            .map_or(1, |t| ((t.time * HZ as f32).round() as u64).max(1)),
        Job::Advance(age) => data
            .ages
            .get(age)
            .map_or(1, |a| ((a.time * HZ as f32).round() as u64).max(1)),
        Job::Upgrade(to) => data
            .buildings
            .get(to)
            .map_or(1, |b| ((b.build_time * HZ as f32).round() as u64).max(1)),
    }
}

/// Whether a building of `kind` needs a queue: it trains units or researches technologies.
pub fn has_queue(data: &GameData, kind: &str) -> bool {
    data.buildings
        .get(kind)
        .is_some_and(|b| !b.trains.is_empty() || b.upgrades_to.is_some())
        || data.techs.values().any(|t| t.building == kind)
}

/// Queues turning `building` into what its data upgrades it to, for `player`, paying that
/// building's cost.
pub(super) fn upgrade(
    world: &mut World,
    player: PlayerId,
    building: SimId,
) -> Result<String, Refused> {
    let entity = trainer(world, player, building).ok_or_else(|| {
        if going_up(world, player, building) {
            Refused::NotBuilt
        } else {
            Refused::NotABuilding
        }
    })?;
    let (to, cost) = {
        let data = world
            .get_resource::<GameData>()
            .expect("sim::setup inserts the GameData");
        let kind = world
            .query::<&SimBuilding>()
            .get(entity)
            .map(|b| b.kind.clone())
            .ok_or(Refused::NotABuilding)?;
        let to = data
            .buildings
            .get(&kind)
            .and_then(|b| b.upgrades_to.clone())
            .ok_or(Refused::DoesNotTrain)?;
        if !data.buildings.contains_key(&to) {
            return Err(Refused::DoesNotTrain);
        }
        match super::nation::opens(world, player, &to) {
            None => return Err(Refused::DoesNotTrain),
            Some(age) if age > super::age::of(world, player) => return Err(Refused::TooEarly),
            Some(_) => {}
        }
        let price = super::modifiers::exact_price(world, player, &to);
        (to, price)
    };
    let queue = world
        .query::<&ProductionQueue>()
        .get(entity)
        .cloned()
        .unwrap_or_default();
    if queue.items.iter().any(|j| matches!(j, Job::Upgrade(_))) {
        return Err(Refused::Full);
    }
    super::economy::charge(world, player, &cost).map_err(Refused::CannotAfford)?;
    if let Some(mut q) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
        q.items.push_back(Job::Upgrade(to.clone()));
    }
    Ok(to)
}

/// `entity` becomes a building of kind `to` where it stands: its hit points keep their share of
/// the most it can have.
fn become_kind(world: &mut World, entity: Entity, to: &str) {
    let Some(def) = world
        .get_resource::<GameData>()
        .and_then(|d| d.buildings.get(to).cloned())
    else {
        return;
    };
    let Some(owner) = world.query::<&SimBuilding>().get(entity).map(|b| b.owner) else {
        return;
    };
    if let Some(mut b) = world.query_mut::<&mut SimBuilding>().get_mut(entity) {
        b.kind = def.id.clone();
        b.accepts = def.accepts.clone();
    }
    let max = super::modifiers::max_hp(world, owner, to).unwrap_or(def.hp);
    if let Some(mut h) = world
        .query_mut::<&mut super::health::Health>()
        .get_mut(entity)
    {
        let share = h.hp / h.max.max(1.0);
        h.max = max;
        h.hp = max * share;
    }
}

/// Queues advancing into the next age at `building` (a town center) for `player`, paying for it.
pub(super) fn advance(
    world: &mut World,
    player: PlayerId,
    building: SimId,
) -> Result<Age, Refused> {
    let entity = trainer(world, player, building).ok_or_else(|| {
        if going_up(world, player, building) {
            Refused::NotBuilt
        } else {
            Refused::NotABuilding
        }
    })?;
    let kind = world
        .query::<&SimBuilding>()
        .get(entity)
        .map(|b| b.kind.clone())
        .ok_or(Refused::NotABuilding)?;
    let def = super::age::may_advance(world, player, &kind).map_err(Refused::Advance)?;
    let limit = world
        .get_resource::<GameData>()
        .map_or(0, |d| d.rules.queue_limit as usize);
    if world
        .query::<&ProductionQueue>()
        .get(entity)
        .map_or(0, |q| q.items.len())
        >= limit
    {
        return Err(Refused::Full);
    }
    super::economy::charge(world, player, &Stock::from_cost(def.cost))
        .map_err(Refused::CannotAfford)?;
    if let Some(mut queue) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
        queue.items.push_back(Job::Advance(def.age));
    }
    Ok(def.age)
}

/// Queues `unit` at `building` for `player`, paying for it.
pub(super) fn train(
    world: &mut World,
    player: PlayerId,
    building: SimId,
    unit: &str,
) -> Result<(), Refused> {
    let entity = trainer(world, player, building).ok_or_else(|| {
        if going_up(world, player, building) {
            Refused::NotBuilt
        } else {
            Refused::NotABuilding
        }
    })?;
    let (cost, limit) = {
        let data = world
            .get_resource::<GameData>()
            .expect("sim::setup inserts the GameData");
        let kind = world
            .query::<&SimBuilding>()
            .get(entity)
            .map(|b| b.kind.clone())
            .ok_or(Refused::NotABuilding)?;
        // What the building trains, along the player's upgrade lines: a barracks whose militia
        // line is upgraded trains spearmen.
        let modifiers = world.get_resource::<super::Modifiers>();
        let trains = data.buildings.get(&kind).is_some_and(|b| {
            b.trains.iter().any(|u| {
                modifiers
                    .as_ref()
                    .map_or(u.clone(), |m| m.converted(player, u))
                    == unit
            })
        });
        if !trains || train_steps(&data, unit).is_none() {
            return Err(Refused::DoesNotTrain);
        }
        match super::nation::opens(world, player, unit) {
            None => return Err(Refused::DoesNotTrain),
            Some(age) if age > super::age::of(world, player) => return Err(Refused::TooEarly),
            Some(_) => {}
        }
        if !super::nation::has_required(world, player, unit) {
            return Err(Refused::NeedsTech);
        }
        if let Some(limit) = at_limit(world, player, unit) {
            return Err(Refused::AtLimit(limit));
        }
        (
            super::modifiers::exact_price(world, player, unit),
            data.rules.queue_limit as usize,
        )
    };
    if world
        .query::<&ProductionQueue>()
        .get(entity)
        .map_or(0, |q| q.items.len())
        >= limit
    {
        return Err(Refused::Full);
    }
    super::economy::charge(world, player, &cost).map_err(Refused::CannotAfford)?;
    if let Some(mut queue) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
        queue.items.push_back(Job::Unit(unit.to_string()));
        queue.last = Some(unit.to_string());
    }
    Ok(())
}

/// Queues `tech` at `building` for `player`, paying for it.
pub(super) fn research(
    world: &mut World,
    player: PlayerId,
    building: SimId,
    tech: &str,
) -> Result<(), Refused> {
    let entity = trainer(world, player, building).ok_or_else(|| {
        if going_up(world, player, building) {
            Refused::NotBuilt
        } else {
            Refused::NotABuilding
        }
    })?;
    let (cost, limit) = {
        let data = world
            .get_resource::<GameData>()
            .expect("sim::setup inserts the GameData");
        let kind = world
            .query::<&SimBuilding>()
            .get(entity)
            .map(|b| b.kind.clone())
            .ok_or(Refused::NotABuilding)?;
        let def = data.techs.get(tech).ok_or(Refused::DoesNotTrain)?;
        super::tech::may_research(world, player, &kind, def).map_err(Refused::Research)?;
        (
            super::modifiers::exact_price(world, player, tech),
            data.rules.queue_limit as usize,
        )
    };
    if world
        .query::<&ProductionQueue>()
        .get(entity)
        .map_or(0, |q| q.items.len())
        >= limit
    {
        return Err(Refused::Full);
    }
    super::economy::charge(world, player, &cost).map_err(Refused::CannotAfford)?;
    if let Some(mut queue) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
        queue.items.push_back(Job::Tech(tech.to_string()));
    }
    Ok(())
}

/// Sets the rally point of the player's `buildings` that train.
pub(super) fn set_rally(world: &mut World, player: PlayerId, buildings: &[SimId], rally: Rally) {
    for &b in buildings {
        if let Some(e) = trainer(world, player, b) {
            if let Some(mut queue) = world.query_mut::<&mut ProductionQueue>().get_mut(e) {
                queue.rally = Some(rally);
            }
        }
    }
}

/// Turns repeat mode on or off at the player's `building`.
pub(super) fn set_repeat(world: &mut World, player: PlayerId, building: SimId, on: bool) {
    if let Some(e) = trainer(world, player, building) {
        if let Some(mut queue) = world.query_mut::<&mut ProductionQueue>().get_mut(e) {
            queue.repeat = on;
        }
    }
}

/// One step of every queue, in building id order.
pub(super) fn step(world: &mut World) {
    let queues: Vec<(SimId, Entity)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let queues = world.query::<&ProductionQueue>();
        let sites = world.query::<&Construction>();
        index
            .iter()
            .filter(|(_, e)| {
                queues
                    .get(*e)
                    .is_some_and(|q| !q.items.is_empty() || q.repeat)
                    && sites.get(*e).is_none()
            })
            .collect()
    };
    for (id, entity) in queues {
        work_on(world, id, entity);
    }
}

/// One step of `entity`'s queue: its first job a step further, or done.
fn work_on(world: &mut World, id: SimId, entity: Entity) {
    let Some(queue) = world.query::<&ProductionQueue>().get(entity).cloned() else {
        return;
    };
    let Some(owner) = world.query::<&SimBuilding>().get(entity).map(|b| b.owner) else {
        return;
    };
    let Some(front) = queue.items.front().cloned() else {
        // Repeat mode with nothing queued: queue the last unit again once the stock pays for it —
        // or, if none was ever queued (repeat turned on before the first could be paid for), the
        // building's first unit the owner may train (a castle's first is one nation's alone) —
        // unless the owner has as many as they may.
        let first = || {
            let kind = world
                .query::<&SimBuilding>()
                .get(entity)
                .map(|b| b.kind.clone())?;
            world
                .get_resource::<GameData>()?
                .buildings
                .get(&kind)?
                .trains
                .iter()
                .find(|u| super::nation::open_now(world, owner, u))
                .cloned()
        };
        let last = queue
            .last
            .clone()
            .or_else(first)
            .filter(|u| at_limit(world, owner, u).is_none());
        if let (true, Some(last)) = (queue.repeat, last) {
            let cost = world
                .get_resource::<GameData>()
                .is_some_and(|d| d.unit(&last).is_some())
                .then(|| super::modifiers::exact_price(world, owner, &last));
            if cost.is_some_and(|cost| super::economy::charge(world, owner, &cost).is_ok()) {
                if let Some(mut q) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
                    q.items.push_back(Job::Unit(last));
                }
            }
        }
        return;
    };
    let total = job_steps(world, owner, &front);
    if queue.progress < total {
        if let Some(mut q) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
            q.progress += 1;
        }
        return;
    }
    let front = match front {
        Job::Unit(unit) => unit,
        Job::Tech(tech) => {
            if let Some(mut q) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
                q.items.pop_front();
                q.progress = 0;
            }
            return super::tech::complete(world, owner, &tech);
        }
        Job::Advance(age) => {
            if let Some(mut q) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
                q.items.pop_front();
                q.progress = 0;
            }
            return super::age::reach(world, owner, age);
        }
        Job::Upgrade(to) => {
            if let Some(mut q) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
                q.items.pop_front();
                q.progress = 0;
            }
            tracing::debug!(building = id.0, owner = owner.0, to = %to, "building upgraded");
            return become_kind(world, entity, &to);
        }
    };
    // Queued before its line was upgraded, it comes out as the upgraded kind.
    let front = world
        .get_resource::<super::Modifiers>()
        .map_or(front.clone(), |m| m.converted(owner, &front));
    let Some(def) = world
        .get_resource::<GameData>()
        .and_then(|d| d.unit(&front).cloned())
    else {
        return;
    };
    // Trained: out it comes, if the population cap has room.
    let pop = population(world, owner);
    let takes = super::modifiers::pop_of(
        world.get_resource::<super::Modifiers>().as_deref(),
        owner,
        &def,
    );
    if pop.used + takes > pop.cap {
        if !queue.housed {
            tracing::debug!(building = id.0, owner = owner.0, unit = %front, used = pop.used, cap = pop.cap, "trained, waiting for room");
            super::notice::tell(world, owner, super::notice::NoticeKind::NeedsHouse);
            if let Some(mut q) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
                q.housed = true;
            }
        }
        return;
    }
    // A unit on rails comes out on the building's platform, and waits for one.
    let platform = def.rails.then(|| super::rails::platform(world, entity));
    if platform == Some(None) {
        if !queue.housed {
            tracing::debug!(building = id.0, owner = owner.0, unit = %front, "trained, waiting for rails");
            super::notice::tell(world, owner, super::notice::NoticeKind::NeedsRail);
            if let Some(mut q) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
                q.housed = true;
            }
        }
        return;
    }
    let door = if def.water.is_some() {
        quay(world, entity, &def, queue.rally, queue.trained)
    } else {
        door(world, entity, queue.rally, queue.trained)
    };
    let unit_id = unit::spawn(world, &def, owner, door);
    super::stats::count(world, owner, |r| r.trained += 1);
    if def.rails {
        if let Some(unit) = world
            .get_resource::<SimIndex>()
            .and_then(|i| i.entity(unit_id))
        {
            super::rails::board(world, owner, unit, entity);
        }
    }
    if let Some(mut q) = world.query_mut::<&mut ProductionQueue>().get_mut(entity) {
        q.items.pop_front();
        q.progress = 0;
        q.housed = false;
        q.trained += 1;
    }
    tracing::debug!(building = id.0, owner = owner.0, unit = %front, id = unit_id.0, "unit trained");
    if let Some(rally) = queue.rally {
        send_to_rally(world, unit_id, rally);
    }
}

/// How far apart units come out of one door, metres.
const DOOR_SPACING: f32 = 0.6;

/// Where a new unit comes out: the building's side toward its rally point (or toward the map's
/// centre when it has none) — the `trained`-th one a step along that side from the one before, in
/// fives, so a squad does not stand on one point (agents on one point have no direction to part
/// along).
pub(super) fn door(world: &World, building: Entity, rally: Option<Rally>, trained: u32) -> Vec3 {
    let Some((b, centre)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return Vec3::ZERO;
    };
    let toward = match rally {
        Some(Rally::Ground(p)) => Vec3::new(p.x, 0.0, p.y),
        Some(Rally::Node(n)) => node_at(world, n).unwrap_or(Vec3::ZERO),
        None => Vec3::ZERO,
    };
    let door = b.stand_spot(centre, toward);
    // Along the side the door is on.
    let out = Vec2::new(
        (door.x - centre.x) / b.footprint.x.max(0.1),
        (door.z - centre.z) / b.footprint.y.max(0.1),
    );
    let along = if out.x.abs() > out.y.abs() {
        Vec3::Z
    } else {
        Vec3::X
    };
    door + along * ((trained % 5) as f32 - 2.0) * DOOR_SPACING
}

/// Where a new ship comes out: the building's side on the water — toward its rally point, else
/// toward the nearest water it sails — on water it sails, the `trained`-th a step along from the
/// one before as at a [`door`].
fn quay(
    world: &World,
    building: Entity,
    def: &crate::data::UnitDef,
    rally: Option<Rally>,
    trained: u32,
) -> Vec3 {
    let Some((b, centre)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return Vec3::ZERO;
    };
    let who = gizmo::ai::Mover::new(def.travel(), None);
    let toward = match rally {
        Some(Rally::Ground(p)) => super::march::nearest_open(world, who, Vec3::new(p.x, 0.0, p.y)),
        _ => super::march::nearest_open(world, who, centre),
    };
    let side = b.stand_spot(centre, toward);
    let out = Vec2::new(
        (side.x - centre.x) / b.footprint.x.max(0.1),
        (side.z - centre.z) / b.footprint.y.max(0.1),
    );
    let along = if out.x.abs() > out.y.abs() {
        Vec3::Z
    } else {
        Vec3::X
    };
    // A hull's width apart.
    let spot = side + along * ((trained % 5) as f32 - 2.0) * (2.0 * def.radius + DOOR_SPACING);
    super::march::nearest_open(world, who, spot)
}

fn send_to_rally(world: &mut World, unit: SimId, rally: Rally) {
    let Some(entity) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(unit))
    else {
        return;
    };
    match rally {
        Rally::Node(node)
            if world.query::<&Worker>().get(entity).is_some() && node_at(world, node).is_some() =>
        {
            gather::assign(world, entity, node);
        }
        _ => {
            let to = match rally {
                Rally::Ground(p) => Some(Vec3::new(p.x, 0.0, p.y)),
                Rally::Node(n) => node_at(world, n),
            };
            if let (Some(to), Some(mut agent)) =
                (to, world.query_mut::<&mut NavAgent>().get_mut(entity))
            {
                agent.set_target(to);
            }
        }
    }
}

fn node_at(world: &World, node: SimId) -> Option<Vec3> {
    let e = world.get_resource::<SimIndex>()?.entity(node)?;
    world
        .query::<(&SimResource, &Transform)>()
        .get(e)
        .map(|(_, t)| t.position)
}

/// The entity of `building` if it is `player`'s, finished, and trains units.
/// Whether `building` is one of `player`'s, still going up.
fn going_up(world: &World, player: PlayerId, building: SimId) -> bool {
    let Some(e) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(building))
    else {
        return false;
    };
    world
        .query::<&SimBuilding>()
        .get(e)
        .is_some_and(|b| b.owner == player)
        && world.query::<&Construction>().get(e).is_some()
}

fn trainer(world: &World, player: PlayerId, building: SimId) -> Option<Entity> {
    let e = world.get_resource::<SimIndex>()?.entity(building)?;
    let owned = world
        .query::<&SimBuilding>()
        .get(e)
        .is_some_and(|b| b.owner == player);
    let finished =
        world.query::<&Construction>().get(e).is_none() && !super::packing::packing(world, e);
    let trains = world.query::<&ProductionQueue>().get(e).is_some();
    (owned && finished && trains).then_some(e)
}
