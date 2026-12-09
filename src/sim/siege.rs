//! Siege (design document, sections 4, 5 and 11): what a siege engine does besides an ordinary
//! shot. Its stone or iron shot strikes round where it lands ([`splash`]), a siphon's flame every
//! enemy in a cone before it ([`cone`]); the mangonel cannot
//! shoot at what is nearer than its least range, and must set up before it shoots and pack up
//! again before it moves ([`Deploy`]). What it does to a building is its attack's
//! `building_damage`, against the building's armour (`combat::damage`).

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::clock::HZ;
use super::combat::{self, UnitGrid};
use super::ids::{SimId, SimIndex};
use super::unit::SimUnit;
use super::PlayerId;
use crate::data::{Attack, GameData, MAX_AURA_RADIUS};

/// A shot that strikes round where it lands: within `radius` metres of its target, every enemy
/// unit takes the `attack`'s damage as well.
#[derive(Clone, Debug, PartialEq)]
pub struct Splash {
    pub radius: f32,
    pub attack: Attack,
    /// The tags of who shot it.
    pub by: Vec<String>,
}

/// How far a siege engine that sets up is set up (a component on such engines once they have
/// begun): `steps` of its setup time done; `held`, where it was sent while it packs up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Deploy {
    pub steps: u32,
    pub held: Option<Vec3>,
}
gizmo::core::impl_component!(Deploy);

impl Deploy {
    pub(super) fn hash_into(&self, h: &mut impl std::hash::Hasher) {
        use std::hash::Hash;
        self.steps.hash(h);
        self.held.map(|v| v.to_array().map(f32::to_bits)).hash(h);
    }
}

/// Steps `attack` takes to set up (and to pack up); 0 for one that shoots as it stands.
fn setup_steps(attack: &Attack) -> u32 {
    attack.setup.map_or(0, |s| (s * HZ as f32).round() as u32)
}

/// Whether `unit` is set up to shoot with `attack`.
pub(super) fn ready(world: &World, unit: Entity, attack: &Attack) -> bool {
    let need = setup_steps(attack);
    need == 0
        || world
            .query::<&Deploy>()
            .get(unit)
            .is_some_and(|d| d.steps >= need && d.held.is_none())
}

/// One step of setting `unit` up, standing in reach of its target.
pub(super) fn set_up(world: &mut World, unit: Entity, attack: &Attack) {
    let need = setup_steps(attack);
    if world.query::<&Deploy>().get(unit).is_none() {
        world.add_component(unit, Deploy::default());
    }
    if let Some(mut d) = world.query_mut::<&mut Deploy>().get_mut(unit) {
        if d.held.is_none() {
            d.steps = (d.steps + 1).min(need);
        }
    }
}

/// `unit` was given a new order: where it was sent before is forgotten (it still packs up before
/// it goes where the new order sends it).
pub(super) fn forget(world: &mut World, unit: Entity) {
    if let Some(mut d) = world.query_mut::<&mut Deploy>().get_mut(unit) {
        d.held = None;
    }
}

/// One step of every engine packing up, in id order: one sent somewhere while set up stays where
/// it is, its destination held, until it has packed up; then it goes. Runs after combat, before
/// anything moves.
pub(super) fn step(world: &mut World) {
    let engines: Vec<Entity> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let deployed = world.query::<&Deploy>();
        index
            .iter()
            .filter(|(_, e)| deployed.get(*e).is_some_and(|d| d.steps > 0))
            .map(|(_, e)| e)
            .collect()
    };
    for unit in engines {
        let wants = world.query::<&NavAgent>().get(unit).and_then(|a| a.target);
        let Some(mut d) = world.query::<&Deploy>().get(unit).copied() else {
            continue;
        };
        if wants.is_none() && d.held.is_none() {
            continue;
        }
        if let Some(to) = wants {
            d.held = Some(to);
            if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(unit) {
                agent.clear_target();
            }
        }
        d.steps -= 1;
        if d.steps == 0 {
            if let (Some(to), Some(mut agent)) = (
                d.held.take(),
                world.query_mut::<&mut NavAgent>().get_mut(unit),
            ) {
                agent.set_target(to);
            }
        }
        if let Some(mut slot) = world.query_mut::<&mut Deploy>().get_mut(unit) {
            *slot = d;
        }
    }
}

/// A shot of `owner`'s that landed at `at` on `target`: every other enemy unit within its
/// splash's radius of `at` (body included) takes the attack too.
pub(super) fn splash(
    world: &mut World,
    owner: PlayerId,
    from: SimId,
    at: Vec3,
    target: Option<Entity>,
    splash: &Splash,
) {
    let struck: Vec<Entity> = {
        let (Some(grid), Some(index), Some(data)) = (
            world.get_resource::<UnitGrid>(),
            world.get_resource::<SimIndex>(),
            world.get_resource::<GameData>(),
        ) else {
            return;
        };
        let units = world.query::<&SimUnit>();
        let ground = Vec3::new(at.x, 0.0, at.z);
        grid.0
            .within(ground, splash.radius + MAX_AURA_RADIUS)
            .into_iter()
            .filter(|((_, side), _)| *side != owner)
            .filter_map(|((id, _), d)| {
                let e = index.entity(id)?;
                let body = data.unit(&units.get(e)?.kind).map_or(0.0, |u| u.radius);
                (Some(e) != target && d <= splash.radius + body).then_some((id, e))
            })
            .collect::<std::collections::BTreeMap<SimId, Entity>>()
            .into_values()
            .collect()
    };
    for e in struck {
        let amount = combat::damage(world, &splash.attack, &splash.by, e);
        combat::hurt(world, e, amount, from);
    }
}

/// A flame of `owner`'s unit `from`, standing at `at` and turned toward `toward` where its target
/// `target` was struck already: every other enemy unit whose body comes within the attack's reach
/// (its range and the two bodies, as a blow's) inside a cone of its `cone` degrees takes it too.
#[allow(clippy::too_many_arguments)]
pub(super) fn cone(
    world: &mut World,
    owner: PlayerId,
    from: SimId,
    at: Vec3,
    toward: Vec3,
    target: Entity,
    attack: &Attack,
    by: &[String],
) {
    let Some(degrees) = attack.cone else { return };
    let ahead = Vec3::new(toward.x - at.x, 0.0, toward.z - at.z).normalize_or(Vec3::Z);
    let half = (degrees * 0.5).to_radians().cos();
    let struck: Vec<Entity> = {
        let (Some(grid), Some(index), Some(data)) = (
            world.get_resource::<UnitGrid>(),
            world.get_resource::<SimIndex>(),
            world.get_resource::<GameData>(),
        ) else {
            return;
        };
        let units = world.query::<&SimUnit>();
        let own = index
            .entity(from)
            .and_then(|e| units.get(e))
            .and_then(|u| data.unit(&u.kind))
            .map_or(0.0, |u| u.radius);
        grid.0
            .within(at, attack.range + own + MAX_AURA_RADIUS)
            .into_iter()
            .filter(|((_, side), _)| *side != owner)
            .filter_map(|((id, _), d)| {
                let e = index.entity(id)?;
                let body = data.unit(&units.get(e)?.kind).map_or(0.0, |u| u.radius);
                let p = world.query::<&Transform>().get(e)?.position;
                let towards = Vec3::new(p.x - at.x, 0.0, p.z - at.z);
                let inside = towards.length() < 1e-3 || towards.normalize().dot(ahead) >= half;
                (e != target && d <= attack.range + own + body && inside).then_some((id, e))
            })
            .collect::<std::collections::BTreeMap<SimId, Entity>>()
            .into_values()
            .collect()
    };
    for e in struck {
        let amount = combat::damage(world, attack, by, e);
        combat::hurt(world, e, amount, from);
    }
}
