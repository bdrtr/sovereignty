//! A move order for several units: they march as one body.
//!
//! One unit goes where it is sent. Several sent to one point used to pile onto it and shove each
//! other apart; now each gets its own place in a block centred on the point and facing the way
//! they march — melee in front, ranged behind, the rest (villagers, scouts) last — and all go at
//! the slowest one's pace, their routes read off one flow field (`gizmo::rts::formation`,
//! `NavAgent::set_target_in_group`).

use gizmo::ai::NavAgent;
use gizmo::prelude::*;
use gizmo::rts::formation::{self, Member};

use super::ids::SimId;
use super::unit::SimUnit;
use crate::data::{AttackKind, GameData, UnitDef};

/// Room between two bodies in the block, metres.
const GAP: f32 = 0.6;

/// Where a kind marches in a block: 0 in front.
fn rank(def: &UnitDef) -> u8 {
    match def.attack.as_ref().map(|a| a.kind) {
        Some(AttackKind::Melee) if !def.tags.iter().any(|t| t == "scout") => 0,
        Some(AttackKind::Pierce) => 1,
        _ => 2,
    }
}

/// Sends `units` (alive, the orderer's own, in the order's order) to `to` on the ground.
pub(super) fn order(world: &mut World, units: &[Entity], to: Vec2) {
    let goal = Vec3::new(to.x, 0.0, to.y);
    if units.len() < 2 {
        for &e in units {
            if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
                agent.set_target(goal);
            }
        }
        return;
    }
    let (members, widest) = {
        let data = world.get_resource::<GameData>().expect("sim::setup inserts the GameData");
        let ts = world.query::<&Transform>();
        let sim = world.query::<&SimUnit>();
        let mut widest: f32 = 0.0;
        let members: Vec<(Member<SimId>, Entity)> = units
            .iter()
            .filter_map(|&e| {
                let unit = sim.get(e)?;
                let def = data.unit(&unit.kind)?;
                widest = widest.max(def.radius);
                Some((Member { key: unit.id, at: ts.get(e)?.position, rank: rank(def), speed: def.speed }, e))
            })
            .collect();
        (members, widest)
    };
    let list: Vec<Member<SimId>> = members.iter().map(|(m, _)| *m).collect();
    let centre = list.iter().map(|m| m.at).fold(Vec3::ZERO, |a, p| a + p) / list.len() as f32;
    let pace = formation::pace(&list);
    let slots = formation::slots(&list, goal, Vec2::new(goal.x - centre.x, goal.z - centre.z), 2.0 * widest + GAP);
    for (id, slot) in slots {
        let Some(&(_, e)) = members.iter().find(|(m, _)| m.key == id) else { continue };
        if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
            agent.set_target_in_group(slot, goal, Some(pace));
        }
    }
}
