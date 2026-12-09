//! The nations' super units at work (design document, section 6): each its nation's alone and the
//! Sovereignty Age's, at most so many for each player, and what each does — the keshik healing on a
//! kill, the royal knight's friends striking harder, the siphon's flame burning a cone.

use gizmo::prelude::*;

use super::*;
use crate::data::{Age, Cost};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// The test duel, its raids off, the first player playing `nation`.
fn duel_as(nation: &str) -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut scenario = Scenario::test_duel();
    scenario.players[0].nation = nation.into();
    let mut world = World::new();
    setup(&mut world, data, &scenario).expect("the test duel sets up");
    world
}

fn data(world: &World) -> GameData {
    world.get_resource::<GameData>().unwrap().clone()
}

/// The first player in `age`, rich.
fn ready(world: &mut World, age: Age) {
    world.get_resource_mut::<Stocks>().unwrap().0.insert(
        ME,
        Stock::from_cost(Cost {
            food: 50_000,
            wood: 50_000,
            gold: 50_000,
        }),
    );
    world.get_resource_mut::<Ages>().unwrap().0.insert(ME, age);
}

/// A finished `kind` of the first player's on open ground in the middle of the map.
fn building(world: &mut World, kind: &str, x: f32) -> SimId {
    let def = data(world).buildings[kind].clone();
    building::spawn(world, &def, ME, Vec3::new(x, 0.0, 0.0))
        .expect("open ground")
        .0
}

fn put(world: &mut World, kind: &str, owner: PlayerId, x: f32, z: f32) -> (SimId, Entity) {
    let def = data(world).units[kind].clone();
    let id = unit::spawn(world, &def, owner, Vec3::new(x, 0.0, z));
    let e = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap();
    (id, e)
}

fn hp(world: &World, e: Entity) -> f32 {
    world.query::<&Health>().get(e).unwrap().hp
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..(seconds * HZ) {
        step(world);
    }
}

#[test]
fn each_super_unit_is_its_nations_alone_and_the_sovereignty_ages() {
    for (nation, at, unit) in [
        ("ottoman", "castle", "shahi_cannon"),
        ("mongol", "castle", "keshik"),
        ("byzantine", "siege_workshop", "greek_fire_siphon"),
        ("england", "castle", "royal_knight"),
    ] {
        let mut world = duel_as(nation);
        assert_eq!(
            data(&world).nations[nation].super_unit.as_deref(),
            Some(unit)
        );
        ready(&mut world, Age::Empire);
        let id = building(&mut world, at, 0.0);
        assert!(
            matches!(
                production::train(&mut world, ME, id, unit),
                Err(production::Refused::TooEarly)
            ),
            "{unit} waits for the Sovereignty Age"
        );
        ready(&mut world, Age::Sovereignty);
        assert!(
            production::train(&mut world, ME, id, unit).is_ok(),
            "the {at} trains the {nation} {unit}"
        );
        let other = if nation == "england" {
            "ottoman"
        } else {
            "england"
        };
        let mut world = duel_as(other);
        ready(&mut world, Age::Sovereignty);
        let id = building(&mut world, at, 0.0);
        assert!(
            matches!(
                production::train(&mut world, ME, id, unit),
                Err(production::Refused::DoesNotTrain)
            ),
            "not for the {other}"
        );
    }
}

#[test]
fn a_super_unit_stops_at_its_limit_counting_those_standing_and_in_training() {
    let mut world = duel_as("england");
    ready(&mut world, Age::Sovereignty);
    let castle = building(&mut world, "castle", 0.0);
    let second = building(&mut world, "castle", 30.0);
    put(&mut world, "royal_knight", ME, -20.0, 20.0);
    assert!(production::train(&mut world, ME, castle, "royal_knight").is_ok());
    assert!(
        production::train(&mut world, ME, second, "royal_knight").is_ok(),
        "one standing, two in training: three"
    );
    assert!(matches!(
        production::train(&mut world, ME, castle, "royal_knight"),
        Err(production::Refused::AtLimit(3))
    ));
    assert!(
        matches!(
            production::train(&mut world, ME, second, "royal_knight"),
            Err(production::Refused::AtLimit(3))
        ),
        "at any castle"
    );
    assert!(
        production::train(&mut world, ME, castle, "longbowman").is_ok(),
        "the unique unit has no limit"
    );
    // The other player's knights do not count against the first's.
    assert_eq!(production::fielded(&world, THEM, "royal_knight"), 0);
}

#[test]
fn a_keshik_heals_ten_for_every_kill() {
    let mut world = duel_as("mongol");
    let (_, keshik) = put(&mut world, "keshik", ME, 0.0, 0.0);
    let (victim, prey) = put(&mut world, "villager", THEM, 2.5, 0.0);
    world.query_mut::<&mut Health>().get_mut(keshik).unwrap().hp = 100.0;
    world.query_mut::<&mut Health>().get_mut(prey).unwrap().hp = 1.0;
    combat::order_attack(&mut world, keshik, victim);
    run(&mut world, 3);
    assert!(
        world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(victim)
            .is_none(),
        "the villager is dead"
    );
    assert_eq!(hp(&world, keshik), 110.0, "ten back for the kill");
    // Never past its full health.
    let (other, prey) = put(&mut world, "villager", THEM, -2.5, 0.0);
    world.query_mut::<&mut Health>().get_mut(prey).unwrap().hp = 1.0;
    let full = data(&world).units["keshik"].hp;
    world.query_mut::<&mut Health>().get_mut(keshik).unwrap().hp = full - 4.0;
    combat::order_attack(&mut world, keshik, other);
    run(&mut world, 3);
    assert_eq!(hp(&world, keshik), full);
}

#[test]
fn a_royal_knight_makes_its_friends_strike_a_tenth_harder() {
    let mut world = duel_as("england");
    let (_, knight) = put(&mut world, "royal_knight", ME, 0.0, 0.0);
    combat::set_stance(&mut world, knight, Stance::Passive);
    // A militia beside the knight and one far off, each striking a villager at its elbow.
    let (_, near) = put(&mut world, "militia", ME, 3.0, 0.0);
    let (near_target, near_victim) = put(&mut world, "villager", THEM, 4.0, 0.0);
    let (_, far) = put(&mut world, "militia", ME, 40.0, 0.0);
    let (far_target, far_victim) = put(&mut world, "villager", THEM, 41.0, 0.0);
    combat::order_attack(&mut world, near, near_target);
    combat::order_attack(&mut world, far, far_target);
    let full = data(&world).units["villager"].hp;
    // One blow each (the militia strikes every 2 s).
    run(&mut world, 1);
    let (helped, alone) = (
        full - hp(&world, near_victim),
        full - hp(&world, far_victim),
    );
    assert!(alone > 0.0, "the far militia struck");
    assert!(
        (helped - alone * 1.1).abs() < 1e-3,
        "{helped} beside the knight, {alone} alone"
    );
}

#[test]
fn a_siphons_flame_burns_the_crowd_before_it_and_not_beside_or_behind() {
    let mut world = duel_as("byzantine");
    let (_, siphon) = put(&mut world, "greek_fire_siphon", ME, 0.0, 0.0);
    let (target, aimed) = put(&mut world, "militia", THEM, 0.0, 4.0);
    let (_, crowd) = put(&mut world, "militia", THEM, 0.9, 4.6);
    let (_, beside) = put(&mut world, "militia", THEM, 4.0, 0.0);
    let (_, behind) = put(&mut world, "militia", THEM, 0.0, -3.0);
    for e in [aimed, crowd, beside, behind] {
        combat::set_stance(&mut world, e, Stance::Passive);
    }
    combat::order_attack(&mut world, siphon, target);
    run(&mut world, 1);
    let full = data(&world).units["militia"].hp;
    assert!(hp(&world, aimed) < full, "the target burns");
    assert!(
        hp(&world, crowd) < full,
        "so does the one behind it in the flame"
    );
    assert_eq!(hp(&world, beside), full, "not the one off to the side");
    assert_eq!(hp(&world, behind), full, "nor the one behind the siphon");
}

#[test]
fn a_castle_on_repeat_trains_its_owners_own_and_stops_at_the_limit() {
    let mut world = duel_as("england");
    ready(&mut world, Age::Sovereignty);
    let id = building(&mut world, "castle", 0.0);
    let castle = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap();
    production::set_repeat(&mut world, ME, id, true);
    step(&mut world);
    let queued = |world: &World| {
        world
            .query::<&production::ProductionQueue>()
            .get(castle)
            .unwrap()
            .items
            .clone()
    };
    assert_eq!(
        queued(&world).front(),
        Some(&production::Job::Unit("longbowman".into())),
        "England's own, not the castle's first, the janissary"
    );
    // Repeating knights with three standing queues none.
    for x in [-20.0, -24.0, -28.0] {
        put(&mut world, "royal_knight", ME, x, 20.0);
    }
    if let Some(mut q) = world
        .query_mut::<&mut production::ProductionQueue>()
        .get_mut(castle)
    {
        q.items.clear();
        q.last = Some("royal_knight".into());
    }
    run(&mut world, 2);
    assert!(queued(&world).is_empty(), "three knights already");
}
