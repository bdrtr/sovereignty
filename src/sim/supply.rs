//! Supply (design document, section 2, "İkmal", marked "test edilecek"): an army that stays longer
//! than the rules' time out of supply strikes the rules' factor weaker, and no building heals it —
//! a healer still does ("Şifacı olmadan iyileşemez").
//!
//! A unit is in supply in a region its owner holds that is linked to their town center, or that
//! holds one of their town centers; anywhere else — neutral ground, the enemy's, a region of its
//! own that no road joins — it is out. The army is what fights on land: units with an attack and no
//! draught (ships keep the sea without a supply line), but those the rules exempt (villagers). Worked out every step, after the regions are
//! linked; a unit marked out of supply carries the step it went out ([`OutOfSupply`]).

use gizmo::prelude::*;

use super::clock::HZ;
use super::combat::Combat;
use super::region::Regions;
use super::unit::SimUnit;
use super::{PlayerId, SimClock};
use crate::data::GameData;

/// Out of supply since `since`, a step (a component).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OutOfSupply {
    pub since: u64,
}
gizmo::core::impl_component!(OutOfSupply);

/// Whether `player`'s army is in supply at `at`.
pub fn supplied(regions: &Regions, player: PlayerId, at: Vec2) -> bool {
    regions
        .at(at)
        .map(|id| regions.get(id))
        .is_some_and(|r| r.owner == Some(player) && (r.linked || r.home))
}

pub(super) fn step(world: &mut World) {
    let Some(regions) = world.get_resource::<Regions>().map(|r| r.clone()) else {
        return;
    };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let changes: Vec<(Entity, bool)> = {
        let Some(data) = world.get_resource::<GameData>() else {
            return;
        };
        let exempt = &data.rules.supply.exempt;
        let army = |d: &crate::data::UnitDef| {
            d.water.is_none() && d.attack.is_some() && !d.tags.iter().any(|t| exempt.contains(t))
        };
        let marked = world.query::<&OutOfSupply>();
        world
            .query::<(Entity, &SimUnit, &Transform, &Combat)>()
            .iter()
            .filter(|(_, u, _, _)| data.unit(&u.kind).is_some_and(army))
            .filter_map(|(e, u, t, _)| {
                let out = !supplied(&regions, u.owner, Vec2::new(t.position.x, t.position.z));
                (out != marked.get(e).is_some()).then_some((e, out))
            })
            .collect()
    };
    for (e, out) in changes {
        if out {
            world.add_component(e, OutOfSupply { since: step });
        } else {
            world.remove_component::<OutOfSupply>(e);
        }
    }
}

/// Whether `unit` has been out of supply longer than the rules allow: it strikes weaker and no
/// building heals it.
pub fn cut_off(world: &World, unit: Entity) -> bool {
    let Some(out) = world.query::<&OutOfSupply>().get(unit).copied() else {
        return false;
    };
    let Some(after) = world
        .get_resource::<GameData>()
        .map(|d| d.rules.supply.after)
    else {
        return false;
    };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    step.saturating_sub(out.since) >= (after * HZ as f32).round() as u64
}

/// The factor on `unit`'s strikes: the rules' while it is cut off, 1 otherwise.
pub fn attack_factor(world: &World, unit: Entity) -> f32 {
    if cut_off(world, unit) {
        world
            .get_resource::<GameData>()
            .map_or(1.0, |d| d.rules.supply.attack)
    } else {
        1.0
    }
}
