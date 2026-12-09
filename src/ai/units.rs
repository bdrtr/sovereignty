//! The unit layer (design document, section 12: "Birim — Behavior tree — her simülasyon adımı"):
//! each of a computer player's land soldiers runs `data/ai/units.ron`'s behaviour tree every
//! simulation step — choosing its target, chasing it, falling back when hurt, an archer shooting
//! when it can and stepping back from blades between shots.
//!
//! The tree is `gizmo::ai`'s, kept here by soldier (not on the simulation's entities, so the
//! engine's own tree system never ticks it out of step); its leaves are named in the data and
//! registered in [`library`]. They read the simulation as its player does — only enemies its
//! sight shows — and act only through the command queue, an order given only when what the
//! soldier means to do changes, and no sooner than the rules' `order_every` after its last.
//! What each soldier means to do ([`Mind`]) is the computer player's, not the simulation's: a
//! match replays from its commands alone.

use std::collections::{BTreeMap, BTreeSet};

use gizmo::ai::{BehaviorTree, BtLibrary, BtStatus};
use gizmo::prelude::*;
use gizmo::rts::SightState;

use super::own::worth;
use super::AiPlayers;
use crate::data::{AttackKind, GameData, UnitRules};
use crate::sim::sight::Sight;
use crate::sim::{
    self, Combat, Command, CommandKind, CommandQueue, Construction, Health, PlayerId, SimBuilding,
    SimClock, SimId, SimIndex, SimUnit, DT, HZ, TOWN_CENTER,
};

/// What one soldier means to do, between steps.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mind {
    /// The enemy it was last sent at.
    pub target: Option<SimId>,
    /// It was last sent home.
    pub falling_back: bool,
    /// The step it was last given an order.
    pub ordered_at: Option<u64>,
}

/// Every computer soldier's [`Mind`], by soldier (a resource).
#[derive(Clone, Debug, Default)]
pub struct Minds(pub BTreeMap<SimId, Mind>);

/// A unit on the field this step, as the leaves compare it.
#[derive(Clone, Copy, Debug)]
struct Seen {
    id: SimId,
    owner: PlayerId,
    at: Vec2,
    hp: f32,
    /// A soldier: it strikes back (a villager defends itself only when told).
    armed: bool,
    /// Its attack is a blade's, reaching less than the rules' `ranged_from`.
    blade: bool,
    afloat: bool,
}

/// The units and town centers on the field this step, and the rules' numbers (a resource while
/// the trees tick), read once rather than by every leaf of every soldier.
#[derive(Clone, Debug)]
struct Field {
    units: Vec<Seen>,
    centres: Vec<(PlayerId, Vec2)>,
    rules: Numbers,
}

/// `data/ai/units.ron`'s numbers, without its tree.
#[derive(Clone, Copy, Debug)]
struct Numbers {
    retreat_below: f32,
    safe_within: f32,
    ranged_from: f32,
    keep_away: f32,
    step_back: f32,
    switch_margin: f32,
    armed_weight: f32,
    half_at: f32,
    order_every: f32,
}

impl From<&UnitRules> for Numbers {
    fn from(r: &UnitRules) -> Self {
        Self {
            retreat_below: r.retreat_below,
            safe_within: r.safe_within,
            ranged_from: r.ranged_from,
            keep_away: r.keep_away,
            step_back: r.step_back,
            switch_margin: r.switch_margin,
            armed_weight: r.armed_weight,
            half_at: r.half_at,
            order_every: r.order_every,
        }
    }
}

fn flat(t: &Transform) -> Vec2 {
    Vec2::new(t.position.x, t.position.z)
}

impl Field {
    fn of(world: &World, rules: Numbers) -> Self {
        let mut field = Field {
            units: Vec::new(),
            centres: Vec::new(),
            rules,
        };
        let (Some(index), Some(data)) = (
            world.get_resource::<SimIndex>(),
            world.get_resource::<GameData>(),
        ) else {
            return field;
        };
        let units = world.query::<(&SimUnit, &Transform, &Health)>();
        let buildings = world.query::<(&SimBuilding, &Transform)>();
        let sites = world.query::<&Construction>();
        for (id, e) in index.iter() {
            if let Some((u, t, h)) = units.get(e) {
                let def = data.unit(&u.kind);
                let attack = def.and_then(|d| d.attack.as_ref());
                let blade = attack
                    .is_some_and(|a| a.kind == AttackKind::Melee || a.range < rules.ranged_from);
                field.units.push(Seen {
                    id,
                    owner: u.owner,
                    at: flat(t),
                    hp: h.hp,
                    armed: worth(&data, &u.kind) > 0.0,
                    blade,
                    afloat: def.is_some_and(|d| d.water.is_some()),
                });
            } else if let Some((b, t)) = buildings
                .get(e)
                .filter(|(b, _)| b.kind == TOWN_CENTER && sites.get(e).is_none())
            {
                field.centres.push((b.owner, flat(t)));
            }
        }
        field
    }
}

/// One soldier, as its leaves read it.
struct Me {
    id: SimId,
    owner: PlayerId,
    kind: String,
    at: Vec2,
    hp: f32,
    max: f32,
}

fn me(world: &World, entity: Entity) -> Option<Me> {
    let units = world.query::<(&SimUnit, &Transform, &Health)>();
    let (u, t, h) = units.get(entity)?;
    Some(Me {
        id: u.id,
        owner: u.owner,
        kind: u.kind.clone(),
        at: flat(t),
        hp: h.hp,
        max: h.max,
    })
}

/// The unit layer's numbers, while the trees tick.
fn rules(world: &World) -> Option<Numbers> {
    world.get_resource::<Field>().map(|f| f.rules)
}

/// The enemies on land `me`'s player sees within `me`'s sight, nearest first, ties by id.
fn enemies(world: &World, me: &Me) -> Vec<Seen> {
    let reach = sim::modifiers::sight(world, me.owner, &me.kind).unwrap_or(0.0);
    let sight = world.get_resource::<Sight>();
    let seen = |at: Vec2| {
        sight
            .as_ref()
            .map_or(SightState::Visible, |s| s.state(me.owner, at))
            == SightState::Visible
    };
    let Some(field) = world.get_resource::<Field>() else {
        return Vec::new();
    };
    let mut out: Vec<Seen> = field
        .units
        .iter()
        .filter(|u| u.owner != me.owner && !u.afloat && u.at.distance(me.at) <= reach && seen(u.at))
        .copied()
        .collect();
    out.sort_by(|a, b| {
        a.at.distance(me.at)
            .total_cmp(&b.at.distance(me.at))
            .then(a.id.cmp(&b.id))
    });
    out
}

/// Whether `me` may be given an order now.
fn may_order(world: &World, me: &Me, rules: &Numbers) -> bool {
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let mind = world
        .get_resource::<Minds>()
        .and_then(|m| m.0.get(&me.id).cloned())
        .unwrap_or_default();
    mind.ordered_at
        .is_none_or(|at| step.saturating_sub(at) >= (rules.order_every * HZ as f32).round() as u64)
}

/// Gives `me` the order `kind`, due this step, and notes it in its mind as `mind` says.
fn order(world: &mut World, me: &Me, kind: CommandKind, mind: impl FnOnce(&mut Mind)) {
    let Some(kind) = super::orders::within_reach(world, kind) else {
        return;
    };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    tracing::trace!(
        step,
        player = me.owner.0,
        unit = me.id.0,
        ?kind,
        "computer soldier's order"
    );
    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        queue.push(Command {
            player: me.owner,
            step,
            kind,
        });
    }
    if let Some(mut minds) = world.get_resource_mut::<Minds>() {
        let m = minds.0.entry(me.id).or_default();
        m.ordered_at = Some(step);
        mind(m);
    }
}

/// How good a target `enemy` is for `me`: the share of its hit points one blow takes, more for one
/// that strikes back, less the farther it is.
fn score(world: &World, me: &Me, enemy: &Seen, rules: &Numbers) -> f32 {
    let blow = sim::combat::blow(world, me.id, enemy.id).unwrap_or(0.0);
    let armed = if enemy.armed { rules.armed_weight } else { 1.0 };
    blow / enemy.hp.max(1.0) * armed / (1.0 + enemy.at.distance(me.at) / rules.half_at)
}

fn hurt(entity: Entity, world: &World) -> bool {
    let (Some(me), Some(r)) = (me(world, entity), rules(world)) else {
        return false;
    };
    me.hp < me.max * r.retreat_below
}

fn threatened(entity: Entity, world: &World) -> bool {
    me(world, entity).is_some_and(|me| enemies(world, &me).iter().any(|e| e.armed))
}

fn ranged(entity: Entity, world: &World) -> bool {
    let (Some(me), Some(r), Some(data)) = (
        me(world, entity),
        rules(world),
        world.get_resource::<GameData>(),
    ) else {
        return false;
    };
    data.unit(&me.kind)
        .and_then(|d| d.attack.as_ref())
        .is_some_and(|a| a.range >= r.ranged_from)
}

/// A blade within reach while it reloads: it shoots when it can and steps back between shots.
fn pressed(entity: Entity, world: &World) -> bool {
    let (Some(me), Some(r)) = (me(world, entity), rules(world)) else {
        return false;
    };
    let reloading = world
        .query::<&Combat>()
        .get(entity)
        .is_some_and(|c| c.cooldown > 0);
    reloading
        && enemies(world, &me)
            .iter()
            .any(|e| e.blade && e.armed && e.at.distance(me.at) <= r.keep_away)
}

/// Walks to its player's nearest town center; succeeds there.
fn fall_back(entity: Entity, world: &mut World, _dt: f32) -> BtStatus {
    let (Some(me), Some(r)) = (me(world, entity), rules(world)) else {
        return BtStatus::Failure;
    };
    let home = world.get_resource::<Field>().and_then(|f| {
        f.centres
            .iter()
            .filter(|(p, _)| *p == me.owner)
            .map(|(_, at)| *at)
            .min_by(|a, b| a.distance(me.at).total_cmp(&b.distance(me.at)))
    });
    let Some(home) = home else {
        return BtStatus::Failure;
    };
    if home.distance(me.at) <= r.safe_within {
        if let Some(mut minds) = world.get_resource_mut::<Minds>() {
            minds.0.entry(me.id).or_default().falling_back = false;
        }
        return BtStatus::Success;
    }
    let going = world
        .get_resource::<Minds>()
        .is_some_and(|m| m.0.get(&me.id).is_some_and(|m| m.falling_back));
    if !going && may_order(world, &me, &r) {
        order(
            world,
            &me,
            CommandKind::Move {
                units: vec![me.id],
                to: home,
            },
            |m| {
                m.falling_back = true;
                m.target = None;
            },
        );
    }
    BtStatus::Running
}

/// Walks a step back from the nearest blade.
fn step_back(entity: Entity, world: &mut World, _dt: f32) -> BtStatus {
    let (Some(me), Some(r)) = (me(world, entity), rules(world)) else {
        return BtStatus::Failure;
    };
    let Some(blade) = enemies(world, &me)
        .into_iter()
        .find(|e| e.blade && e.armed && e.at.distance(me.at) <= r.keep_away)
    else {
        return BtStatus::Failure;
    };
    if may_order(world, &me, &r) {
        let away = (me.at - blade.at).try_normalize().unwrap_or(Vec2::X);
        order(
            world,
            &me,
            CommandKind::Move {
                units: vec![me.id],
                to: me.at + away * r.step_back,
            },
            |m| m.target = None,
        );
    }
    BtStatus::Success
}

/// Goes for the best target it sees; keeps to the one it fights unless another is clearly better.
/// Fails when it sees no one.
fn fight(entity: Entity, world: &mut World, _dt: f32) -> BtStatus {
    let (Some(me), Some(r)) = (me(world, entity), rules(world)) else {
        return BtStatus::Failure;
    };
    let scored: Vec<(SimId, f32)> = enemies(world, &me)
        .iter()
        .map(|e| (e.id, score(world, &me, e, &r)))
        .collect();
    let Some(&(best, best_score)) = scored.iter().fold(None, |b: Option<&(SimId, f32)>, s| {
        if b.is_none_or(|b| s.1 > b.1) {
            Some(s)
        } else {
            b
        }
    }) else {
        if let Some(mut minds) = world.get_resource_mut::<Minds>() {
            minds.0.entry(me.id).or_default().target = None;
        }
        return BtStatus::Failure;
    };
    let current = world
        .get_resource::<Minds>()
        .and_then(|m| m.0.get(&me.id).and_then(|m| m.target));
    let holding = current
        .and_then(|t| scored.iter().find(|(id, _)| *id == t))
        .is_some_and(|(_, s)| best_score < s * r.switch_margin);
    if !holding && current != Some(best) && may_order(world, &me, &r) {
        order(
            world,
            &me,
            CommandKind::Attack {
                units: vec![me.id],
                target: best,
            },
            |m| {
                m.target = Some(best);
                m.falling_back = false;
            },
        );
    }
    BtStatus::Running
}

/// The leaves `data/ai/units.ron`'s tree may name.
pub fn library() -> BtLibrary {
    BtLibrary::new()
        .with_condition("hurt", hurt)
        .with_condition("threatened", threatened)
        .with_condition("ranged", ranged)
        .with_condition("pressed", pressed)
        .with_action("fall_back", fall_back)
        .with_action("step_back", step_back)
        .with_action("fight", fight)
}

/// Before a simulation step: every computer player's land soldier ticks its tree once, in id
/// order; a new soldier gets a fresh tree, and the fallen are forgotten.
pub fn tick(world: &mut World, players: &mut AiPlayers) {
    let Some((tree, numbers)) = world.get_resource::<GameData>().and_then(|d| {
        d.ai.as_ref()
            .map(|a| (a.units.tree.clone(), Numbers::from(&a.units)))
    }) else {
        return;
    };
    let soldiers: Vec<(PlayerId, SimId, Entity)> = {
        let (Some(index), Some(data)) = (
            world.get_resource::<SimIndex>(),
            world.get_resource::<GameData>(),
        ) else {
            return;
        };
        let units = world.query::<&SimUnit>();
        index
            .iter()
            .filter_map(|(id, e)| units.get(e).map(|u| (u.owner, id, e, u.kind.clone())))
            .filter(|(owner, .., kind)| {
                players.0.contains_key(owner)
                    && worth(&data, kind) > 0.0
                    && data.unit(kind).is_some_and(|d| d.water.is_none())
            })
            .map(|(owner, id, e, _)| (owner, id, e))
            .collect()
    };
    let alive: BTreeSet<SimId> = soldiers.iter().map(|(_, id, _)| *id).collect();
    for ai in players.0.values_mut() {
        ai.trees.retain(|id, _| alive.contains(id));
    }
    if let Some(mut minds) = world.get_resource_mut::<Minds>() {
        minds.0.retain(|id, _| alive.contains(id));
    }
    if soldiers.is_empty() {
        return;
    }
    world.insert_resource(Field::of(world, numbers));
    for (player, id, entity) in soldiers {
        let Some(ai) = players.0.get_mut(&player) else {
            continue;
        };
        ai.trees
            .entry(id)
            .or_insert_with(|| BehaviorTree::new(tree.clone()))
            .tick(entity, world, DT);
    }
    world.remove_resource::<Field>();
}
