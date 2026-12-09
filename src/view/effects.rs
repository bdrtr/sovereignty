//! Bursts drawn from what the simulation did, never fed back into it (design document, section 13:
//! "kıvılcım, toz"): sparks where a blow or an arrow lands (a unit's or a building's hit points went
//! down since the last frame); a puff of dust where a unit falls, a building is finished, or a
//! building collapses (its rubble is [`super::ruin`]'s); spray where a ship goes down; a flash and a
//! cloud of powder smoke at the muzzle of a gun as it fires, earth thrown up where a ball or a stone
//! comes down. Only where the viewer sees: nothing out of sight is told by a burst.
//!
//! What a shot is — an arrow, a siege engine's stone, a musket's ball or a cannon's — is told here
//! once ([`Shot`]), for what draws it, what bursts at it and what it sounds like.
//!
//! Each burst shown, and each shot loosed where the viewer sees, is also kept in [`Bursts`] for
//! what else answers it: the sound (`crate::sound`).
//!
//! Fires are [`super::fire`]'s and trails [`super::trails`]'.

use std::collections::{BTreeMap, BTreeSet};

use gizmo::prelude::*;
use gizmo::renderer::components::ParticleEmitter;

use crate::sim::{Construction, Health, SimBuilding, SimClock, SimId, SimUnit, HZ};

/// Where a spark appears on a unit: about its chest, metres.
const CHEST: f32 = 1.3;
/// Where a spark appears on a building, metres up.
const WALL: f32 = 1.5;

/// What a shot is, by what loosed it: gunpowder (the shooter's tags, a unit's or a building's) or
/// not, and whether it strikes all round where it lands. A shooter already gone is judged by its
/// shot alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    Arrow,
    Stone,
    Musket,
    Cannon,
}

impl Shot {
    pub fn of(world: &World, from: SimId, splash: bool) -> Self {
        let tags = world
            .get_resource::<crate::data::GameData>()
            .and_then(|data| {
                let e = world.get_resource::<crate::sim::SimIndex>()?.entity(from)?;
                match world.query::<&SimUnit>().get(e).map(|u| u.kind.clone()) {
                    Some(kind) => data.unit(&kind).map(|d| d.tags.clone()),
                    None => world
                        .query::<&SimBuilding>()
                        .get(e)
                        .and_then(|b| data.buildings.get(&b.kind).map(|d| d.tags.clone())),
                }
            });
        let gunpowder = tags.is_some_and(|t| t.iter().any(|t| t == "gunpowder"));
        match (gunpowder, splash) {
            (true, true) => Shot::Cannon,
            (true, false) => Shot::Musket,
            (false, true) => Shot::Stone,
            (false, false) => Shot::Arrow,
        }
    }

    /// Whether it comes down on the ground where it was aimed (and throws up earth there).
    pub fn lands(self) -> bool {
        matches!(self, Shot::Stone | Shot::Cannon)
    }
}

/// What happened, to burst at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Burst {
    /// A blow or an arrow landed on a unit.
    HitUnit,
    /// A blow, an arrow or a shot landed on a building.
    HitBuilding,
    /// A unit fell.
    Fell,
    /// A ship went down.
    Sank,
    /// A building of this footprint (its longer side, metres) was finished.
    Raised(f32),
    /// A building of this footprint collapsed.
    Collapsed(f32),
    /// A shot was loosed by `from` (an arrow, a ball, a stone: `splash` for one that strikes all
    /// round where it lands). No particles: the shaft or the ball is drawn.
    Loosed { from: SimId, splash: bool },
    /// A gun fired (`cannon`: a great one), its shot leaving `toward` (a unit vector): a flash at the
    /// muzzle and a cloud of smoke rolling out ahead of it. Heard as the shot loosed.
    Fired { cannon: bool, toward: Vec3 },
    /// A ball or a stone came down on the ground (`wet`: in the water). Heard as what it hits.
    Landed { wet: bool },
    /// Builders' work on a site: chips of timber and a little dust off its side. Not heard.
    Worked,
}

/// The bursts where the viewer sees since the sound last took them (a resource): each, and where.
#[derive(Default)]
pub struct Bursts(pub Vec<(Vec3, Burst)>);

/// What was seen of each object last frame (a resource): its hit points, and the buildings going
/// up.
#[derive(Default)]
pub(super) struct Seen {
    health: BTreeMap<SimId, f32>,
    going_up: BTreeSet<SimId>,
}

/// An effect's emitter, removed at simulation step `until`.
#[derive(Clone, Copy, Debug)]
struct Fades {
    until: u64,
}
gizmo::core::impl_component!(Fades);

/// Bursts for what happened since the last call: hits, and buildings finished; old emitters
/// removed.
pub(super) fn update(world: &mut World) {
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let mut seen = world.remove_resource::<Seen>().unwrap_or_default();
    let mut bursts: Vec<(Vec3, Burst)> = Vec::new();
    let mut health = BTreeMap::new();
    let mut going_up = BTreeSet::new();
    for (unit, h, t) in world.query::<(&SimUnit, &Health, &Transform)>().iter() {
        if seen
            .health
            .get(&unit.id)
            .is_some_and(|&before| h.hp < before)
        {
            bursts.push((t.position + Vec3::Y * CHEST, Burst::HitUnit));
        }
        health.insert(unit.id, h.hp);
    }
    {
        let construction = world.query::<&Construction>();
        for (e, b, h, t) in world
            .query::<(Entity, &SimBuilding, &Health, &Transform)>()
            .iter()
        {
            let rising = construction.get(e).is_some();
            if rising {
                going_up.insert(b.id);
            } else if seen.going_up.contains(&b.id) {
                bursts.push((t.position, Burst::Raised(b.footprint.max_element())));
            }
            // A building going up gains hit points; one being built is not hit when they fall back.
            if !rising && seen.health.get(&b.id).is_some_and(|&before| h.hp < before) {
                bursts.push((t.position + Vec3::Y * WALL, Burst::HitBuilding));
            }
            health.insert(b.id, h.hp);
        }
    }
    seen.health = health;
    seen.going_up = going_up;
    world.insert_resource(seen);
    for (at, what) in bursts {
        burst(world, at, what);
    }
    let gone: Vec<Entity> = world
        .query::<(Entity, &Fades)>()
        .iter()
        .filter(|(_, f)| f.until <= now)
        .map(|(e, _)| e)
        .collect();
    for e in gone {
        if let Some(e) = world.live(e) {
            world.despawn(e);
        }
    }
}

/// A burst at `at`, if the viewer sees the place; its emitter is removed once its particles are
/// gone.
pub(super) fn burst(world: &mut World, at: Vec3, what: Burst) {
    if !super::fog::sees(world, Vec2::new(at.x, at.z)) {
        return;
    }
    world
        .get_resource_mut_or_default::<Bursts>()
        .0
        .push((at, what));
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    for e in emitters(what) {
        let lasts = e.lifespan + e.lifespan_randomness;
        let until = now + ((lasts * HZ as f32).ceil() as u64).max(1);
        world.spawn_bundle((
            Transform::new(at),
            GlobalTransform::default(),
            e,
            Fades { until },
        ));
    }
}

/// The burst's emitters: one for most, a flash and its smoke for a gun, none for a shot loosed.
fn emitters(what: Burst) -> Vec<ParticleEmitter> {
    match what {
        Burst::Loosed { .. } => Vec::new(),
        Burst::Fired { cannon, toward } => vec![flash(cannon), smoke(cannon, toward)],
        _ => vec![emitter(what)],
    }
}

/// A gun's flash: a few bright, short-lived, large particles at the muzzle.
fn flash(cannon: bool) -> ParticleEmitter {
    let mut e = ParticleEmitter::one_shot(if cannon { 6 } else { 3 });
    e.initial_velocity = Vec3::ZERO;
    e.velocity_randomness = if cannon { 1.5 } else { 0.6 };
    e.lifespan = 0.09;
    e.lifespan_randomness = 0.03;
    (e.size_start, e.size_end) = if cannon { (3.2, 1.0) } else { (1.6, 0.5) };
    e.color_start = Vec4::new(1.0, 0.92, 0.6, 1.0);
    e.color_end = Vec4::new(1.0, 0.5, 0.15, 0.0);
    e
}

/// Powder smoke: thrown out ahead of the muzzle, slowing, swelling, rising a little and fading; a
/// cannon's a cloud that hangs for seconds, a musket's a puff.
fn smoke(cannon: bool, toward: Vec3) -> ParticleEmitter {
    // Thin: a line of sixteen firing together must not wall itself in.
    let (count, push, life, size, alpha) = if cannon {
        (16, 4.5, 2.4, (1.2, 5.0), 0.5)
    } else {
        (5, 2.0, 1.1, (0.6, 2.0), 0.32)
    };
    let mut e = ParticleEmitter::one_shot(count);
    e.initial_velocity = toward * push + Vec3::Y * 0.4;
    e.velocity_randomness = push * 0.35;
    e.gravity_scale = -0.03;
    e.lifespan = life;
    e.lifespan_randomness = life / 4.0;
    (e.size_start, e.size_end) = size;
    e.color_start = Vec4::new(0.78, 0.77, 0.74, alpha);
    e.color_end = Vec4::new(0.7, 0.7, 0.68, 0.0);
    e
}

/// The burst's particles. Sized for the game camera, about 30 m away: smaller reads as a few loose
/// pixels.
fn emitter(what: Burst) -> ParticleEmitter {
    // Steel on flesh, timber and plaster, the dry ground's tan, sea spray.
    let (sparks, chips, dust, spray) = (
        Vec4::new(1.0, 0.55, 0.12, 1.0),
        Vec4::new(0.55, 0.45, 0.33, 1.0),
        Vec4::new(0.56, 0.47, 0.33, 0.7),
        Vec4::new(0.92, 0.95, 0.97, 0.85),
    );
    let (count, colour, up, spread, life, size) = match what {
        Burst::HitUnit => (8, sparks, 1.2, 2.5, 0.3, (1.0, 0.0)),
        Burst::HitBuilding => (10, chips, 1.2, 1.5, 0.6, (1.4, 0.0)),
        Burst::Fell => (16, dust, 0.7, 1.3, 1.0, (1.0, 2.6)),
        Burst::Sank => (24, spray, 3.0, 2.2, 1.1, (1.0, 0.3)),
        Burst::Raised(side) => (
            (6.0 * side).clamp(12.0, 60.0) as u32,
            dust,
            0.5,
            0.35 * side,
            1.4,
            (1.2, 3.0),
        ),
        Burst::Collapsed(side) => (
            (10.0 * side).clamp(30.0, 120.0) as u32,
            dust,
            1.5,
            0.5 * side,
            2.6,
            (2.0, 5.0),
        ),
        // Clods of the dry ground and its dust thrown up and falling back; or a plume of water.
        Burst::Landed { wet: false } => (
            18,
            Vec4::new(0.42, 0.34, 0.24, 0.9),
            3.2,
            1.8,
            0.9,
            (1.1, 2.8),
        ),
        Burst::Landed { wet: true } => (16, spray, 4.0, 1.2, 0.9, (1.0, 0.4)),
        Burst::Worked => (7, chips, 1.6, 1.4, 0.7, (0.9, 0.5)),
        // (drawn by `emitters`, or not at all)
        Burst::Loosed { .. } | Burst::Fired { .. } => (0, dust, 0.0, 0.0, 0.0, (0.0, 0.0)),
    };
    let mut e = ParticleEmitter::one_shot(count);
    e.initial_velocity = Vec3::new(0.0, up, 0.0);
    e.velocity_randomness = spread;
    e.lifespan = life;
    e.lifespan_randomness = life / 3.0;
    e.size_start = size.0;
    e.size_end = size.1;
    e.color_start = colour;
    // Sparks cool toward red; dust and spray only fade.
    e.color_end = if matches!(what, Burst::HitUnit | Burst::HitBuilding) {
        Vec4::new(colour.x, colour.y * 0.6, colour.z * 0.4, 0.0)
    } else {
        colour.truncate().extend(0.0)
    };
    e
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use crate::sim::{setup, PlayerId, Scenario};
    use crate::view::Viewer;

    fn duel() -> World {
        let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        data.rules.waves.clear();
        let mut world = World::new();
        setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
        world.insert_resource(Viewer {
            player: PlayerId(0),
        });
        world
    }

    fn bursts(world: &World) -> usize {
        world.query::<&Fades>().iter().count()
    }

    #[test]
    fn a_hit_bursts_where_the_viewer_sees_and_nowhere_else() {
        let mut world = duel();
        for _ in 0..5 {
            crate::sim::step(&mut world);
        }
        update(&mut world);
        let mine = world
            .query::<(Entity, &SimUnit)>()
            .iter()
            .find(|(_, u)| u.owner == PlayerId(0))
            .map(|(e, _)| e)
            .unwrap();
        let theirs = world
            .query::<(Entity, &SimUnit)>()
            .iter()
            .find(|(_, u)| u.owner == PlayerId(1))
            .map(|(e, _)| e)
            .unwrap();
        for e in [mine, theirs] {
            world.query_mut::<&mut Health>().get_mut(e).unwrap().hp -= 1.0;
        }
        update(&mut world);
        assert_eq!(
            bursts(&world),
            1,
            "the viewer's own unit is hit in sight; the rival's, far off in the fog, is not shown"
        );
    }

    #[test]
    fn a_gun_fires_with_a_flash_and_smoke_ahead_of_it_and_a_ball_throws_up_the_ground_it_lands_on()
    {
        let cannon = emitters(Burst::Fired {
            cannon: true,
            toward: Vec3::X,
        });
        assert_eq!(cannon.len(), 2, "a flash and its smoke");
        assert!(
            cannon[0].lifespan < 0.2 && cannon[1].lifespan > 1.0,
            "a flash, then smoke that hangs"
        );
        assert!(
            cannon[1].initial_velocity.x > 0.0,
            "the smoke rolls out ahead of the muzzle"
        );
        let musket = emitters(Burst::Fired {
            cannon: false,
            toward: Vec3::X,
        });
        assert!(
            musket[1].size_end < cannon[1].size_end && musket[1].lifespan < cannon[1].lifespan,
            "a musket's a puff"
        );
        assert!(
            emitters(Burst::Loosed {
                from: SimId(1),
                splash: false
            })
            .is_empty(),
            "a shot loosed is drawn by itself"
        );
        let (dry, wet) = (
            emitter(Burst::Landed { wet: false }),
            emitter(Burst::Landed { wet: true }),
        );
        assert!(
            dry.color_start != wet.color_start,
            "earth on the ground, water in the sea"
        );
        assert!(
            Shot::Cannon.lands()
                && Shot::Stone.lands()
                && !Shot::Musket.lands()
                && !Shot::Arrow.lands()
        );
    }

    #[test]
    fn a_building_finished_raises_dust_once_and_the_bursts_go_when_their_particles_have() {
        let mut world = duel();
        crate::sim::step(&mut world);
        let tc = world
            .query::<(Entity, &SimBuilding)>()
            .iter()
            .find(|(_, b)| b.owner == PlayerId(0))
            .map(|(e, _)| e)
            .unwrap();
        world.add_component(
            tc,
            Construction {
                work_done: 0,
                work_total: 100,
            },
        );
        update(&mut world);
        assert_eq!(bursts(&world), 0, "going up, nothing yet");
        world.remove_component::<Construction>(tc);
        update(&mut world);
        assert_eq!(bursts(&world), 1, "finished, a puff of dust");
        update(&mut world);
        assert_eq!(bursts(&world), 1, "once");
        for _ in 0..(3 * HZ) {
            world.get_resource_mut::<SimClock>().unwrap().step += 1;
        }
        update(&mut world);
        assert_eq!(bursts(&world), 0, "gone once its particles are");
    }
}
