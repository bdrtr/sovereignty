//! Buildings that shoot (design document, section 4: the arrow tower, 6 damage at 8 m; the castle,
//! four arrows). A finished building whose data gives it an attack looses its volley — `shots`
//! arrows — at the nearest enemy unit within its range of its footprint, at its attack's interval;
//! each arrow flies and lands as a unit's does (`combat::loose`).

use gizmo::prelude::*;

use super::building::SimBuilding;
use super::clock::HZ;
use super::combat;
use super::construction::Construction;
use super::ids::{SimId, SimIndex};
use crate::data::GameData;

/// Steps until a tower may shoot again (a component on the buildings that shoot).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Volley {
    pub cooldown: u32,
}
gizmo::core::impl_component!(Volley);

/// One step of every shooting building, in id order.
pub(super) fn step(world: &mut World) {
    let towers: Vec<(SimId, Entity)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let buildings = world.query::<&SimBuilding>();
        let sites = world.query::<&Construction>();
        let data = world.get_resource::<GameData>();
        let shooting = |kind: &str| {
            data.as_ref()
                .is_some_and(|d| d.buildings.get(kind).is_some_and(|b| b.attack.is_some()))
        };
        index
            .iter()
            .filter(|(_, e)| {
                sites.get(*e).is_none() && buildings.get(*e).is_some_and(|b| shooting(&b.kind))
            })
            .collect()
    };
    for (id, entity) in towers {
        shoot(world, id, entity);
    }
}

fn shoot(world: &mut World, id: SimId, entity: Entity) {
    let Some((b, at)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(entity)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return;
    };
    let Some(def) = world
        .get_resource::<GameData>()
        .and_then(|d| d.buildings.get(&b.kind).cloned())
    else {
        return;
    };
    let Some(mut attack) = def.attack.clone() else {
        return;
    };
    // Its owner's technologies: more arrows at once (murder holes), harder pierce (chemistry).
    if let Some(m) = world.get_resource::<super::Modifiers>() {
        let tags = super::modifiers::building_tags(&def);
        attack.shots += m
            .bonus(b.owner, &tags, crate::data::Stat::Shots)
            .round()
            .max(0.0) as u32;
        if attack.kind == crate::data::AttackKind::Pierce {
            attack.damage += m.bonus(b.owner, &tags, crate::data::Stat::PierceAttack);
        }
    }
    let cooldown = world
        .query::<&Volley>()
        .get(entity)
        .map_or(0, |v| v.cooldown);
    if cooldown > 0 {
        set(world, entity, cooldown - 1);
        return;
    }
    // Within range of the footprint's edge: search from the centre over range plus the half
    // diagonal, then keep only what is that close to the edge.
    let reach = attack.range + b.footprint.length() * 0.5;
    let Some(target) = combat::nearest_enemy(world, b.owner, at, reach, false) else {
        return;
    };
    let Some((target_entity, target_at, _)) = combat::target_of(world, target, b.owner) else {
        return;
    };
    if b.distance_to(at, target_at) > attack.range {
        return;
    }
    let amount = combat::damage(world, &attack, &def.tags, target_entity);
    let aim = combat::aim_of(world, b.owner, &super::modifiers::building_tags(&def));
    for _ in 0..attack.shots.max(1) {
        combat::loose(
            world,
            b.owner,
            id,
            at,
            target,
            target_at,
            amount,
            attack.projectile_speed.unwrap_or(1.0),
            None,
            aim,
        );
    }
    // Whoever is shot turns on the tower, as on any attacker (section 5): the arrow says who
    // loosed it.
    set(
        world,
        entity,
        ((attack.interval * HZ as f32).round() as u32).max(1),
    );
}

fn set(world: &mut World, entity: Entity, cooldown: u32) {
    if world.query::<&Volley>().get(entity).is_none() {
        world.add_component(entity, Volley { cooldown });
    } else if let Some(mut v) = world.query_mut::<&mut Volley>().get_mut(entity) {
        v.cooldown = cooldown;
    }
}
