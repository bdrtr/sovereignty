//! What a computer player's army is made of (design document, section 12, "Ordu bileşimi"): it
//! counts the rivals' soldiers it knows of ([`Perception::enemy_units`], its own sight and memory),
//! and answers each by the counter table of its rules (`data/ai/plan.ron`'s `mix`, section 5's
//! table by tag) — half the rivals' soldiers riders, 40% of what it trains spearmen. The rest of
//! what it trains is the latest soldier it may train, the cheapest of those.
//!
//! What a building trains next is the counter furthest below its share of the army, counting
//! what is in training, among those the building may train; when the counter wanted most is
//! trained by no building it has, the cheapest building that trains it is raised. At a difficulty
//! that does not answer ("karma ordu, karşılık seçmez"), a building trains the soldier of those it
//! may train that the army has fewest of, and none is raised for a counter. A personality that
//! raids early trains its raiding party's riders first where they are trained ([`riders_first`]).

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::own::Own;
use super::perception::Perception;
use crate::data::{GameData, PlanRules};
use crate::sim::{nation, Job, PlayerId};

/// The share of the army each counter's tag should have, from the rivals' soldiers known: the
/// rules' counter share times the share of the seen that its row answers. Soldiers of the rules'
/// not-army tags (scouts) are not answered, nor counted.
pub fn wanted(
    data: &GameData,
    rules: &PlanRules,
    seen: &BTreeMap<String, u32>,
) -> BTreeMap<String, f32> {
    let tags = |kind: &str| data.unit(kind).map(|u| u.tags.clone()).unwrap_or_default();
    let counted: Vec<(Vec<String>, u32)> = seen
        .iter()
        .map(|(k, n)| (tags(k), *n))
        .filter(|(t, _)| !t.iter().any(|t| rules.not_army.contains(t)))
        .collect();
    let total: u32 = counted.iter().map(|(_, n)| n).sum();
    let mut out = BTreeMap::new();
    if total == 0 {
        return out;
    }
    for (tags, n) in counted {
        if let Some(row) = rules.mix.counters.iter().find(|c| tags.contains(&c.seen)) {
            *out.entry(row.train.clone()).or_insert(0.0) +=
                rules.mix.counter * n as f32 / total as f32;
        }
    }
    out
}

/// Whether a unit of `kind` carries `tag`.
fn tagged(data: &GameData, kind: &str, tag: &str) -> bool {
    data.unit(kind)
        .is_some_and(|u| u.tags.iter().any(|t| t == tag))
}

/// Its soldiers and those in training, by kind.
fn army_now(data: &GameData, rules: &PlanRules, own: &Own) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    for s in &own.soldiers {
        *out.entry(s.kind.clone()).or_insert(0) += 1;
    }
    for b in &own.buildings {
        for job in &b.jobs {
            if let Job::Unit(u) = job {
                if super::act::army_unit(data, rules, u) {
                    *out.entry(u.clone()).or_insert(0) += 1;
                }
            }
        }
    }
    out
}

/// The counters, most wanted first: each one's shortfall against its share of the army (with one
/// more soldier in it), those short only.
fn shortfalls(
    data: &GameData,
    rules: &PlanRules,
    own: &Own,
    known: &Perception,
) -> Vec<(String, f32)> {
    let now = army_now(data, rules, own);
    let size = now.values().sum::<u32>() as f32 + 1.0;
    let mut out: Vec<(String, f32)> = wanted(data, rules, &known.enemy_units)
        .into_iter()
        .map(|(tag, share)| {
            let have: u32 = now
                .iter()
                .filter(|(k, _)| tagged(data, k, &tag))
                .map(|(_, n)| n)
                .sum();
            let short = share * size - have as f32;
            (tag, short)
        })
        .filter(|(_, short)| *short > 0.0)
        .collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

/// The latest of `units`, then the cheapest, then by id.
fn best<'a>(data: &GameData, units: impl Iterator<Item = &'a String>) -> Option<String> {
    units
        .filter_map(|u| {
            data.unit(u)
                .map(|d| (d.age, d.cost.food + d.cost.wood + d.cost.gold, u.clone()))
        })
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)))
        .map(|(.., u)| u)
}

/// The soldiers `player` may train at a building of `kind` now.
fn trainable(
    world: &World,
    data: &GameData,
    rules: &PlanRules,
    player: PlayerId,
    kind: &str,
) -> Vec<String> {
    let Some(def) = data.buildings.get(kind) else {
        return Vec::new();
    };
    def.trains
        .iter()
        .filter(|u| super::act::army_unit(data, rules, u) && nation::open_now(world, player, u))
        .cloned()
        .collect()
}

/// The soldier to train at a building of `kind`: answering the rivals (`counters`), the counter
/// most wanted that it trains, else the latest it trains; else, for a mixed army, the one of those
/// it trains that the army has fewest of (in training counted), the latest of those, the cheapest.
pub fn pick(
    world: &World,
    data: &GameData,
    rules: &PlanRules,
    own: &Own,
    known: &Perception,
    kind: &str,
    counters: bool,
) -> Option<String> {
    let units = trainable(world, data, rules, own.player, kind);
    if !counters {
        let now = army_now(data, rules, own);
        let fewest = units
            .iter()
            .map(|u| now.get(u).copied().unwrap_or(0))
            .min()?;
        return best(
            data,
            units
                .iter()
                .filter(|u| now.get(*u).copied().unwrap_or(0) == fewest),
        );
    }
    for (tag, _) in shortfalls(data, rules, own, known) {
        if let Some(u) = best(data, units.iter().filter(|u| tagged(data, u, &tag))) {
            return Some(u);
        }
    }
    best(data, units.iter())
}

/// For a personality that raids early (its `riders`): a rider at a building of `kind` that trains
/// one, while it has fewer than that many riders, those in training counted. The latest rider,
/// the cheapest.
pub fn riders_first(ctx: &super::act::Ctx, kind: &str) -> Option<String> {
    let wanted = ctx.personality.riders;
    let tag = &ctx.rules.raid.tag;
    if wanted == 0 {
        return None;
    }
    let riders: u32 = army_now(ctx.data, ctx.rules, ctx.own)
        .iter()
        .filter(|(k, _)| tagged(ctx.data, k, tag))
        .map(|(_, n)| n)
        .sum();
    if riders >= wanted {
        return None;
    }
    let units = trainable(ctx.world, ctx.data, ctx.rules, ctx.own.player, kind);
    best(ctx.data, units.iter().filter(|u| tagged(ctx.data, u, tag)))
}

/// The buildings it trains its army at: every kind of its finished buildings that trains a
/// soldier it may train now, by kind.
pub fn trained_at(world: &World, data: &GameData, rules: &PlanRules, own: &Own) -> Vec<String> {
    let mut kinds: Vec<String> = own
        .buildings
        .iter()
        .filter(|b| b.finished)
        .map(|b| b.kind.clone())
        .collect();
    kinds.sort();
    kinds.dedup();
    kinds.retain(|k| !trainable(world, data, rules, own.player, k).is_empty());
    kinds
}

/// The building to raise for the counter wanted most, if none of its buildings (standing or going
/// up) trains it: the cheapest that does and may be raised now.
pub fn missing(
    world: &World,
    data: &GameData,
    rules: &PlanRules,
    own: &Own,
    known: &Perception,
) -> Option<String> {
    let (tag, _) = shortfalls(data, rules, own, known).into_iter().next()?;
    let trains_it = |kind: &str| {
        trainable(world, data, rules, own.player, kind)
            .iter()
            .any(|u| tagged(data, u, &tag))
    };
    if own.buildings.iter().any(|b| trains_it(&b.kind)) {
        return None;
    }
    data.buildings
        .values()
        .filter(|d| {
            super::plan::raised(d) && nation::open_now(world, own.player, &d.id) && trains_it(&d.id)
        })
        .min_by_key(|d| (d.cost.food + d.cost.wood + d.cost.gold, d.id.clone()))
        .map(|d| d.id.clone())
}
