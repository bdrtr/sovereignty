//! A move order for several units: they march as one body.
//!
//! One unit goes where it is sent. Several sent to one point used to pile onto it and shove each
//! other apart; now each gets its own place in a block centred on the point and facing the way
//! they march — melee in front, ranged behind, the rest (villagers, scouts) last — and all go at
//! the slowest one's pace, their routes read off one flow field (`gizmo::rts::formation`,
//! `NavAgent::set_target_in_group`).

use gizmo::ai::{Mover, NavAgent, NavGrid, Travel};
use gizmo::prelude::*;
use gizmo::rts::formation::{self, Member};

use super::ids::SimId;
use super::unit::SimUnit;
use crate::data::{AttackKind, GameData, UnitDef};

/// Room between two bodies in the block, metres.
const GAP: f32 = 0.6;

/// `goal`, or where the ground `who` crosses comes nearest it when it lies on ground it does not:
/// the shore for a soldier sent out to sea, the water's edge for a ship sent inland.
pub(super) fn own_ground(world: &World, who: Mover, goal: Vec3) -> Vec3 {
    let Some(nav) = world.get_resource::<NavGrid>() else {
        return goal;
    };
    if !nav.has_water() || who.travel.crosses(nav.surface_at_world(goal)) {
        return goal;
    }
    nearest_open(world, who, goal)
}

/// The centre of the cell nearest `at` in a straight line that `who` may stand on (its ground, no
/// building on it); `at` itself if there is none on the map.
pub(super) fn nearest_open(world: &World, who: Mover, at: Vec3) -> Vec3 {
    let goal = at;
    let Some(nav) = world.get_resource::<NavGrid>() else {
        return goal;
    };
    let cell = nav.world_to_grid(goal);
    if nav.walkable_as(cell, who) {
        return goal;
    }
    let Some(first) = nav.nearest_walkable_as(cell, nav.width.max(nav.height), who) else {
        return goal;
    };
    // The search goes ring by ring (square ones): the nearest in a straight line may lie up to √2
    // as many rings out, so look over that square for it.
    let reach = (first.x - cell.x).abs().max((first.z - cell.z).abs());
    let r = (reach as f32 * std::f32::consts::SQRT_2).ceil() as i32;
    let d2 = |c: gizmo::ai::pathfinding::GridPos| (c.x - cell.x).pow(2) + (c.z - cell.z).pow(2);
    let nearest = (-r..=r)
        .flat_map(|dx| {
            (-r..=r).map(move |dz| {
                gizmo::ai::pathfinding::GridPos::new(cell.x + dx, cell.y, cell.z + dz)
            })
        })
        .filter(|c| nav.walkable_as(*c, who))
        .min_by_key(|c| (d2(*c), c.x, c.z))
        .unwrap_or(first);
    nav.grid_to_world(nearest)
}

/// Where a kind marches in a block: 0 in front.
fn rank(def: &UnitDef) -> u8 {
    match def.attack.as_ref().map(|a| a.kind) {
        Some(AttackKind::Melee) if !def.tags.iter().any(|t| t == "scout") => 0,
        Some(AttackKind::Pierce) => 1,
        _ => 2,
    }
}

/// Sends `units` (alive, the orderer's own, in the order's order) to `to` on the ground — or, sent
/// onto ground they do not cross (soldiers onto the sea), to the nearest of their own ground to it:
/// the shore. Those on land and the ships of each draught march apart, each to its own ground.
pub(super) fn order(world: &mut World, units: &[Entity], to: Vec2) {
    let travel = |w: &World, e: Entity| w.query::<&NavAgent>().get(e).map(|a| a.travel);
    let mut kinds: Vec<Option<Travel>> = units.iter().map(|&e| travel(world, e)).collect();
    kinds.dedup();
    if kinds.len() > 1 {
        let mut seen = Vec::new();
        for &e in units {
            let t = travel(world, e);
            if !seen.contains(&t) {
                seen.push(t);
                let group: Vec<Entity> = units
                    .iter()
                    .copied()
                    .filter(|&u| travel(world, u) == t)
                    .collect();
                march(world, &group, to);
            }
        }
        return;
    }
    march(world, units, to);
}

/// [`order`] for units that all cross the same ground.
fn march(world: &mut World, units: &[Entity], to: Vec2) {
    let who = units
        .first()
        .and_then(|&e| world.query::<&NavAgent>().get(e).map(|a| a.mover()));
    let goal = Vec3::new(to.x, 0.0, to.y);
    let goal = who.map_or(goal, |who| own_ground(world, who, goal));
    if units.len() < 2 {
        for &e in units {
            if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
                agent.set_target(goal);
            }
        }
        return;
    }
    let (members, widest) = {
        let data = world
            .get_resource::<GameData>()
            .expect("sim::setup inserts the GameData");
        let ts = world.query::<&Transform>();
        let sim = world.query::<&SimUnit>();
        let mut widest: f32 = 0.0;
        let members: Vec<(Member<SimId>, Entity)> = units
            .iter()
            .filter_map(|&e| {
                let unit = sim.get(e)?;
                let def = data.unit(&unit.kind)?;
                widest = widest.max(def.radius);
                Some((
                    Member {
                        key: unit.id,
                        at: ts.get(e)?.position,
                        rank: rank(def),
                        speed: def.speed * data.rules.speed_scale,
                    },
                    e,
                ))
            })
            .collect();
        (members, widest)
    };
    let list: Vec<Member<SimId>> = members.iter().map(|(m, _)| *m).collect();
    let centre = list.iter().map(|m| m.at).fold(Vec3::ZERO, |a, p| a + p) / list.len() as f32;
    let pace = formation::pace(&list);
    let slots = formation::slots(
        &list,
        goal,
        Vec2::new(goal.x - centre.x, goal.z - centre.z),
        2.0 * widest + GAP,
    );
    for (id, slot) in slots {
        let Some(&(_, e)) = members.iter().find(|(m, _)| m.key == id) else {
            continue;
        };
        if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
            agent.set_target_in_group(slot, goal, Some(pace));
        }
    }
}
