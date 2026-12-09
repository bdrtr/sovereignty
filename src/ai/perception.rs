//! What a computer player knows (design document, section 12): everything of its own; of its
//! rivals only what its sight shows it now, and remembers for a while
//! ([`StrategyRules::memory`](crate::data::StrategyRules)), and what every player is told — each one's age and
//! sovereignty points, and who holds the neutral regions (the minimap shows them); and, as its
//! minimap shows them, the rivals' units in the regions its telegraph wires
//! ([`crate::sim::telegraph`]). It does not cheat: a rival's unit out of its sight and its wires is
//! known only as it was last seen.
//!
//! Each [`Input`] is a share from 0 to 1:
//!
//! - **VillagerShortfall**: 1 − its villagers (units tagged as the rules' villager) over the age's
//!   target. **IdleVillagers**: the share of them standing idle.
//! - **Depleted**: the share of food, wood and gold of which the nodes in its base (within the
//!   rules' reach of a town center of its own) hold less than the rules' low stock.
//! - **EnemyArmy**: the rivals' soldiers it remembers against them and its own, by what they cost
//!   (a soldier: a unit with an attack and none of the rules' not-soldier tags); ½ when it knows
//!   of no soldier at all. **OwnArmy** the other way about.
//! - **SinceAttack**: the time since it last went to war (since the start, before it has),
//!   against the rules' rest.
//! - **OpenRegions**: the share of the neutral land regions it does not hold (sea regions wait for
//!   the naval AI).
//! - **PointsBehind**: ½ even with the best rival; 1 behind by the rules' share of the target or
//!   more, 0 as far ahead.
//! - **Threat**: the rivals' soldiers it sees in its base, against them, its army and the
//!   villagers in its base — so a lone scout among villagers is no siege. **BaseSafe**: 1 − threat.
//! - **Losses**: its villagers and buildings gone within the rules' window, over the rules' scale.
//! - **AgeAffordable**, **WonderAffordable**: the share of the price held, of the least covered
//!   resource. **AgeReady**: 1 with the next age's requirements in place, else ½.
//!   **RivalAhead**: 1 when a rival is in a later age.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use gizmo::prelude::*;
use gizmo::rts::SightState;

use super::own::{worth, Own};
use crate::data::ai::Input;
use crate::data::{BuildingDef, Cost, GameData, Resource, StrategyRules};
use crate::sim::region::{RegionKind, Regions};
use crate::sim::settings::MatchSettings;
use crate::sim::sight::Sight;
use crate::sim::sovereignty::Sovereignty;
use crate::sim::{
    age, Nations, PlayerId, SimBuilding, SimClock, SimId, SimIndex, SimResource, SimUnit, Stock, HZ,
};

/// The tag that makes a building a wonder (as `sim::victory` reads it).
const WONDER_TAG: &str = "wonder";

/// A rival's soldier as it was last seen.
#[derive(Clone, Debug)]
struct Seen {
    kind: String,
    strength: f32,
    at: Vec2,
    step: u64,
}

/// A rival's carrier or logistics building as it was last seen: a raid target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Haulage {
    pub at: Vec2,
    step: u64,
    /// A carrier, which moves on (forgotten as a soldier is), rather than a building.
    pub carrier: bool,
}

/// A rival's villager as it was last seen away from their town centers: prey for raiders that hunt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prey {
    pub at: Vec2,
    step: u64,
}

/// What a computer player carries from one weighing to the next.
#[derive(Clone, Debug, Default)]
pub struct Memory {
    /// The rivals' soldiers seen, until forgotten.
    seen: BTreeMap<SimId, Seen>,
    /// The rivals' buildings seen, where, until their place is seen without them.
    pub buildings: BTreeMap<SimId, Vec2>,
    /// The rivals' carriers and logistics buildings seen (the rules' `carrier` and `haulage`).
    pub haulage: BTreeMap<SimId, Haulage>,
    /// The rivals' town centers seen, where, until their place is seen without them.
    pub centres: BTreeMap<SimId, Vec2>,
    /// The rivals' villagers seen beyond the rules' base radius of every town center of theirs it
    /// knows, until forgotten as a soldier is.
    pub prey: BTreeMap<SimId, Prey>,
    /// Its villagers and buildings at the last weighing.
    mine: BTreeSet<SimId>,
    /// How many of them were gone at each weighing, within the window.
    losses: VecDeque<(u64, u32)>,
    /// The step it last went to war (the start, before it has).
    pub last_war: u64,
}

/// What a computer player knows at one weighing.
#[derive(Clone, Debug, PartialEq)]
pub struct Perception {
    pub inputs: BTreeMap<Input, f32>,
    /// There is a next age to go to.
    pub next_age: bool,
    /// A wonder may be raised now: wonder victory is on, it is in the wonder's age and has none.
    pub wonder_open: bool,
    /// There is a neutral land region it does not hold.
    pub region_open: bool,
    /// The rivals' army it knows of, by what it cost.
    pub enemy_army: f32,
    /// The rivals' soldiers it knows of, counted by kind.
    pub enemy_units: BTreeMap<String, u32>,
    /// The rivals' soldiers it sees in its base: which, and where.
    pub intruders: Vec<(SimId, Vec2)>,
}

impl Memory {
    /// A memory of nothing, at the start of a match at `step`.
    pub fn from(step: u64) -> Self {
        Self {
            last_war: step,
            ..Self::default()
        }
    }
}

impl Perception {
    /// `input`'s share; 0 when it was not measured.
    pub fn get(&self, input: Input) -> f32 {
        self.inputs.get(&input).copied().unwrap_or(0.0)
    }
}

/// The share of `price` that `stock` covers, of the least covered resource; 1 for no price.
fn covered(stock: &Stock, price: Cost) -> f32 {
    let price = Stock::from_cost(price);
    [
        (stock.food, price.food),
        (stock.wood, price.wood),
        (stock.gold, price.gold),
    ]
    .iter()
    .filter(|(_, p)| *p > 0)
    .map(|(have, p)| (*have as f64 / *p as f64).min(1.0) as f32)
    .fold(1.0, f32::min)
}

/// The wonder the data offers (the first by id), if any.
pub fn wonder(data: &GameData) -> Option<&BuildingDef> {
    data.buildings
        .values()
        .find(|b| b.tags.iter().any(|t| t == WONDER_TAG))
}

/// `a / (a + b)`, ½ when both are 0.
fn share(a: f32, b: f32) -> f32 {
    if a + b <= 0.0 {
        0.5
    } else {
        a / (a + b)
    }
}

/// What the player `own` describes knows now, and its memory brought up to date.
pub fn perceive(
    world: &World,
    own: &Own,
    rules: &StrategyRules,
    rest: f32,
    memory: &mut Memory,
) -> Option<Perception> {
    let player = own.player;
    let data = world.get_resource::<GameData>()?;
    let index = world.get_resource::<SimIndex>()?;
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let sight = world.get_resource::<Sight>();
    let seen = |at: Vec2| {
        sight
            .as_ref()
            .map_or(SightState::Visible, |s| s.state(player, at))
    };
    let units = world.query::<&SimUnit>();
    let buildings = world.query::<&SimBuilding>();
    let nodes = world.query::<&SimResource>();
    let transforms = world.query::<&Transform>();
    let at = |e: Entity| {
        transforms
            .get(e)
            .map(|t| Vec2::new(t.position.x, t.position.z))
    };
    let now = own.age;
    let in_base = |p: Vec2| own.in_base(p, rules.base_radius);

    // Its own.
    let villagers = own.villagers.len() as u32;
    let idle = own
        .villagers
        .iter()
        .filter(|v| matches!(v.task, crate::sim::Task::Idle))
        .count() as u32;
    let army = own.army();
    let villager_worth = data
        .units
        .values()
        .find(|d| d.tags.contains(&rules.villager))
        .map_or(0.0, |d| (d.cost.food + d.cost.wood + d.cost.gold) as f32);
    let defenders = own.villagers.iter().filter(|v| in_base(v.at)).count() as f32 * villager_worth;
    let mine: BTreeSet<SimId> = own
        .villagers
        .iter()
        .map(|v| v.id)
        .chain(own.buildings.iter().map(|b| b.id))
        .collect();
    let wonder_def = wonder(&data);
    let has_wonder = wonder_def.is_some_and(|w| own.buildings.iter().any(|b| b.kind == w.id));

    // The rivals' it sees; and their units its telegraph reports, as its minimap shows them.
    let wired = crate::sim::telegraph::wired(world, player);
    let regions = world.get_resource::<Regions>();
    let reported = |p: Vec2| {
        !wired.is_empty()
            && regions
                .as_ref()
                .and_then(|r| r.at(p))
                .is_some_and(|r| wired.contains(&r))
    };
    let mut threat = 0.0;
    let mut sighted = BTreeSet::new();
    let mut intruders = Vec::new();
    let mut standing = BTreeSet::new();
    let mut villagers_seen = Vec::new();
    for (id, e) in index.iter() {
        let Some(p) = at(e) else { continue };
        let visible = seen(p) == SightState::Visible;
        // (a unit a forest hides from it, it neither sees nor is told of)
        let covered = crate::sim::cover::hides(world, player, id);
        if let Some(u) = units
            .get(e)
            .filter(|u| u.owner != player && !covered && (visible || reported(p)))
        {
            let w = worth(&data, &u.kind);
            if data
                .unit(&u.kind)
                .is_some_and(|d| d.tags.contains(&rules.carrier))
            {
                memory.haulage.insert(
                    id,
                    Haulage {
                        at: p,
                        step,
                        carrier: true,
                    },
                );
                sighted.insert(id);
            }
            if data
                .unit(&u.kind)
                .is_some_and(|d| d.tags.contains(&rules.villager))
            {
                villagers_seen.push((id, p));
                sighted.insert(id);
            }
            if w > 0.0 {
                memory.seen.insert(
                    id,
                    Seen {
                        kind: u.kind.clone(),
                        strength: w,
                        at: p,
                        step,
                    },
                );
                sighted.insert(id);
                if in_base(p) {
                    threat += w;
                    intruders.push((id, p));
                }
            }
        } else if let Some(b) = buildings.get(e).filter(|b| visible && b.owner != player) {
            memory.buildings.insert(id, p);
            if b.kind == crate::sim::TOWN_CENTER {
                memory.centres.insert(id, p);
            }
            if rules.haulage.contains(&b.kind) {
                memory.haulage.insert(
                    id,
                    Haulage {
                        at: p,
                        step,
                        carrier: false,
                    },
                );
            }
            standing.insert(id);
        }
    }

    // Forgotten: seen too long ago, or not where it was seen though the place is in sight.
    let keep = (rules.memory * HZ as f32) as u64;
    memory.seen.retain(|id, s| {
        sighted.contains(id)
            || (step.saturating_sub(s.step) <= keep && seen(s.at) != SightState::Visible)
    });
    memory
        .buildings
        .retain(|id, p| standing.contains(id) || seen(*p) != SightState::Visible);
    memory
        .centres
        .retain(|id, _| memory.buildings.contains_key(id));
    for (id, p) in villagers_seen {
        if memory
            .centres
            .values()
            .all(|c| c.distance(p) > rules.base_radius)
        {
            memory.prey.insert(id, Prey { at: p, step });
        } else {
            memory.prey.remove(&id);
        }
    }
    memory.prey.retain(|id, v| {
        sighted.contains(id)
            || (step.saturating_sub(v.step) <= keep && seen(v.at) != SightState::Visible)
    });
    memory.haulage.retain(|id, h| {
        let present = if h.carrier {
            sighted.contains(id)
        } else {
            standing.contains(id)
        };
        present
            || ((!h.carrier || step.saturating_sub(h.step) <= keep)
                && seen(h.at) != SightState::Visible)
    });
    let enemy: f32 = memory.seen.values().map(|s| s.strength).sum();
    let mut enemy_units = BTreeMap::new();
    for s in memory.seen.values() {
        *enemy_units.entry(s.kind.clone()).or_insert(0) += 1;
    }
    let assumed = enemy.max(rules.assumed_army as f32);

    // Losses: its villagers and buildings gone since the last weighing.
    let lost = memory.mine.difference(&mine).count() as u32;
    memory.mine = mine;
    if lost > 0 {
        memory.losses.push_back((step, lost));
    }
    let window = (rules.loss_window * HZ as f32) as u64;
    while memory
        .losses
        .front()
        .is_some_and(|(at, _)| step.saturating_sub(*at) > window)
    {
        memory.losses.pop_front();
    }
    let losses: u32 = memory.losses.iter().map(|(_, n)| n).sum();

    // Its base's nodes, by resource, whole units.
    let mut left: BTreeMap<Resource, u64> = BTreeMap::new();
    for (_, e) in index.iter() {
        if let (Some(n), Some(p)) = (nodes.get(e), at(e)) {
            if in_base(p) {
                *left.entry(n.resource).or_default() += n.remaining / crate::sim::economy::MICRO;
            }
        }
    }
    let low = [Resource::Food, Resource::Wood, Resource::Gold]
        .iter()
        .filter(|r| left.get(r).copied().unwrap_or(0) < u64::from(rules.low_stock))
        .count();

    // What everyone is told: ages, points, the neutral regions' holders.
    let rivals: Vec<PlayerId> = world
        .get_resource::<Nations>()
        .map(|n| n.0.keys().copied().filter(|p| *p != player).collect())
        .unwrap_or_default();
    let rival_ahead = rivals.iter().any(|r| age::of(world, *r) > now);
    let points = world.get_resource::<Sovereignty>();
    let (mine_points, best) = points.as_ref().map_or((0.0, 0.0), |s| {
        (
            s.of(player),
            rivals.iter().map(|r| s.of(*r)).fold(0.0, f64::max),
        )
    });
    let span = f64::from(data.rules.sovereignty.target) * f64::from(rules.points_span);
    let behind = if span > 0.0 {
        ((best - mine_points) / span).clamp(-1.0, 1.0) as f32
    } else {
        0.0
    };
    let (neutral, open) = world.get_resource::<Regions>().map_or((0, 0), |r| {
        let land: Vec<_> = r
            .list
            .iter()
            .filter(|r| matches!(r.kind, RegionKind::Normal | RegionKind::Rich))
            .collect();
        (
            land.len(),
            land.iter().filter(|r| r.owner != Some(player)).count(),
        )
    });

    let next = age::next(&data, now);
    let target = rules.villagers_in(now).max(1);
    let threat = share(threat, army + defenders);
    let wonder_victory = world
        .get_resource::<MatchSettings>()
        .is_none_or(|s| s.wonder_victory);
    let inputs = BTreeMap::from([
        (
            Input::VillagerShortfall,
            1.0 - (villagers as f32 / target as f32).min(1.0),
        ),
        (
            Input::IdleVillagers,
            if villagers == 0 {
                0.0
            } else {
                idle as f32 / villagers as f32
            },
        ),
        (Input::Depleted, low as f32 / 3.0),
        (Input::EnemyArmy, share(assumed, army)),
        (Input::OwnArmy, 1.0 - share(assumed, army)),
        (
            Input::SinceAttack,
            (step.saturating_sub(memory.last_war) as f32 / (rules.attack_rest * rest * HZ as f32))
                .min(1.0),
        ),
        (
            Input::OpenRegions,
            if neutral == 0 {
                0.0
            } else {
                open as f32 / neutral as f32
            },
        ),
        (Input::PointsBehind, 0.5 + 0.5 * behind),
        (Input::Threat, threat),
        (Input::BaseSafe, 1.0 - threat),
        (
            Input::Losses,
            (losses as f32 / rules.loss_scale as f32).min(1.0),
        ),
        (
            Input::AgeAffordable,
            next.map_or(0.0, |n| covered(&own.stock, n.cost)),
        ),
        (
            Input::AgeReady,
            if next.is_some_and(|n| age::unmet(world, player, n).is_none()) {
                1.0
            } else {
                0.5
            },
        ),
        (Input::RivalAhead, if rival_ahead { 1.0 } else { 0.0 }),
        (
            Input::WonderAffordable,
            wonder_def.map_or(0.0, |w| covered(&own.stock, w.cost)),
        ),
    ]);
    Some(Perception {
        inputs,
        next_age: next.is_some(),
        wonder_open: wonder_victory && !has_wonder && wonder_def.is_some_and(|w| now >= w.age),
        region_open: open > 0,
        enemy_army: enemy,
        enemy_units,
        intruders,
    })
}
