//! Healers (design document, section 5: the priest heals one hit point a second). Every step, each
//! healer standing still mends the nearest hurt unit of its own side within its range — not
//! itself, nor what its data says it does not heal — by its rate's share of the step.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::clock::HZ;
use super::combat::UnitGrid;
use super::ids::{SimId, SimIndex};
use super::unit::SimUnit;
use super::Health;
use crate::data::{GameData, MAX_AURA_RADIUS};

/// One step of every healer, in id order. Runs after combat, on the grid combat built this step.
pub(super) fn step(world: &mut World) {
    let Some(data) = world.get_resource::<GameData>().map(|d| d.clone()) else { return };
    let healers: Vec<(SimId, Entity)> = {
        let Some(index) = world.get_resource::<SimIndex>() else { return };
        let units = world.query::<&SimUnit>();
        index.iter().filter(|(_, e)| units.get(*e).is_some_and(|u| data.unit(&u.kind).is_some_and(|d| d.heal.is_some()))).collect()
    };
    for (id, healer) in healers {
        let standing = world.query::<&NavAgent>().get(healer).is_none_or(|a| a.target.is_none());
        if !standing {
            continue;
        }
        let Some(patient) = patient(world, &data, id, healer) else { continue };
        let Some(rate) = world.query::<&SimUnit>().get(healer).and_then(|u| data.unit(&u.kind)?.heal.as_ref().map(|h| h.rate)) else { continue };
        if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(patient) {
            h.hp = (h.hp + rate / HZ as f32).min(h.max);
        }
    }
}

/// The nearest hurt unit of the healer's side within its range, ties by id.
fn patient(world: &World, data: &GameData, id: SimId, healer: Entity) -> Option<Entity> {
    let (owner, kind, at) = world.query::<(&SimUnit, &Transform)>().get(healer).map(|(u, t)| (u.owner, u.kind.clone(), t.position))?;
    let def = data.unit(&kind)?;
    let heal = def.heal.as_ref()?;
    let (grid, index) = (world.get_resource::<UnitGrid>()?, world.get_resource::<SimIndex>()?);
    let units = world.query::<&SimUnit>();
    let health = world.query::<&Health>();
    grid.0
        .within(at, heal.range + def.radius + MAX_AURA_RADIUS)
        .into_iter()
        .filter(|((other, side), _)| *side == owner && *other != id)
        .filter_map(|((other, _), d)| {
            let e = index.entity(other)?;
            let them = data.unit(&units.get(e)?.kind)?;
            let hurt = health.get(e).is_some_and(|h| h.hp > 0.0 && h.hp < h.max);
            let reach = d - def.radius - them.radius;
            (hurt && reach <= heal.range && !them.tags.iter().any(|t| heal.not.contains(t))).then_some((other, e, d))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)))
        .map(|(_, e, _)| e)
}
