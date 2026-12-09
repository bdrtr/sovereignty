//! The coast test map (design document, section 9's "Kıyı"): both starts on land, soldiers sent
//! out to sea going to the nearest shore and no farther, and the sea buildings (section 7) standing
//! on the shore, half on the water, and nowhere else.

use gizmo::ai::{NavAgent, Surface};
use gizmo::prelude::*;

use super::map::MapSpec;
use super::*;

fn coast() -> World {
    coast_with(|_| {})
}

/// The coast duel, its raids off, its data changed by `change` first.
fn coast_with(change: impl FnOnce(&mut GameData)) -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    change(&mut data);
    let mut world = World::new();
    setup(&mut world, data, &Scenario::coast_duel()).expect("the coast duel sets up");
    world
}

#[test]
fn everything_of_both_starts_stands_on_land() {
    let world = coast();
    let map = MapSpec::COAST;
    let index = world.get_resource::<SimIndex>().unwrap();
    let transforms = world.query::<&Transform>();
    let nodes = world.query::<&SimResource>();
    let mut count = 0;
    for (id, e) in index.iter() {
        let at = transforms.get(e).unwrap().position;
        // Fish lie on the water; everything else of the starts on land.
        let afloat = nodes.get(e).is_some_and(|n| n.afloat);
        assert_eq!(
            map.surface_at(at.x, at.z) != Surface::Land,
            afloat,
            "{id:?} at {at}"
        );
        count += 1;
    }
    assert!(count > 60, "two whole starts: {count}");
}

#[test]
fn soldiers_sent_out_to_sea_stop_at_the_nearest_shore() {
    let mut world = coast();
    let def = world.get_resource::<GameData>().unwrap().units["militia"].clone();
    let sea = MapSpec::COAST.sea.unwrap();
    let ids: Vec<SimId> = (0..4)
        .map(|i| {
            unit::spawn(
                &mut world,
                &def,
                PlayerId(0),
                Vec3::new(0.0, 0.0, i as f32 * 2.0),
            )
        })
        .collect();
    // 20 m out to sea from where the shore runs at z = 0 (its farthest point out, 38 m).
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: PlayerId(0),
            step: 0,
            kind: CommandKind::Move {
                units: ids.clone(),
                to: Vec2::new(58.0, 0.0),
            },
        });
    for _ in 0..(30 * HZ) {
        step(&mut world);
    }
    for id in ids {
        let e = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(id)
            .unwrap();
        let at = world.query::<&Transform>().get(e).unwrap().position;
        assert_eq!(
            MapSpec::COAST.surface_at(at.x, at.z),
            Surface::Land,
            "{id:?} on land"
        );
        assert!(
            sea.shore_at(at.z) - at.x < 4.0 && at.z.abs() < 6.0,
            "{id:?} at the shore nearest the point: {at}"
        );
        assert!(
            world.query::<&NavAgent>().get(e).unwrap().target.is_none(),
            "{id:?} arrived"
        );
    }
}

/// The first player rich, in `age`.
fn ready(world: &mut World, age: crate::data::Age) {
    let rich = crate::data::Cost {
        food: 50_000,
        wood: 50_000,
        gold: 50_000,
    };
    world
        .get_resource_mut::<Stocks>()
        .unwrap()
        .0
        .insert(PlayerId(0), Stock::from_cost(rich));
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(PlayerId(0), age);
}

#[test]
fn the_sea_buildings_stand_on_the_shore_and_nowhere_else() {
    let mut world = coast();
    ready(&mut world, crate::data::Age::Empire);
    let sea = MapSpec::COAST.sea.unwrap();
    // On the shore where it runs straightest out (38 m at z = 0, and so at z = ±70).
    let shore = |z: f32| Vec2::new(sea.shore_at(z), z);
    for (kind, z) in [
        ("harbour", 0.0),
        ("dockyard", 70.0),
        ("coastal_tower", -70.0),
    ] {
        let at = shore(z);
        assert_eq!(
            construction::place(&mut world, PlayerId(0), kind, Vec2::new(at.x - 30.0, z)).err(),
            Some(construction::Refused::Taken),
            "{kind} inland"
        );
        assert_eq!(
            construction::place(&mut world, PlayerId(0), kind, Vec2::new(at.x + 25.0, z)).err(),
            Some(construction::Refused::Taken),
            "{kind} out at sea"
        );
        let (_, e) = construction::place(&mut world, PlayerId(0), kind, at)
            .unwrap_or_else(|r| panic!("{kind} on the shore: {r:?}"));
        let centre = world.query::<&Transform>().get(e).unwrap().position;
        assert!(
            (centre.x - at.x).abs() <= 2.0,
            "{kind} straddles the shore: {centre}"
        );
    }
    // A house is not built on the water, even half on it.
    let at = shore(35.0);
    assert_eq!(
        construction::place(&mut world, PlayerId(0), "house", at).err(),
        Some(construction::Refused::Taken),
        "a house on the shore"
    );
    assert!(
        construction::place(
            &mut world,
            PlayerId(0),
            "house",
            Vec2::new(at.x - 6.0, 35.0)
        )
        .is_ok(),
        "a house just inland"
    );
}

#[test]
fn the_coastal_tower_strikes_ships_harder() {
    let mut world = coast();
    let data = world.get_resource::<GameData>().unwrap().clone();
    let attack = data.buildings["coastal_tower"].attack.clone().unwrap();
    let sea = MapSpec::COAST.sea.unwrap();
    let soldier = unit::spawn(
        &mut world,
        &data.units["militia"],
        PlayerId(1),
        Vec3::new(0.0, 0.0, 0.0),
    );
    let boat = unit::spawn(
        &mut world,
        &data.units["galley"],
        PlayerId(1),
        Vec3::new(sea.shore_at(0.0) + 5.0, 0.0, 0.0),
    );
    let index = world.get_resource::<SimIndex>().unwrap();
    let (soldier, boat) = (index.entity(soldier).unwrap(), index.entity(boat).unwrap());
    drop(index);
    let tags = modifiers::building_tags(&data.buildings["coastal_tower"]);
    assert_eq!(attack.range, 10.0);
    // Its 6 and the +4 less the galley's pierce armour 6, against the militiaman's armour.
    let armour = |e: Entity| {
        data.units[&world.query::<&SimUnit>().get(e).unwrap().kind]
            .armor
            .pierce
    };
    assert_eq!(
        combat::damage(&world, &attack, &tags, boat),
        (6.0 + 4.0 - armour(boat)).max(1.0)
    );
    assert_eq!(
        combat::damage(&world, &attack, &tags, soldier),
        (6.0 - armour(soldier)).max(1.0)
    );
}

#[test]
fn a_starting_fleet_lies_afloat_before_each_base_each_ship_on_its_water() {
    // Galleys and fishing boats sail the shallows (and the deep water), galleons only deep water.
    let world = coast_with(|d| {
        d.rules.start_ships = [
            vec!["galley".to_string(); 12],
            vec!["galleon".to_string(); 3],
            vec!["fishing_boat".to_string(); 3],
        ]
        .concat()
    });
    let (map, data) = (
        MapSpec::COAST,
        world.get_resource::<GameData>().unwrap().clone(),
    );
    let mut ships: Vec<(PlayerId, Vec3, crate::data::Draught)> = Vec::new();
    for (u, t) in world.query::<(&SimUnit, &Transform)>().iter() {
        if let Some(draught) = data.unit(&u.kind).and_then(|d| d.water) {
            ships.push((u.owner, t.position, draught));
        }
    }
    assert_eq!(ships.len(), 2 * 18);
    for &(owner, at, draught) in &ships {
        let surface = map.surface_at(at.x, at.z);
        let sails = match draught {
            crate::data::Draught::Shallow => matches!(surface, Surface::Shallow | Surface::Deep),
            crate::data::Draught::Deep => surface == Surface::Deep,
        };
        assert!(
            sails,
            "player {}'s {draught:?} ship at {at}, on {surface:?}",
            owner.0
        );
        let base = Scenario::coast_duel().players[owner.0 as usize].base;
        assert!((at.z - base.y).abs() < 24.0, "before its base: {at}");
    }
    for (i, a) in ships.iter().enumerate() {
        for b in &ships[i + 1..] {
            assert!(
                a.1.distance(b.1) >= scenario::FLEET_SPACING * 0.99,
                "{} and {} apart",
                a.1,
                b.1
            );
        }
    }
}

#[test]
fn a_map_without_a_sea_starts_no_fleet() {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    data.rules.start_ships = vec!["galley".to_string(); 4];
    let mut world = World::new();
    setup(&mut world, data.clone(), &Scenario::test_duel()).expect("the duel sets up");
    assert!(world
        .query::<&SimUnit>()
        .iter()
        .all(|u| data.unit(&u.kind).is_some_and(|d| d.water.is_none())));
}
