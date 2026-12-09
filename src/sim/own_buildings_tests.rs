//! The nations' own buildings at work (design document, section 6): each its nation's alone; the
//! Mongols' war camp training what three buildings train; the Byzantine fort's three arrows and the
//! English motte's two from the first age; the külliye mending units out of combat.

use gizmo::prelude::*;

use super::*;
use crate::data::{Age, Cost};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// The test duel, its raids off, the first player playing `nation`, the second another.
fn duel_as(nation: &str) -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut scenario = Scenario::test_duel();
    scenario.players[0].nation = nation.into();
    scenario.players[1].nation = if nation == "england" {
        "mongol"
    } else {
        "england"
    }
    .into();
    let mut world = World::new();
    setup(&mut world, data, &scenario).expect("the test duel sets up");
    world
}

fn data(world: &World) -> GameData {
    world.get_resource::<GameData>().unwrap().clone()
}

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

/// A finished `kind` of the first player's, centred at (`x`, 0).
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

fn set_hp(world: &mut World, e: Entity, hp: f32) {
    world.query_mut::<&mut Health>().get_mut(e).unwrap().hp = hp;
}

fn run(world: &mut World, steps: u32) {
    for _ in 0..steps {
        step(world);
    }
}

#[test]
fn each_own_building_is_its_nations_alone() {
    for (nation, own, age) in [
        ("ottoman", "kulliye", Age::Empire),
        ("mongol", "ordu", Age::Kingdom),
        ("byzantine", "thema_fort", Age::Kingdom),
        ("england", "motte", Age::Tribal),
    ] {
        let world = duel_as(nation);
        assert_eq!(
            data(&world).nations[nation].unique_building.as_deref(),
            Some(own)
        );
        assert_eq!(
            nation::opens(&world, ME, own),
            Some(age),
            "{nation} builds the {own} from the {age:?} Age"
        );
        assert_eq!(
            nation::opens(&world, THEM, own),
            None,
            "the other player, of another nation, does not"
        );
    }
}

#[test]
fn the_war_camp_trains_what_the_barracks_range_and_stable_train() {
    let mut world = duel_as("mongol");
    ready(&mut world, Age::Kingdom);
    let camp = building(&mut world, "ordu", 0.0);
    let entity = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(camp)
        .unwrap();
    let d = data(&world);
    for at in ["barracks", "archery_range", "stable"] {
        for unit in d.buildings[at]
            .trains
            .iter()
            .filter(|u| d.units[*u].age <= Age::Kingdom)
        {
            assert!(
                production::train(&mut world, ME, camp, unit).is_ok(),
                "the camp trains the {at}'s {unit}"
            );
            if let Some(mut q) = world
                .query_mut::<&mut production::ProductionQueue>()
                .get_mut(entity)
            {
                q.items.clear();
            }
        }
    }
}

/// How many arrows `owner` has in flight.
fn arrows(world: &World, owner: PlayerId) -> usize {
    world
        .query::<&combat::SimProjectile>()
        .iter()
        .filter(|p| p.owner == owner)
        .count()
}

#[test]
fn the_thema_fort_looses_three_arrows_and_the_motte_two_from_the_first_age() {
    for (nation, fort, shots) in [("byzantine", "thema_fort", 3), ("england", "motte", 2)] {
        let mut world = duel_as(nation);
        building(&mut world, fort, 0.0);
        let (_, foe) = put(&mut world, "militia", THEM, 0.0, 7.0);
        combat::set_stance(&mut world, foe, Stance::Passive);
        run(&mut world, 1);
        assert_eq!(arrows(&world, ME), shots, "the {fort} looses {shots}");
    }
    assert_eq!(
        data(&duel_as("england")).buildings["motte"].age,
        Age::Tribal
    );
    let d = data(&duel_as("england"));
    assert_eq!(
        d.buildings["motte"].sight,
        d.buildings["watch_tower"].sight.map(|s| s + 4.0),
        "it sees 4 m further than a watch tower"
    );
}

#[test]
fn the_kulliye_mends_units_out_of_combat_nearby() {
    let mut world = duel_as("ottoman");
    building(&mut world, "kulliye", 0.0);
    let (_, resting) = put(&mut world, "militia", ME, 0.0, 10.0);
    let (_, far) = put(&mut world, "militia", ME, 0.0, 30.0);
    let (_, shot) = put(&mut world, "militia", ME, 10.0, 0.0);
    let (_, ram) = put(&mut world, "ram", ME, -10.0, 0.0);
    for e in [resting, far, shot] {
        set_hp(&mut world, e, 20.0);
    }
    set_hp(&mut world, ram, 100.0);
    // `shot` was hurt a moment ago: it is not out of combat for 5 s.
    combat::hurt(&mut world, shot, 1.0, SimId(u32::MAX));
    run(&mut world, HZ);
    assert!(
        (hp(&world, resting) - 22.0).abs() < 1e-3,
        "2 a second beside the külliye: {}",
        hp(&world, resting)
    );
    assert_eq!(hp(&world, far), 20.0, "not 30 m off");
    assert_eq!(hp(&world, shot), 19.0, "not one just hurt");
    assert_eq!(hp(&world, ram), 100.0, "nor a siege engine");
    run(&mut world, 5 * HZ);
    assert!(hp(&world, shot) > 19.0, "once out of combat, it mends too");
}
