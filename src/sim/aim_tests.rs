//! Shots that miss (design document, section 5, as the owner decided on 2026-12-03): a shot flies to
//! where its target stood and misses one that walked on; ballistics aims ahead of a moving target;
//! the thumb ring's archers' arrows follow their target and never miss.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::combat::Aim;
use super::*;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
    world
}

fn put(world: &mut World, kind: &str, owner: PlayerId, x: f32, z: f32) -> (SimId, Entity) {
    let def = world.get_resource::<GameData>().unwrap().units[kind].clone();
    let id = unit::spawn(world, &def, owner, Vec3::new(x, 0.0, z));
    let e = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap();
    combat::set_stance(world, e, Stance::Passive);
    (id, e)
}

fn hp(world: &World, e: Entity) -> f32 {
    world.query::<&Health>().get(e).unwrap().hp
}

fn at(world: &World, e: Entity) -> Vec3 {
    world.query::<&Transform>().get(e).unwrap().position
}

/// An enemy militiaman 14 m off — a shot's flight there is the time to walk a body's width — walking
/// across the line of fire (along x) for a second first when `walking`, else standing.
fn target(world: &mut World, walking: bool) -> (SimId, Entity) {
    let (id, e) = put(world, "militia", THEM, -6.0, 14.0);
    if walking {
        world
            .query_mut::<&mut NavAgent>()
            .get_mut(e)
            .unwrap()
            .set_target(Vec3::new(30.0, 0.0, 14.0));
        for _ in 0..HZ {
            step(world);
        }
    }
    (id, e)
}

/// Looses one shot of 10 from the origin at `target` aimed as `aim`, and lets it land.
fn shoot(world: &mut World, target: (SimId, Entity), aim: Aim, splash: Option<siege::Splash>) {
    let (shooter, _) = put(world, "archer", ME, 0.0, 0.0);
    let target_at = at(world, target.1);
    combat::loose(
        world,
        ME,
        shooter,
        Vec3::ZERO,
        target.0,
        target_at,
        10.0,
        25.0,
        splash,
        aim,
    );
    for _ in 0..HZ {
        step(world);
    }
}

#[test]
fn a_shot_strikes_a_target_standing_and_misses_one_that_walked_on() {
    let mut world = duel();
    let still = target(&mut world, false);
    let full = hp(&world, still.1);
    shoot(&mut world, still, Aim::WhereItStands, None);
    assert_eq!(hp(&world, still.1), full - 10.0, "standing: struck");

    let mut world = duel();
    let walker = target(&mut world, true);
    let full = hp(&world, walker.1);
    shoot(&mut world, walker, Aim::WhereItStands, None);
    assert_eq!(hp(&world, walker.1), full, "walked on: missed");
    assert!(
        world
            .query::<&combat::SimProjectile>()
            .iter()
            .next()
            .is_none(),
        "the shot fell and is gone"
    );
}

#[test]
fn ballistics_aims_ahead_and_a_locked_arrow_follows() {
    for aim in [Aim::Ahead, Aim::Locked] {
        let mut world = duel();
        let walker = target(&mut world, true);
        let full = hp(&world, walker.1);
        shoot(&mut world, walker, aim, None);
        assert_eq!(hp(&world, walker.1), full - 10.0, "{aim:?}: struck");
    }
}

#[test]
fn the_technologies_choose_the_aim() {
    let mut world = duel();
    let data = world.get_resource::<GameData>().unwrap().clone();
    let archer = modifiers::unit_tags(&data.units["archer"]);
    let militia = modifiers::unit_tags(&data.units["militia"]);
    let tower = modifiers::building_tags(&data.buildings["arrow_tower"]);
    assert_eq!(combat::aim_of(&world, ME, &archer), Aim::WhereItStands);
    tech::complete(&mut world, ME, "ballistics");
    for tags in [&archer, &militia, &tower] {
        assert_eq!(combat::aim_of(&world, ME, tags), Aim::Ahead, "{tags:?}");
    }
    assert_eq!(
        combat::aim_of(&world, THEM, &tower),
        Aim::WhereItStands,
        "the rival's towers as before"
    );
    tech::complete(&mut world, ME, "thumb_ring");
    assert_eq!(
        combat::aim_of(&world, ME, &archer),
        Aim::Locked,
        "the thumb ring's archers never miss"
    );
    assert_eq!(
        combat::aim_of(&world, ME, &tower),
        Aim::Ahead,
        "a tower is no archer"
    );
}

#[test]
fn an_archer_with_the_thumb_ring_strikes_a_walking_target() {
    // The whole way: an archer ordered to shoot a man walking past, with and without the ring.
    let shots = |ring: bool| {
        let mut world = duel();
        if ring {
            tech::complete(&mut world, ME, "thumb_ring");
        }
        let (_, archer) = put(&mut world, "archer", ME, 0.0, 0.0);
        let (id, walker) = put(&mut world, "militia", THEM, -5.0, 5.0);
        world
            .query_mut::<&mut NavAgent>()
            .get_mut(walker)
            .unwrap()
            .set_target(Vec3::new(60.0, 0.0, 5.0));
        combat::order_attack(&mut world, archer, id);
        let full = hp(&world, walker);
        for _ in 0..(4 * HZ) {
            step(&mut world);
        }
        full - hp(&world, walker)
    };
    let (missed, ringed) = (shots(false), shots(true));
    assert!(
        ringed > missed,
        "with the ring {ringed} hurt, without {missed}"
    );
}

#[test]
fn a_siege_shot_that_misses_still_strikes_round_where_it_falls() {
    let mut world = duel();
    let walker = target(&mut world, true);
    // Someone standing just behind the walker, on the way it came: where the shot falls.
    let x = at(&world, walker.1).x;
    let (_, bystander) = put(&mut world, "militia", THEM, x - 0.3, 14.0);
    let (full, standing) = (hp(&world, walker.1), hp(&world, bystander));
    let attack = world.get_resource::<GameData>().unwrap().units["mangonel"]
        .attack
        .clone()
        .unwrap();
    let splash = siege::Splash {
        radius: 0.5,
        attack,
        by: vec!["siege".into()],
    };
    shoot(&mut world, walker, Aim::WhereItStands, Some(splash));
    assert_eq!(hp(&world, walker.1), full, "the target walked out of it");
    assert!(
        hp(&world, bystander) < standing,
        "the one standing there was struck"
    );
}
