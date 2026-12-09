//! Fire across the shore (design document, section 7: "archers and towers can shoot ships; ships
//! shoot units and buildings on the shore as far as they reach"): what shoots strikes across the
//! water's edge, a blow does not; a shooter lets a target across the shore go once it is out of
//! sight rather than wait for it at the water's edge.

use gizmo::ai::Surface;
use gizmo::prelude::*;

use super::map::MapSpec;
use super::*;
use crate::data::{Age, Cost};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// The coast duel, its raids off, the first player rich and in the last age.
fn coast() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::coast_duel()).expect("the coast duel sets up");
    let rich = Cost {
        food: 50_000,
        wood: 50_000,
        gold: 50_000,
    };
    world
        .get_resource_mut::<Stocks>()
        .unwrap()
        .0
        .insert(ME, Stock::from_cost(rich));
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Sovereignty);
    world
}

fn shore(z: f32) -> f32 {
    MapSpec::COAST.sea.unwrap().shore_at(z)
}

fn put(world: &mut World, kind: &str, owner: PlayerId, x: f32, z: f32) -> (SimId, Entity) {
    let def = world.get_resource::<GameData>().unwrap().units[kind].clone();
    let id = unit::spawn(world, &def, owner, Vec3::new(x, 0.0, z));
    (
        id,
        world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(id)
            .unwrap(),
    )
}

fn order(world: &mut World, player: PlayerId, kind: CommandKind) {
    let step = world.get_resource::<SimClock>().unwrap().step;
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command { player, step, kind });
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * HZ {
        step(world);
    }
}

fn hp(world: &World, e: Entity) -> f32 {
    world.query::<&Health>().get(e).map_or(0.0, |h| h.hp)
}

fn full(world: &World, e: Entity) -> f32 {
    world.query::<&Health>().get(e).unwrap().max
}

fn on_land(world: &World, e: Entity) -> bool {
    let p = world.query::<&Transform>().get(e).unwrap().position;
    MapSpec::COAST.surface_at(p.x, p.z) == Surface::Land
}

#[test]
fn an_archer_on_the_shore_shoots_a_ship_and_a_swordsman_cannot() {
    let mut world = coast();
    let (_, archer) = put(&mut world, "archer", ME, shore(0.0) - 2.0, 0.0);
    let (_, shot) = put(&mut world, "galley", THEM, shore(0.0) + 5.0, 0.0);
    let (_, swordsman) = put(&mut world, "swordsman", ME, shore(30.0) - 2.0, 30.0);
    let (_, spared) = put(&mut world, "galley", THEM, shore(30.0) + 4.0, 30.0);
    for e in [shot, spared] {
        combat::set_stance(&mut world, e, combat::Stance::Passive);
    }
    run(&mut world, 10);
    assert!(
        hp(&world, shot) < full(&world, shot),
        "the archer shot the galley: {}",
        hp(&world, shot)
    );
    assert_eq!(
        hp(&world, spared),
        full(&world, spared),
        "a sword does not reach a ship"
    );
    assert!(
        on_land(&world, archer) && on_land(&world, swordsman),
        "neither waded in"
    );
}

#[test]
fn a_ship_shoots_soldiers_and_buildings_on_the_shore() {
    // A soldier on the shore.
    let mut world = coast();
    let (_, galley) = put(&mut world, "galley", ME, shore(0.0) + 4.0, 0.0);
    let (_, soldier) = put(&mut world, "militia", THEM, shore(0.0) - 1.5, 0.0);
    run(&mut world, 10);
    assert!(
        hp(&world, soldier) < full(&world, soldier),
        "the galley shot the soldier: {}",
        hp(&world, soldier)
    );
    assert_eq!(
        hp(&world, galley),
        full(&world, galley),
        "who could not strike back"
    );
    assert!(on_land(&world, soldier), "nor wade after it");

    // A house, with no soldier about: an aggressive ship that shoots takes up buildings within its
    // reach.
    let mut world = coast();
    let def = world.get_resource::<GameData>().unwrap().buildings["house"].clone();
    let (house, _) = building::spawn(
        &mut world,
        &def,
        THEM,
        Vec3::new(shore(-20.0) - 4.0, 0.0, -20.0),
    )
    .expect("a house on the shore");
    let house = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(house)
        .unwrap();
    let (_, galley) = put(&mut world, "galley", ME, shore(-20.0) + 3.0, -20.0);
    combat::set_stance(&mut world, galley, combat::Stance::Aggressive);
    run(&mut world, 10);
    assert!(
        hp(&world, house) < def.hp,
        "the galley shot the house: {}",
        hp(&world, house)
    );
}

#[test]
fn a_fire_ship_ordered_at_the_shore_lets_it_be() {
    let mut world = coast();
    let (fire_ship, fire) = put(&mut world, "fire_ship", ME, shore(0.0) + 3.0, 0.0);
    let (soldier_id, soldier) = put(&mut world, "militia", THEM, shore(0.0) - 1.0, 0.0);
    combat::set_stance(&mut world, soldier, combat::Stance::Passive);
    order(
        &mut world,
        ME,
        CommandKind::Attack {
            units: vec![fire_ship],
            target: soldier_id,
        },
    );
    run(&mut world, 5);
    assert_eq!(
        hp(&world, soldier),
        full(&world, soldier),
        "its flame does not reach the shore"
    );
    assert_eq!(
        world.query::<&combat::Combat>().get(fire).unwrap().target,
        None,
        "and it gave the order up"
    );
}

#[test]
fn an_archer_lets_a_ship_gone_out_to_sea_go() {
    let mut world = coast();
    let (_, archer) = put(&mut world, "archer", ME, shore(0.0) - 2.0, 0.0);
    let (galley, galley_e) = put(&mut world, "galley", THEM, shore(0.0) + 5.0, 0.0);
    combat::set_stance(&mut world, galley_e, combat::Stance::Passive);
    run(&mut world, 3);
    assert_eq!(
        world.query::<&combat::Combat>().get(archer).unwrap().target,
        Some(galley),
        "it took the galley up"
    );
    let out = MapSpec::COAST.sea.unwrap().deep_at(0.0) + 15.0;
    order(
        &mut world,
        THEM,
        CommandKind::Move {
            units: vec![galley],
            to: Vec2::new(out, 0.0),
        },
    );
    run(&mut world, 20);
    assert_eq!(
        world.query::<&combat::Combat>().get(archer).unwrap().target,
        None,
        "and let it go out of sight"
    );
}
