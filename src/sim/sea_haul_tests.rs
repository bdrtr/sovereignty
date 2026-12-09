//! Naval logistics (design document, section 2): a transport given a route shuttles up to 200 of
//! what a store on the shore holds to another, from the water; it hauls goods or carries units,
//! never both, and loads and unloads only at stores on the shore.

use gizmo::prelude::*;

use super::depot::Store;
use super::garrison::Garrison;
use super::map::MapSpec;
use super::*;
use crate::data::Resource;

const ME: PlayerId = PlayerId(0);

fn coast() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::coast_duel()).expect("the coast duel sets up");
    world
}

fn shore(z: f32) -> f32 {
    MapSpec::COAST.sea.unwrap().shore_at(z)
}

fn entity(world: &World, id: SimId) -> Entity {
    world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap()
}

/// A finished `kind` of the first player's at (`x`, `z`).
fn building(world: &mut World, kind: &str, x: f32, z: f32) -> (SimId, Entity) {
    let def = world.get_resource::<GameData>().unwrap().buildings[kind].clone();
    let id = building::spawn(world, &def, ME, Vec3::new(x, 0.0, z))
        .unwrap_or_else(|b| panic!("{kind}: {b:?}"))
        .0;
    (id, entity(world, id))
}

fn put(world: &mut World, kind: &str, x: f32, z: f32) -> (SimId, Entity) {
    let def = world.get_resource::<GameData>().unwrap().units[kind].clone();
    let id = unit::spawn(world, &def, ME, Vec3::new(x, 0.0, z));
    (id, entity(world, id))
}

fn order(world: &mut World, kind: CommandKind) {
    let step = world.get_resource::<SimClock>().unwrap().step;
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: ME,
            step,
            kind,
        });
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * HZ {
        step(world);
    }
}

fn held(world: &World, store: Entity) -> u64 {
    world.query::<&Store>().get(store).map_or(0, Store::total)
}

fn on_board(world: &World, ship: Entity) -> u64 {
    world
        .query::<&Hauler>()
        .get(ship)
        .unwrap()
        .load
        .map_or(0, |(_, n)| n / economy::MICRO)
}

#[test]
fn a_transport_hauls_two_hundred_a_trip_between_two_harbours() {
    let mut world = coast();
    // Where the shore runs straightest, 70 m apart, both far from the town center: local stores.
    let (a, a_e) = building(&mut world, "harbour", shore(0.0), 0.0);
    let (b, b_e) = building(&mut world, "harbour", shore(70.0), 70.0);
    for _ in 0..4 {
        assert!(depot::deliver(
            &mut world,
            ME,
            a_e,
            Resource::Gold,
            100 * economy::MICRO
        ));
    }
    let (ship, ship_e) = put(&mut world, "transport", shore(0.0) + 7.0, 0.0);
    order(
        &mut world,
        CommandKind::Haul {
            units: vec![ship],
            from: a,
            to: Some(b),
        },
    );
    run(&mut world, 60);
    let delivered = held(&world, b_e);
    assert!(
        delivered >= 200 && delivered.is_multiple_of(200),
        "whole loads of 200: {delivered}"
    );
    assert_eq!(
        held(&world, a_e) + on_board(&world, ship_e) + delivered,
        400,
        "what left one harbour reached the other, or is on its way"
    );
}

#[test]
fn a_transport_loads_only_at_a_store_on_the_shore() {
    let mut world = coast();
    let (harbour, _) = building(&mut world, "harbour", shore(0.0), 0.0);
    let (granary, _) = building(&mut world, "granary", shore(0.0) - 16.0, 0.0);
    let (_, ship_e) = put(&mut world, "transport", shore(0.0) + 7.0, 0.0);
    let ship = world.query::<&SimUnit>().get(ship_e).unwrap().id;
    order(
        &mut world,
        CommandKind::Haul {
            units: vec![ship],
            from: granary,
            to: None,
        },
    );
    run(&mut world, 1);
    assert_eq!(
        world.query::<&Hauler>().get(ship_e).unwrap().from,
        None,
        "not from a granary inland"
    );
    order(
        &mut world,
        CommandKind::Haul {
            units: vec![ship],
            from: harbour,
            to: Some(granary),
        },
    );
    run(&mut world, 1);
    let h = *world.query::<&Hauler>().get(ship_e).unwrap();
    assert_eq!(
        (h.from, h.to),
        (Some(harbour), None),
        "from the harbour, and not to the granary"
    );
}

#[test]
fn a_transport_carries_goods_or_units_never_both() {
    let mut world = coast();
    let (harbour, _) = building(&mut world, "harbour", shore(0.0), 0.0);
    let (ship, ship_e) = put(&mut world, "transport", shore(0.0) + 7.0, 6.0);
    let (soldier, soldier_e) = put(&mut world, "militia", shore(6.0) - 3.0, 6.0);
    // On a route: the soldier is not taken aboard.
    order(
        &mut world,
        CommandKind::Haul {
            units: vec![ship],
            from: harbour,
            to: None,
        },
    );
    run(&mut world, 1);
    order(
        &mut world,
        CommandKind::Board {
            units: vec![soldier],
            transport: ship,
        },
    );
    run(&mut world, 10);
    assert!(
        world
            .query::<&Garrison>()
            .get(ship_e)
            .is_none_or(|g| g.0.is_empty()),
        "no units with a route"
    );
    assert!(world.live(soldier_e).is_some(), "the soldier stayed ashore");
    // Stopped, it takes him; and with him aboard it takes no route.
    order(&mut world, CommandKind::Stop { units: vec![ship] });
    run(&mut world, 1);
    order(
        &mut world,
        CommandKind::Board {
            units: vec![soldier],
            transport: ship,
        },
    );
    run(&mut world, 10);
    assert_eq!(
        world.query::<&Garrison>().get(ship_e).map(|g| g.0.len()),
        Some(1),
        "aboard once the route is given up"
    );
    order(
        &mut world,
        CommandKind::Haul {
            units: vec![ship],
            from: harbour,
            to: None,
        },
    );
    run(&mut world, 1);
    assert_eq!(
        world.query::<&Hauler>().get(ship_e).unwrap().from,
        None,
        "no route with a unit aboard"
    );
}
