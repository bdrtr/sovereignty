//! The computer opponent (design document, section 12, "Yapay zekâ rakip"), in three layers: the
//! strategy layer weighs six priorities once a second ([`strategy`]); the plan layer turns the one
//! chosen into the cheapest order of buildings, units, technologies and orders ([`plan`]), whose
//! steps that can be taken are carried out ([`act`]) beside the villagers' everyday work
//! ([`economy`]), villagers trained whatever is pursued, the army made of what answers the
//! rivals' soldiers it has seen ([`army`]); what lies beyond its base is worked from outposts
//! ([`logistics`]) joined home by rail in the third age ([`rails`]), and the rivals' carriers and
//! lines are raided ([`raid`]); on a coast it fishes and holds the sea ([`naval`]), and where its
//! army cannot walk it goes by sea ([`landing`]); a guardian keeps soldiers on the regions it holds
//! ([`guard`]); in the
//! Industrial Age it raises factories and researches the age's technologies ([`industry`]); the
//! unit layer drives each soldier every step ([`units`]). The
//! first minutes follow the nation's opening in place of a plan ([`opening`]). Each plays one of
//! the rules' personalities (section 12, "Kişilikler"): how it leans among the priorities, how soon
//! it goes back to war, whether it hunts villagers, raids early or guards its regions.
//!
//! It plays as a player does: it reads the simulation, through its own sight ([`perception`]),
//! and changes it only through the command queue. [`think`] runs before every simulation step;
//! each computer player weighs when its time comes, its rules from `data/ai/`. Nothing here is in
//! the simulation's state: a match replays from its commands alone.

pub mod act;
pub mod army;
pub mod claim;
pub mod economy;
pub mod guard;
pub mod industry;
pub mod landing;
pub mod logistics;
pub mod naval;
pub mod opening;
pub mod orders;
pub mod own;
pub mod perception;
pub mod plan;
pub mod raid;
pub mod rails;
pub mod site;
pub mod strategy;
#[cfg(test)]
mod tests;
pub mod units;

use std::collections::BTreeMap;

use gizmo::prelude::*;

use crate::data::ai::Priority;
use crate::data::{AiData, GameData};
use crate::sim::region::{RegionKind, Regions};
use crate::sim::{Command, CommandQueue, Nations, PlayerId, Researched, SimClock, HZ};
use act::Campaign;
use perception::Memory;

/// One computer player.
#[derive(Clone, Debug)]
pub struct AiPlayer {
    /// Its personality's id in the rules, picked for the match.
    pub personality: String,
    /// What it pursues, since its last weighing.
    pub priority: Priority,
    /// The last weighing's scores.
    pub scores: BTreeMap<Priority, f32>,
    /// The last plan for the priority, its steps in order.
    pub plan: Vec<plan::Act>,
    /// Its nation's opening, while it is played.
    pub opening: Option<opening::Run>,
    /// Each of its soldiers' behaviour trees, running state and all.
    pub trees: BTreeMap<crate::sim::SimId, gizmo::ai::BehaviorTree>,
    /// The rail line it lays to its outpost, once it has planned one.
    pub rails: Option<rails::Line>,
    /// The land's pieces, worked out at its first weighing.
    parts: Option<landing::Parts>,
    memory: Memory,
    pub campaign: Campaign,
    /// The step it weighs next.
    next: u64,
}

/// The computer players of the match, by player (a resource).
#[derive(Clone, Debug, Default)]
pub struct AiPlayers(pub BTreeMap<PlayerId, AiPlayer>);

impl AiPlayers {
    /// What `player` pursues, if it is a computer player.
    pub fn priority(&self, player: PlayerId) -> Option<Priority> {
        self.0.get(&player).map(|a| a.priority)
    }
}

/// SplitMix64's step: the personality's pick from the seed.
fn mix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Makes `players` computer players of the match set up in `world`, each with a personality the
/// `seed` picks (section 12, "Kişilikler": one a match), at the match's difficulty. Without the
/// rules (`data/ai/`) or the difficulty's level none plays, and that is an error.
pub fn start(world: &mut World, players: &[PlayerId], seed: u64) {
    let Some(rules) = world.get_resource::<GameData>().and_then(|d| d.ai.clone()) else {
        if !players.is_empty() {
            tracing::error!(
                players = players.len(),
                "no computer player plays: data/ai/ is missing"
            );
        }
        return;
    };
    let Some(level) = reaction_level(world) else {
        tracing::error!(
            players = players.len(),
            "no computer player plays: the match's difficulty is not in data/difficulty.ron"
        );
        return;
    };
    tracing::info!(difficulty = %level.name, reaction = level.reaction, gather = level.gather, "computer players' difficulty");
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let ids: Vec<&String> = rules.strategy.personalities.keys().collect();
    let mut ais = BTreeMap::new();
    for &player in players {
        let personality =
            ids[(mix(seed ^ u64::from(player.0)) % ids.len() as u64) as usize].clone();
        let nation = world
            .get_resource::<Nations>()
            .and_then(|n| n.0.get(&player).cloned());
        let opening = nation
            .as_ref()
            .and_then(|n| rules.openings.get(n))
            .zip(own::Own::of(world, player, &rules.strategy.villager))
            .map(|(o, own)| opening::Run::new(o, &own, step));
        tracing::info!(player = player.0, %personality, nation = nation.as_deref().unwrap_or("none"), opening = opening.is_some(), "computer player");
        // Their weighings a step apart, not all in one step.
        let ai = AiPlayer {
            personality,
            priority: Priority::Economy,
            scores: BTreeMap::new(),
            plan: Vec::new(),
            opening,
            trees: BTreeMap::new(),
            rails: None,
            parts: None,
            memory: Memory::from(step),
            campaign: Campaign::default(),
            next: step + u64::from(player.0),
        };
        ais.insert(player, ai);
    }
    world.insert_resource(AiPlayers(ais));
    let library = units::library();
    let missing = gizmo::ai::BehaviorTree::new(rules.units.tree.clone()).unresolved(&library);
    if !missing.is_empty() {
        tracing::error!(?missing, "data/ai/units.ron's tree names leaves the game does not have: its soldiers will not act on them");
    }
    world.insert_resource(library);
    world.insert_resource(units::Minds::default());
}

/// The match's difficulty level.
fn reaction_level(world: &World) -> Option<crate::data::Difficulty> {
    let data = world.get_resource::<GameData>()?;
    let id = world
        .get_resource::<crate::sim::settings::MatchSettings>()
        .and_then(|s| s.difficulty.clone());
    data.difficulty.level(id.as_deref()).cloned()
}

/// Before a simulation step: each computer player whose time has come (every reaction time of the
/// match's difficulty: section 12, "Zorluk seviyeleri") weighs its priorities,
/// plans for the one it pursues and gives its orders, due this step; then every computer soldier
/// ticks its behaviour tree.
pub fn think(world: &mut World) {
    let Some(mut ais) = world.remove_resource::<AiPlayers>() else {
        return;
    };
    let data = world.get_resource::<GameData>().map(|d| d.clone());
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let mut given = Vec::new();
    let level = reaction_level(world);
    if let Some((data, rules, level)) = data
        .as_ref()
        .and_then(|d| d.ai.as_ref().map(|r| (d, r)))
        .zip(level)
        .map(|((d, r), l)| (d, r, l))
    {
        let every = ((level.reaction * HZ as f32).round() as u64).max(1);
        for (&player, ai) in ais.0.iter_mut().filter(|(_, a)| step >= a.next) {
            ai.next = step + every;
            let orders = weigh_and_act(world, data, rules, &level, player, ai, step);
            given.extend(
                orders
                    .into_iter()
                    .filter_map(|kind| orders::within_reach(world, kind))
                    .map(|kind| Command { player, step, kind }),
            );
        }
    }
    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        for command in given {
            queue.push(command);
        }
    }
    units::tick(world, &mut ais);
    world.insert_resource(ais);
}

/// The steps to the next age taken beside whatever is pursued (the plan rules' `age_up`): with
/// the villagers at its share of the age's `target`, the buildings the next age asks for that are
/// neither standing nor going up — of an age's kinds, the plan's preferred ones first — and, with
/// them all standing, the advance. None while advancing, in the last age, or short of villagers.
fn age_up(
    world: &World,
    data: &GameData,
    p: &crate::data::PlanRules,
    own: &own::Own,
    target: u32,
) -> Vec<plan::Act> {
    let Some(up) = p.age_up else {
        return Vec::new();
    };
    let Some(next) = crate::sim::age::next(data, own.age) else {
        return Vec::new();
    };
    if own.advancing() || (own.villagers.len() as f32) < target as f32 * up.villagers {
        return Vec::new();
    }
    let raised = |kind: &str| own.has(kind) || own.going_up(kind);
    let mut steps = Vec::new();
    for need in &next.requires {
        match need {
            crate::data::AgeRequirement::KindsOf { age, count } => {
                let kinds: std::collections::BTreeSet<&str> = own
                    .buildings
                    .iter()
                    .filter(|b| {
                        b.kind != crate::sim::TOWN_CENTER
                            && data.buildings.get(&b.kind).is_some_and(|d| d.age == *age)
                    })
                    .map(|b| b.kind.as_str())
                    .collect();
                let short = (*count as usize).saturating_sub(kinds.len());
                let preferred = p.age_kinds.get(age).map(Vec::as_slice).unwrap_or_default();
                steps.extend(
                    preferred
                        .iter()
                        .filter(|k| !raised(k))
                        .take(short)
                        .map(|k| plan::Act::Build(k.clone())),
                );
            }
            crate::data::AgeRequirement::Buildings(kinds) => steps.extend(
                kinds
                    .iter()
                    .filter(|k| !raised(k))
                    .map(|k| plan::Act::Build(k.clone())),
            ),
            crate::data::AgeRequirement::Tech(_) => {}
        }
    }
    if crate::sim::age::unmet(world, own.player, next).is_none() {
        steps.push(plan::Act::Advance);
    }
    steps
}

/// One computer player's weighing, plan and orders.
fn weigh_and_act(
    world: &World,
    data: &GameData,
    rules: &AiData,
    level: &crate::data::Difficulty,
    player: PlayerId,
    ai: &mut AiPlayer,
    step: u64,
) -> Vec<crate::sim::CommandKind> {
    let Some(own) = own::Own::of(world, player, &rules.strategy.villager) else {
        return Vec::new();
    };
    let Some(personality) = rules.strategy.personalities.get(&ai.personality) else {
        return Vec::new();
    };
    let Some(known) = perception::perceive(
        world,
        &own,
        &rules.strategy,
        personality.rest,
        &mut ai.memory,
    ) else {
        return Vec::new();
    };
    let weighing = strategy::weigh(&known, &rules.strategy, &ai.personality, Some(ai.priority));
    tracing::trace!(step, player = player.0, scores = ?weighing.scores, inputs = ?known.inputs, "computer player weighs its priorities");
    if weighing.chosen != ai.priority {
        tracing::debug!(step, player = player.0, from = ?ai.priority, to = ?weighing.chosen, score = weighing.scores[&weighing.chosen], "computer player's priority changed");
    }
    ai.priority = weighing.chosen;
    ai.scores = weighing.scores;

    // What the facts are measured against.
    let held = world.get_resource::<Regions>().map_or(0, |r| {
        r.list
            .iter()
            .filter(|r| {
                matches!(r.kind, RegionKind::Normal | RegionKind::Rich) && r.owner == Some(player)
            })
            .count()
    });
    if ai.priority == Priority::Regions && held >= ai.campaign.regions_wanted {
        ai.campaign.regions_wanted = held + 1;
    }
    let p = &rules.plan;
    let measures = plan::Measures {
        villagers: rules.strategy.villagers_in(own.age),
        army: (p.army.least as f32).max(known.enemy_army * p.army.ratio),
        attacked: ai
            .campaign
            .attacked_at
            .is_some_and(|at| step.saturating_sub(at) < (p.attack_hold * HZ as f32) as u64),
        region: held >= ai.campaign.regions_wanted,
        defended: known.get(crate::data::ai::Input::Threat) < p.defended_below,
    };

    // The opening, while it lasts and no defence is called for; else the plan.
    let done = world
        .get_resource::<Researched>()
        .and_then(|r| r.0.get(&player).cloned())
        .unwrap_or_default();
    if ai
        .opening
        .as_mut()
        .is_some_and(|o| o.go_on(&own, &|t| done.contains(t), step))
    {
        tracing::info!(step, player = player.0, left = ?ai.opening.as_ref().and_then(|o| o.in_hand()), "computer player's opening is over");
        ai.opening = None;
    }
    let opening = ai
        .opening
        .as_ref()
        .filter(|_| ai.priority != Priority::Defence);
    let mut ready = match opening {
        Some(run) => {
            ai.plan = Vec::new();
            run.acts()
        }
        None => {
            let state = plan::facts(world, &own, &measures);
            let actions = plan::actions(world, &own, data, p);
            let steps = p
                .goals
                .get(&ai.priority)
                .and_then(|goal| plan::plan(world, &state, goal, &own, data, &actions))
                .unwrap_or_default();
            if steps != ai.plan {
                tracing::debug!(step, player = player.0, priority = ?ai.priority, plan = ?steps, "computer player's plan");
            }
            ai.plan = steps;
            plan::ready(&ai.plan, &state, &actions)
        }
    };
    // An army in training is trained at every building of its that trains one, as its make-up
    // wants; and a counter none of them trains gets its building.
    if let Some(i) = ready
        .iter()
        .position(|a| matches!(a, plan::Act::TrainArmy(_)))
    {
        ready.retain(|a| !matches!(a, plan::Act::TrainArmy(_)));
        let mut all: Vec<plan::Act> = army::trained_at(world, data, p, &own)
            .into_iter()
            .map(plan::Act::TrainArmy)
            .collect();
        all.extend(
            army::missing(world, data, p, &own, &known)
                .filter(|k| level.counters && !own.going_up(k))
                .map(plan::Act::Build),
        );
        let at = i.min(ready.len());
        ready.splice(at..at, all);
    }
    // The next age, whatever is pursued, once the villagers are there (the plan rules' `age_up`):
    // first of all, so the stock is kept for it.
    if opening.is_none() {
        let first = age_up(world, data, p, &own, measures.villagers);
        ready.retain(|a| !first.contains(a));
        ready.splice(0..0, first);
    }
    // Villagers are trained whatever is pursued, up to the age's target, with what the steps leave.
    if !ready.contains(&plan::Act::TrainVillagers) {
        ready.push(plan::Act::TrainVillagers);
    }
    let shares = opening
        .and_then(|o| o.work())
        .unwrap_or_else(|| p.shares_in(own.age));

    let mut orders = orders::Orders::new(own.stock);
    economy::builders(&own, data, &mut orders);
    economy::houses(world, data, &own, p, &mut orders);
    let villager = data
        .units
        .values()
        .find(|u| u.tags.contains(&rules.strategy.villager))
        .map_or("", |u| u.id.as_str());
    let parts = ai.parts.get_or_insert_with(|| {
        world
            .get_resource::<gizmo::ai::NavGrid>()
            .map(|nav| landing::Parts::of(&nav))
            .unwrap_or_default()
    });
    let ctx = act::Ctx {
        world,
        data,
        own: &own,
        known: &known,
        rules: p,
        villagers: measures.villagers,
        villager,
        step,
        parts,
        level,
        personality,
    };
    raid::run(
        &ctx,
        &ai.memory,
        ai.priority == Priority::Defence,
        &mut ai.campaign,
        &mut orders,
    );
    guard::run(&ctx, &mut ai.campaign, &mut orders);
    claim::run(&ctx, &mut ai.campaign, &mut orders);
    landing::take_regions(&ctx, &mut ai.campaign, &mut orders);
    act::carry_out(&ctx, &ready, &mut ai.memory, &mut ai.campaign, &mut orders);
    landing::sail(&ctx, &mut ai.campaign, &mut orders);
    landing::fight(&ctx, &mut ai.memory, &mut ai.campaign, &mut orders);
    economy::workers(world, data, &own, p, shares, &mut orders);
    industry::run(world, data, &own, p, shares, &mut orders);
    // What is wanted beyond the base, the larger share first.
    let mut wanted: Vec<(crate::data::Resource, f32)> = [
        (crate::data::Resource::Gold, shares.gold),
        (crate::data::Resource::Wood, shares.wood),
    ]
    .into_iter()
    .filter(|(_, s)| *s > 0.0)
    .collect();
    wanted.sort_by(|a, b| b.1.total_cmp(&a.1));
    let rivals: Vec<Vec2> = ai.memory.buildings.values().copied().collect();
    logistics::run(
        &ctx,
        &wanted.into_iter().map(|(r, _)| r).collect::<Vec<_>>(),
        &rivals,
        &mut orders,
    );
    rails::run(world, data, &own, p, &mut ai.rails, &mut orders);
    naval::run(&ctx, &mut ai.campaign, &mut orders);
    orders.given
}
