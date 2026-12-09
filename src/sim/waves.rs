//! Phase 1's scripted opponent — not an AI (roadmap, core prototype): at the times the match rules
//! give, a wave of units appears in front of the second player's town center and attack-moves on
//! the first player's.

use gizmo::prelude::*;

use super::building::SimBuilding;
use super::clock::HZ;
use super::scenario::Scenario;
use super::{combat, unit, PlayerId};
use crate::data::GameData;

/// Who attacks whom: the second player, the first.
const ATTACKER: PlayerId = PlayerId(1);
const DEFENDER: PlayerId = PlayerId(0);

/// Sends the waves due this step.
pub(super) fn step(world: &mut World) {
    let now = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    let due: Vec<(String, u32)> = {
        let Some(data) = world.get_resource::<GameData>() else {
            return;
        };
        data.rules
            .waves
            .iter()
            .filter(|w| (w.at * HZ as f32).round() as u64 == now)
            .flat_map(|w| w.units.iter().cloned())
            .collect()
    };
    if due.is_empty() {
        return;
    }
    let home = |player: PlayerId| {
        world
            .query::<(&SimBuilding, &Transform)>()
            .iter()
            .find(|(b, _)| b.owner == player && b.kind == "town_center")
            .map(|(b, t)| (b.clone(), t.position))
    };
    let (Some((_, from)), Some((target, target_at))) = (home(ATTACKER), home(DEFENDER)) else {
        return;
    };
    // Not the town center's middle — its cells are no place to walk to — but its side facing the
    // wave.
    let to = target.stand_spot(target_at, from);
    let ahead = Scenario::facing(Vec2::new(from.x, from.z));
    // In a block as near square as rows of at least four make it: a bench's wave of hundreds is not
    // to reach the sea or off the map in a column.
    let total: u32 = due.iter().map(|(_, n)| *n).sum();
    let columns = (total as f32).sqrt().ceil().max(4.0) as u32;
    let mut spawned = 0u32;
    for (kind, count) in due {
        let Some(def) = world
            .get_resource::<GameData>()
            .and_then(|d| d.unit(&kind).cloned())
        else {
            continue;
        };
        for _ in 0..count {
            // 10 m in front of the town center, toward the map's centre.
            let (col, row) = (
                (spawned % columns) as f32 - (columns as f32 - 1.0) * 0.5,
                (spawned / columns) as f32,
            );
            let side = Vec2::new(-ahead.y, ahead.x);
            let at = Vec2::new(from.x, from.z) + ahead * (10.0 + row * 2.0) + side * col * 2.0;
            let id = unit::spawn(world, &def, ATTACKER, Vec3::new(at.x, 0.0, at.y));
            if let Some(e) = world
                .get_resource::<super::SimIndex>()
                .and_then(|i| i.entity(id))
            {
                combat::attack_move(world, e, to);
            }
            spawned += 1;
        }
    }
    tracing::info!(
        step = now,
        player = ATTACKER.0,
        units = spawned,
        "attack wave sent"
    );
}
