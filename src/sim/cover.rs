//! Hiding in the forests (the owner's call, 2026-12-09: "ormanın içinde saklanan düşmanları
//! göremem lazım — tabi ormanların büyüklüğüne göre saklama kapasitesi olmalı"; section 9 had
//! "orman görüşü kesmez", kept simple until then). The match rules' `cover` says how:
//!
//! - a **forest** is the trees (nodes of the rules' kind) within `link` metres of one another, one
//!   joined to the next;
//! - a unit is **in** a forest with at least `around` of its trees within `inside` metres — among
//!   them, not at their edge, where a woodcutter works;
//! - a forest **hides** one unit of each side for every `per_unit` of its trees, the first by id;
//!   the rest are seen as anywhere else;
//! - a hidden unit is still **seen** by a side with a unit of its within `reveal` metres of it, and
//!   by everyone while it strikes (until its weapon is ready again).
//!
//! What a side does not see of another's it neither draws nor marks on its minimap, its computer
//! player does not know of, and its soldiers and towers do not take up on their own: an ambush.
//! Worked out with sight, the rules' times a second, from the match alone — the same everywhere.

use std::collections::{BTreeMap, BTreeSet};

use gizmo::prelude::*;

use super::{Combat, PlayerId, SimId, SimResource, SimUnit};
use crate::data::GameData;

/// Which units the forests hide, and from whom (a resource).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cover {
    /// A hidden unit, and the sides it is hidden from (a bit for each player).
    hidden: BTreeMap<SimId, u64>,
}

impl Cover {
    /// Whether `viewer` cannot see unit `unit` for the forest it is in.
    pub fn hides(&self, viewer: PlayerId, unit: SimId) -> bool {
        self.hidden
            .get(&unit)
            .is_some_and(|from| from & (1 << viewer.0.min(63)) != 0)
    }

    /// How many units are hidden from anyone.
    pub fn count(&self) -> usize {
        self.hidden.len()
    }
}

/// Whether `viewer` cannot see unit `unit` for the forest it is in (no cover: it can).
pub fn hides(world: &World, viewer: PlayerId, unit: SimId) -> bool {
    world
        .get_resource::<Cover>()
        .is_some_and(|c| c.hides(viewer, unit))
}

/// Works the cover out again, with sight (`super::step`).
pub(super) fn step(world: &mut World) {
    let Some((rules, updates)) = world
        .get_resource::<GameData>()
        .map(|d| (d.rules.cover.clone(), d.rules.sight.updates.max(1)))
    else {
        return;
    };
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    if !step.is_multiple_of(u64::from((super::HZ / updates).max(1))) {
        return;
    }
    let Some(rules) = rules else {
        world.insert_resource(Cover::default());
        return;
    };
    let flat = |t: &Transform| Vec2::new(t.position.x, t.position.z);

    // The forests: trees joined by `link`, through a grid of `link`-metre buckets.
    let trees: Vec<Vec2> = world
        .query::<(&SimResource, &Transform)>()
        .iter()
        .filter(|(n, _)| n.kind == rules.node && n.remaining > 0)
        .map(|(_, t)| flat(t))
        .collect();
    let bucket = |p: Vec2, size: f32| ((p.x / size).floor() as i32, (p.y / size).floor() as i32);
    let mut buckets: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
    for (i, p) in trees.iter().enumerate() {
        buckets.entry(bucket(*p, rules.link)).or_default().push(i);
    }
    let near = |p: Vec2, reach: f32| {
        let (bx, bz) = bucket(p, rules.link);
        let span = (reach / rules.link).ceil() as i32;
        let mut found = Vec::new();
        for dx in -span..=span {
            for dz in -span..=span {
                for &j in buckets
                    .get(&(bx + dx, bz + dz))
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                {
                    if trees[j].distance(p) <= reach {
                        found.push(j);
                    }
                }
            }
        }
        found
    };
    let mut forest = vec![usize::MAX; trees.len()];
    let mut sizes: Vec<usize> = Vec::new();
    for start in 0..trees.len() {
        if forest[start] != usize::MAX {
            continue;
        }
        let id = sizes.len();
        forest[start] = id;
        let mut open = vec![start];
        let mut size = 0;
        while let Some(i) = open.pop() {
            size += 1;
            for j in near(trees[i], rules.link) {
                if forest[j] == usize::MAX {
                    forest[j] = id;
                    open.push(j);
                }
            }
        }
        sizes.push(size);
    }

    // Who is in which forest, by side; the first by id each forest has room for are hidden — but
    // not one striking.
    let mut inside: BTreeMap<(usize, PlayerId), Vec<(SimId, Vec2)>> = BTreeMap::new();
    let mut everyone: Vec<(PlayerId, Vec2)> = Vec::new();
    {
        let combat = world.query::<&Combat>();
        let afloat = |e: Entity| super::combat::afloat(world, e);
        for (e, u, t) in world.query::<(Entity, &SimUnit, &Transform)>().iter() {
            let at = flat(t);
            everyone.push((u.owner, at));
            if afloat(e) || combat.get(e).is_some_and(|c| c.cooldown > 0) {
                continue;
            }
            let around = near(at, rules.inside);
            if around.len() < rules.around as usize {
                continue;
            }
            let nearest = around
                .iter()
                .copied()
                .min_by(|a, b| {
                    trees[*a]
                        .distance(at)
                        .total_cmp(&trees[*b].distance(at))
                        .then(a.cmp(b))
                })
                .expect("around is not empty");
            inside
                .entry((forest[nearest], u.owner))
                .or_default()
                .push((u.id, at));
        }
    }
    let players = world
        .get_resource::<super::Nations>()
        .map(|n| n.0.keys().copied().collect::<BTreeSet<PlayerId>>())
        .unwrap_or_default();
    let mut hidden = BTreeMap::new();
    for ((f, owner), mut units) in inside {
        units.sort_by_key(|(id, _)| *id);
        let room = sizes[f] / rules.per_unit.max(1) as usize;
        for (id, at) in units.into_iter().take(room) {
            // Hidden from every other side that has no one within `reveal` of it.
            let from = players
                .iter()
                .filter(|p| {
                    **p != owner
                        && !everyone
                            .iter()
                            .any(|(o, q)| o == *p && q.distance(at) <= rules.reveal)
                })
                .fold(0u64, |bits, p| bits | (1 << p.0.min(63)));
            if from != 0 {
                hidden.insert(id, from);
            }
        }
    }
    world.insert_resource(Cover { hidden });
}

#[cfg(test)]
mod tests;
