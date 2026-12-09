//! Healers (design document, section 5: the priest heals one hit point a second). Every step, each
//! healer standing still mends the nearest hurt unit of its own side within its range — not
//! itself, nor what its data says it does not heal — by its rate's share of the step. A healing
//! building (section 6: the külliye) mends every such unit of its owner's within its range of its
//! footprint, those out of combat only where its data says so; several do not add up. The harbour
//! and the dockyard are such buildings for ships alone (section 7: a ship near one mends 2 a second).

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::building::SimBuilding;
use super::clock::HZ;
use super::combat::{Combat, LastHurt, UnitGrid};
use super::construction::Construction;
use super::ids::{SimId, SimIndex};
use super::unit::SimUnit;
use super::Health;
use crate::data::{GameData, Heal, MAX_AURA_RADIUS};

/// One step of every healer, in id order. Runs after combat, on the grid combat built this step.
pub(super) fn step(world: &mut World) {
    let Some(data) = world.get_resource::<GameData>().map(|d| d.clone()) else {
        return;
    };
    buildings(world, &data);
    let healers: Vec<(SimId, Entity)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let units = world.query::<&SimUnit>();
        index
            .iter()
            .filter(|(_, e)| {
                units
                    .get(*e)
                    .is_some_and(|u| data.unit(&u.kind).is_some_and(|d| d.heal.is_some()))
            })
            .collect()
    };
    for (id, healer) in healers {
        let standing = world
            .query::<&NavAgent>()
            .get(healer)
            .is_none_or(|a| a.target.is_none());
        if !standing {
            continue;
        }
        let Some(patient) = patient(world, &data, id, healer) else {
            continue;
        };
        let Some(rate) = world.query::<&SimUnit>().get(healer).and_then(|u| {
            let def = data.unit(&u.kind)?;
            Some(
                def.heal.as_ref()?.rate * faster(world, u.owner, &super::modifiers::unit_tags(def)),
            )
        }) else {
            continue;
        };
        if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(patient) {
            h.hp = (h.hp + rate / HZ as f32).min(h.max);
        }
    }
}

/// The unit `healer` (a simulation entity) is mending, if it is one standing at the work: whom
/// [`step`] mends next. Read only, for the view, which plays a healer at work.
pub fn mending(world: &World, healer: Entity) -> Option<Entity> {
    let id = world.query::<&SimUnit>().get(healer)?.id;
    if world
        .query::<&NavAgent>()
        .get(healer)
        .is_some_and(|a| a.target.is_some())
    {
        return None;
    }
    let data = world.get_resource::<GameData>()?;
    patient(world, &data, id, healer)
}

/// The nearest hurt unit of the healer's side within its range, ties by id.
fn patient(world: &World, data: &GameData, id: SimId, healer: Entity) -> Option<Entity> {
    let (owner, kind, at) = world
        .query::<(&SimUnit, &Transform)>()
        .get(healer)
        .map(|(u, t)| (u.owner, u.kind.clone(), t.position))?;
    let def = data.unit(&kind)?;
    let heal = def.heal.as_ref()?;
    let (grid, index) = (
        world.get_resource::<UnitGrid>()?,
        world.get_resource::<SimIndex>()?,
    );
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
            (hurt && reach <= heal.range && heals(heal, &them.tags)).then_some((other, e, d))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)))
        .map(|(_, e, _)| e)
}

/// One step of every healing building: each hurt unit of its owner's in reach of one mends at the
/// best rate among those that reach it.
fn buildings(world: &mut World, data: &GameData) {
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    let mut mends: std::collections::BTreeMap<SimId, (Entity, f32)> =
        std::collections::BTreeMap::new();
    {
        let (Some(grid), Some(index)) = (
            world.get_resource::<UnitGrid>(),
            world.get_resource::<SimIndex>(),
        ) else {
            return;
        };
        let buildings = world.query::<(&SimBuilding, &Transform)>();
        let sites = world.query::<&Construction>();
        let units = world.query::<(&SimUnit, &Transform)>();
        let health = world.query::<&Health>();
        let fighting = world.query::<&Combat>();
        let hurt_at = world.query::<&LastHurt>();
        for (_, e) in index.iter() {
            let Some((b, centre)) = buildings.get(e).map(|(b, t)| (b, t.position)) else {
                continue;
            };
            let Some(heal) = data.buildings.get(&b.kind).and_then(|d| d.heal.as_ref()) else {
                continue;
            };
            if sites.get(e).is_some() {
                continue;
            }
            let calm = heal.out_of_combat.map(|s| (s * HZ as f32).round() as u64);
            let reach = heal.range + b.footprint.length() * 0.5 + MAX_AURA_RADIUS;
            for ((id, side), _) in grid.0.within(centre, reach) {
                if side != b.owner {
                    continue;
                }
                let Some(u) = index.entity(id) else { continue };
                let Some((unit, at)) = units.get(u).map(|(s, t)| (s, t.position)) else {
                    continue;
                };
                let Some(def) = data.unit(&unit.kind) else {
                    continue;
                };
                let hurt = health.get(u).is_some_and(|h| h.hp > 0.0 && h.hp < h.max);
                let near = b.distance_to(centre, at) - def.radius <= heal.range;
                let healable = heals(heal, &def.tags);
                let out_of_combat = calm.is_none_or(|calm| {
                    fighting.get(u).is_none_or(|c| c.target.is_none())
                        && hurt_at
                            .get(u)
                            .is_none_or(|h| step.saturating_sub(h.0) >= calm)
                });
                // Cut off from supply (section 2): only a healer mends it.
                let supplied = !super::supply::cut_off(world, u);
                if hurt && near && healable && out_of_combat && supplied {
                    let best = mends.entry(id).or_insert((u, 0.0));
                    best.1 = best.1.max(
                        heal.rate
                            * faster(
                                world,
                                b.owner,
                                &super::modifiers::building_tags(&data.buildings[&b.kind]),
                            ),
                    );
                }
            }
        }
    }
    for (u, rate) in mends.into_values() {
        if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(u) {
            h.hp = (h.hp + rate / HZ as f32).min(h.max);
        }
    }
}

/// Whether `heal` mends a unit tagged `tags`: none it leaves out, and one it is limited to.
fn heals(heal: &Heal, tags: &[String]) -> bool {
    !tags.iter().any(|t| heal.not.contains(t))
        && (heal.only.is_empty() || tags.iter().any(|t| heal.only.contains(t)))
}

/// How much faster than its data `owner`'s healer tagged `tags` heals (the healers' mastery).
fn faster(world: &World, owner: super::PlayerId, tags: &[String]) -> f32 {
    world
        .get_resource::<super::Modifiers>()
        .map_or(1.0, |m| m.factor(owner, tags, crate::data::Stat::HealRate))
}
