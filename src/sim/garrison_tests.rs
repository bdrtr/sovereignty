//! Sheltering at work (design document, section 4): the town center's ten villagers, the castle's
//! twenty units, and what comes out when it falls.

use gizmo::prelude::*;

use super::garrison::Garrison;
use super::*;

const ME: PlayerId = PlayerId(0);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
    world
}

fn data(world: &World) -> GameData {
    world.get_resource::<GameData>().unwrap().clone()
}

fn town_center(world: &World) -> (SimId, Entity) {
    let index = world.get_resource::<SimIndex>().unwrap();
    let buildings = world.query::<&SimBuilding>();
    let found = index
        .iter()
        .find(|(_, e)| {
            buildings
                .get(*e)
                .is_some_and(|b| b.owner == ME && b.kind == "town_center")
        })
        .unwrap();
    found
}

/// `n` new `kind` units of the player's, in a row `metres` from their base toward the centre.
fn spawn_row(world: &mut World, kind: &str, n: usize, metres: f32) -> Vec<SimId> {
    let def = data(world).units[kind].clone();
    let base = Scenario::test_duel().players[0].base;
    let ahead = base + Scenario::facing(base) * metres;
    let across = Vec2::new(-Scenario::facing(base).y, Scenario::facing(base).x);
    (0..n)
        .map(|k| {
            let at = ahead + across * (k as f32 - n as f32 / 2.0) * 1.2;
            unit::spawn(world, &def, ME, Vec3::new(at.x, 0.0, at.y))
        })
        .collect()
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

/// Who is inside `building`, by id (they are kept in the order they arrived).
fn inside(world: &World, building: Entity) -> Vec<SimId> {
    let mut ids: Vec<SimId> = world
        .query::<&Garrison>()
        .get(building)
        .map_or(Vec::new(), |g| g.0.iter().map(|s| s.id).collect());
    ids.sort();
    ids
}

fn on_map(world: &World, id: SimId) -> bool {
    world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .is_some()
}

#[test]
fn villagers_shelter_in_the_town_center_and_come_out_as_themselves() {
    let mut world = duel();
    let (tc, tc_entity) = town_center(&world);
    let villagers = spawn_row(&mut world, "villager", 3, 14.0);
    let hurt = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(villagers[0])
        .unwrap();
    world.query_mut::<&mut Health>().get_mut(hurt).unwrap().hp = 7.0;
    let pop = population(&world, ME).used;
    order(
        &mut world,
        CommandKind::Garrison {
            units: villagers.clone(),
            building: tc,
        },
    );
    run(&mut world, 15);
    assert_eq!(inside(&world, tc_entity), villagers, "all three inside");
    assert!(villagers.iter().all(|&v| !on_map(&world, v)), "off the map");
    assert_eq!(population(&world, ME).used, pop, "still the player's");

    order(&mut world, CommandKind::Ungarrison { building: tc });
    step(&mut world);
    assert!(inside(&world, tc_entity).is_empty());
    assert!(
        villagers.iter().all(|&v| on_map(&world, v)),
        "out under the same ids"
    );
    let back = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(villagers[0])
        .unwrap();
    assert_eq!(
        world.query::<&Health>().get(back).unwrap().hp,
        7.0,
        "as hurt as it went in"
    );
    assert_eq!(population(&world, ME).used, pop);
}

#[test]
fn a_town_center_takes_villagers_alone_and_ten_at_most() {
    let mut world = duel();
    let (tc, tc_entity) = town_center(&world);
    let capacity = data(&world).buildings["town_center"]
        .shelter
        .as_ref()
        .unwrap()
        .capacity as usize;
    let villagers = spawn_row(&mut world, "villager", capacity + 2, 14.0);
    let militia = spawn_row(&mut world, "militia", 1, 18.0);
    let mut all = villagers.clone();
    all.extend(&militia);
    order(
        &mut world,
        CommandKind::Garrison {
            units: all,
            building: tc,
        },
    );
    run(&mut world, 20);
    assert_eq!(inside(&world, tc_entity).len(), capacity, "full");
    assert_eq!(
        villagers.iter().filter(|&&v| on_map(&world, v)).count(),
        2,
        "two left outside"
    );
    assert!(
        on_map(&world, militia[0]),
        "the town center takes no soldier"
    );
}

#[test]
fn a_fallen_castle_lets_its_garrison_out() {
    let mut world = duel();
    let d = data(&world);
    let base = Scenario::test_duel().players[0].base;
    let ahead = base + Scenario::facing(base) * 40.0;
    let (castle, castle_entity) = building::spawn(
        &mut world,
        &d.buildings["castle"],
        ME,
        Vec3::new(ahead.x, 0.0, ahead.y),
    )
    .expect("open ground");
    let soldiers = spawn_row(&mut world, "spearman", 4, 28.0);
    order(
        &mut world,
        CommandKind::Garrison {
            units: soldiers.clone(),
            building: castle,
        },
    );
    run(&mut world, 15);
    assert_eq!(inside(&world, castle_entity), soldiers);
    world
        .query_mut::<&mut Health>()
        .get_mut(castle_entity)
        .unwrap()
        .hp = 0.0;
    step(&mut world);
    assert!(!on_map(&world, castle), "the castle fell");
    assert!(
        soldiers.iter().all(|&s| on_map(&world, s)),
        "its garrison came out into the rubble"
    );
}

#[test]
fn another_order_on_the_way_keeps_a_unit_outside() {
    let mut world = duel();
    let (tc, tc_entity) = town_center(&world);
    let villagers = spawn_row(&mut world, "villager", 1, 20.0);
    order(
        &mut world,
        CommandKind::Garrison {
            units: villagers.clone(),
            building: tc,
        },
    );
    step(&mut world);
    order(
        &mut world,
        CommandKind::Stop {
            units: villagers.clone(),
        },
    );
    run(&mut world, 10);
    assert!(inside(&world, tc_entity).is_empty());
    assert!(on_map(&world, villagers[0]));
}
