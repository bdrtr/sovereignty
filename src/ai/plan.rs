//! The plan layer (design document, section 12: "GOAP + açılış dosyası"): what the priority reaches
//! for (`data/ai/plan.ron`'s goals) turned into the cheapest order of steps that gets there, by
//! `gizmo::ai`'s planner.
//!
//! The world is read as facts ([`facts`]): its villagers at the age's target, its army strong
//! enough, a war under way, one region more held, its base defended, a finished building of each
//! kind it has, each technology researched, each age it has reached. The steps ([`Act`]) come from
//! the data, each with what it needs and what it makes true: raising a building (in its age),
//! researching a technology (at its building, in its age, after the ones it requires), advancing
//! (with the next age's requirements: the "kinds of an age" met by the kinds it has, then
//! `age_kinds`' in order), training villagers or soldiers, going to war, taking a region,
//! defending. Only the steps that lead to the goal are handed to the planner, so the search stays
//! small. A step's cost is a little over one, more for what costs more.
//!
//! Where a nation has its own kind in place of a common one (the Ottomans' külliye for the temple),
//! the plan reaches for its own.

use std::collections::BTreeSet;

use gizmo::ai::{GoapAction, GoapGoal, GoapPlanner, GoapState};
use gizmo::prelude::*;

use super::own::Own;
use crate::data::ai::Fact;
use crate::data::{Age, AgeRequirement, Cost, GameData, PlanRules};
use crate::sim::{age, nation, PlayerId, Researched, TOWN_CENTER};

/// A step of a plan.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    /// Villagers at its town centers, up to the age's target.
    TrainVillagers,
    /// A building of this kind.
    Build(String),
    /// This technology.
    Research(String),
    /// Into the next age.
    Advance,
    /// Soldiers at its buildings of this kind.
    TrainArmy(String),
    /// Units of this kind until it has `count`: an opening's step, never planned.
    Train { unit: String, count: u32 },
    /// Its army to war.
    Attack,
    /// Its army to the nearest neutral region it does not hold.
    TakeRegion,
    /// Its army on the rivals in its base.
    Defend,
}

/// What the facts are measured against, besides the world.
pub struct Measures {
    /// The villagers wanted in its age.
    pub villagers: u32,
    /// The army wanted, by what it costs.
    pub army: f32,
    /// A war is under way.
    pub attacked: bool,
    /// It holds one neutral region more than when it set out.
    pub region: bool,
    /// Its base counts as defended.
    pub defended: bool,
}

/// Its own kind in place of `kind`, if its nation has one.
fn kind_for(world: &World, player: PlayerId, kind: &str) -> String {
    nation::stands_in(world, player, kind).unwrap_or_else(|| kind.to_string())
}

/// A fact as the planner's key; the next age as the age it is, a common kind as its nation's own.
fn key(world: &World, fact: &Fact, own: &Own, data: &GameData) -> String {
    match fact {
        Fact::Villagers => "villagers".into(),
        Fact::Army => "army".into(),
        Fact::Attacked => "attacked".into(),
        Fact::Region => "region".into(),
        Fact::Defended => "defended".into(),
        Fact::NextAge => age::next(data, own.age).map_or_else(
            || format!("in:{:?}", own.age),
            |a| format!("in:{:?}", a.age),
        ),
        Fact::Has(kind) => format!("has:{}", kind_for(world, own.player, kind)),
        Fact::Tech(t) => format!("tech:{t}"),
        Fact::In(a) => format!("in:{a:?}"),
    }
}

/// What is true of `own`'s player now. Only true facts are set: the planner reads a missing one
/// as false.
pub fn facts(world: &World, own: &Own, measures: &Measures) -> GoapState {
    let mut state = GoapState::new();
    let mut set = |k: String| state.set(&k, true);
    if own.villagers.len() as u32 >= measures.villagers {
        set("villagers".into());
    }
    if own.army() >= measures.army {
        set("army".into());
    }
    for (on, name) in [
        (measures.attacked, "attacked"),
        (measures.region, "region"),
        (measures.defended, "defended"),
    ] {
        if on {
            set(name.into());
        }
    }
    for b in own.buildings.iter().filter(|b| b.finished) {
        set(format!("has:{}", b.kind));
    }
    if let Some(done) = world
        .get_resource::<Researched>()
        .and_then(|r| r.0.get(&own.player).cloned())
    {
        for t in done {
            set(format!("tech:{t}"));
        }
    }
    for a in [
        Age::Tribal,
        Age::Kingdom,
        Age::Empire,
        Age::Sovereignty,
        Age::Industrial,
    ]
    .into_iter()
    .filter(|a| *a <= own.age)
    {
        set(format!("in:{a:?}"));
    }
    state
}

/// A step's cost: a little over one, more for what costs more.
fn cost(price: Cost) -> f32 {
    1.0 + (price.food + price.wood + price.gold) as f32 / 200.0
}

/// Whether villagers raise buildings of this kind as a plan step: on its own ground, not a line,
/// a road, a gate, a field or a shore building (those wait for the logistics and naval layers),
/// nor a town center.
pub(super) fn raised(def: &crate::data::BuildingDef) -> bool {
    def.menu.is_some()
        && !def.line
        && !def.walkable
        && !def.gate
        && !def.shore
        && def.id != TOWN_CENTER
}

/// Every step `own`'s player could take, as the planner's actions, each with its [`Act`].
pub fn actions(
    world: &World,
    own: &Own,
    data: &GameData,
    rules: &PlanRules,
) -> Vec<(GoapAction, Act)> {
    let player = own.player;
    let opens = |id: &str| nation::opens(world, player, id);
    let mut out = Vec::new();
    let mut add = |act: Act, cost: f32, needs: Vec<String>, makes: String| {
        let action = needs
            .iter()
            .fold(GoapAction::new(&format!("{act:?}"), cost), |a, n| {
                a.add_precondition(n, true)
            })
            .add_effect(&makes, true);
        out.push((action, act));
    };
    add(
        Act::TrainVillagers,
        1.0,
        vec![format!("has:{TOWN_CENTER}")],
        "villagers".into(),
    );
    for def in data.buildings.values().filter(|d| raised(d)) {
        if let Some(a) = opens(&def.id) {
            add(
                Act::Build(def.id.clone()),
                cost(def.cost),
                vec![format!("in:{a:?}")],
                format!("has:{}", def.id),
            );
        }
    }
    for t in data.techs.values() {
        if let Some(a) = opens(&t.id) {
            let at = kind_for(world, player, &t.building);
            let needs = [format!("has:{at}"), format!("in:{a:?}")]
                .into_iter()
                .chain(t.requires.iter().map(|r| format!("tech:{r}")))
                .collect();
            add(
                Act::Research(t.id.clone()),
                cost(t.cost),
                needs,
                format!("tech:{}", t.id),
            );
        }
    }
    if let Some(next) = age::next(data, own.age) {
        let mut needs = vec![format!("in:{:?}", own.age)];
        for r in &next.requires {
            match r {
                AgeRequirement::Buildings(kinds) => needs.extend(
                    kinds
                        .iter()
                        .map(|k| format!("has:{}", kind_for(world, player, k))),
                ),
                AgeRequirement::Tech(t) => needs.push(format!("tech:{t}")),
                AgeRequirement::KindsOf { age: of, count } => needs.extend(
                    kinds_of(world, own, data, rules, *of, *count)
                        .into_iter()
                        .map(|k| format!("has:{k}")),
                ),
            }
        }
        add(
            Act::Advance,
            cost(next.cost),
            needs,
            format!("in:{:?}", next.age),
        );
    }
    for def in data.buildings.values().filter(|d| !d.shore) {
        // The earliest age it trains a soldier in for this player.
        let soldier_age = def
            .trains
            .iter()
            .filter(|u| super::act::army_unit(data, rules, u))
            .filter_map(|u| opens(u))
            .min();
        if let (Some(at), Some(built)) = (soldier_age, opens(&def.id)) {
            add(
                Act::TrainArmy(def.id.clone()),
                2.0,
                vec![format!("has:{}", def.id), format!("in:{:?}", at.max(built))],
                "army".into(),
            );
        }
    }
    add(Act::Attack, 1.0, vec!["army".into()], "attacked".into());
    add(Act::TakeRegion, 1.0, vec!["army".into()], "region".into());
    add(Act::Defend, 1.0, Vec::new(), "defended".into());
    out
}

/// The `count` kinds of `of`'s age that meet a "kinds of an age" requirement: those it has
/// (finished), then the rules' preferred ones it may have, in order.
fn kinds_of(
    world: &World,
    own: &Own,
    data: &GameData,
    rules: &PlanRules,
    of: Age,
    count: u32,
) -> Vec<String> {
    let of_age = |k: &str| k != TOWN_CENTER && data.buildings.get(k).is_some_and(|b| b.age == of);
    let mut chosen: Vec<String> = own
        .buildings
        .iter()
        .filter(|b| b.finished && of_age(&b.kind))
        .map(|b| b.kind.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    for k in rules.age_kinds.get(&of).into_iter().flatten() {
        let k = kind_for(world, own.player, k);
        if !chosen.contains(&k) && of_age(&k) && nation::opens(world, own.player, &k).is_some() {
            chosen.push(k);
        }
    }
    chosen.truncate(count as usize);
    chosen
}

/// The steps that lead to `goal` from `actions`: those making a fact it wants, then those making
/// what they need, and so on.
fn relevant(goal: &BTreeSet<String>, actions: &[(GoapAction, Act)]) -> Vec<(GoapAction, Act)> {
    let mut wanted = goal.clone();
    let mut taken = vec![false; actions.len()];
    loop {
        let mut grew = false;
        for (i, (a, _)) in actions.iter().enumerate() {
            if !taken[i] && a.effects.keys().any(|k| wanted.contains(k)) {
                taken[i] = true;
                grew = true;
                wanted.extend(a.preconditions.keys().cloned());
            }
        }
        if !grew {
            break;
        }
    }
    actions
        .iter()
        .zip(taken)
        .filter(|(_, t)| *t)
        .map(|(a, _)| a.clone())
        .collect()
}

/// The plan for `goal` from `state`: its steps in order; empty when the goal already holds; `None`
/// when nothing gets there.
///
/// The planner leaves steps of equal cost in no particular order; they are put in the goal's: a
/// step goes with the first of the goal's facts it leads to, and the steps keep their order
/// within that (a step a later one needs leads to every fact that one does, so it stays before).
pub fn plan(
    world: &World,
    state: &GoapState,
    goal: &[Fact],
    own: &Own,
    data: &GameData,
    actions: &[(GoapAction, Act)],
) -> Option<Vec<Act>> {
    let keys: Vec<String> = goal.iter().map(|f| key(world, f, own, data)).collect();
    let wanted: BTreeSet<String> = keys.iter().cloned().collect();
    if wanted.iter().all(|k| state.get(k) == Some(true)) {
        return Some(Vec::new());
    }
    let useful = relevant(&wanted, actions);
    let goal = wanted.iter().fold(GoapGoal::new("goal", 1.0), |g, k| {
        g.add_desired_state(k, true)
    });
    let only: Vec<GoapAction> = useful.iter().map(|(a, _)| a.clone()).collect();
    let steps = GoapPlanner::plan(state, &only, &[goal])?;
    // The first goal fact each step leads to, from the last step back.
    let mut first = vec![usize::MAX; steps.len()];
    for i in (0..steps.len()).rev() {
        let made: Vec<&String> = steps[i].effects.keys().collect();
        let direct = keys
            .iter()
            .position(|k| made.contains(&k))
            .unwrap_or(usize::MAX);
        let through = (i + 1..steps.len())
            .filter(|&j| steps[j].preconditions.keys().any(|k| made.contains(&k)))
            .map(|j| first[j])
            .min()
            .unwrap_or(usize::MAX);
        first[i] = direct.min(through);
    }
    let mut order: Vec<usize> = (0..steps.len()).collect();
    order.sort_by_key(|&i| first[i]);
    Some(
        order
            .into_iter()
            .filter_map(|i| {
                useful
                    .iter()
                    .find(|(a, _)| a.name == steps[i].name)
                    .map(|(_, act)| act.clone())
            })
            .collect(),
    )
}

/// The steps of `plan` that can be taken now: their preconditions hold in `state`.
pub fn ready(plan: &[Act], state: &GoapState, actions: &[(GoapAction, Act)]) -> Vec<Act> {
    plan.iter()
        .filter(|act| {
            actions
                .iter()
                .find(|(_, a)| a == *act)
                .is_some_and(|(g, _)| state.meets_conditions(&g.preconditions))
        })
        .cloned()
        .collect()
}
