//! The Industrial Age's units (design document, section 5, "Sanayi Çağı birlikleri").

use gizmo::prelude::*;

use super::*;
use crate::data::{Age, Cost};

const ME: PlayerId = PlayerId(0);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
    world.get_resource_mut::<Stocks>().unwrap().0.insert(
        ME,
        Stock::from_cost(Cost {
            food: 5000,
            wood: 5000,
            gold: 5000,
        }),
    );
    world
}

/// A finished building of `ME`'s of `kind`, on open ground round its town center.
fn building_of(world: &mut World, kind: &str) -> SimId {
    let def = world.get_resource::<GameData>().unwrap().buildings[kind].clone();
    let base = Scenario::test_duel().players[0].base;
    (0..48)
        .find_map(|k| {
            let (distance, turn) = (
                18.0 + 4.0 * (k / 12) as f32,
                k as f32 * std::f32::consts::TAU / 12.0,
            );
            building::spawn(
                world,
                &def,
                ME,
                Vec3::new(
                    base.x + turn.cos() * distance,
                    0.0,
                    base.y + turn.sin() * distance,
                ),
            )
            .ok()
        })
        .unwrap_or_else(|| panic!("no open ground for a {kind}"))
        .0
}

#[test]
fn each_trains_at_its_building_from_the_industrial_age_and_not_before() {
    let mut world = duel();
    world
        .get_resource_mut::<age::Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Sovereignty);
    let at: Vec<(SimId, &str)> = [
        ("barracks", "rifleman"),
        ("stable", "dragoon"),
        ("foundry", "field_gun"),
    ]
    .into_iter()
    .map(|(b, u)| (building_of(&mut world, b), u))
    .collect();
    for (building, unit) in &at {
        assert_eq!(
            production::train(&mut world, ME, *building, unit),
            Err(production::Refused::TooEarly),
            "{unit} before its age"
        );
    }
    world
        .get_resource_mut::<age::Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Industrial);
    for (building, unit) in &at {
        assert_eq!(
            production::train(&mut world, ME, *building, unit),
            Ok(()),
            "{unit} in the Industrial Age"
        );
    }
    let data = world.get_resource::<GameData>().unwrap().clone();
    assert!(
        data.buildings["dockyard"]
            .trains
            .iter()
            .any(|u| u == "steam_frigate"),
        "the frigate at the dockyard"
    );
    assert!(
        ["rifleman", "dragoon"]
            .iter()
            .all(|u| data.buildings["ordu"].trains.iter().any(|t| t == u)),
        "and the Mongols' war camp trains what the barracks and stable do"
    );
}

#[test]
fn the_dragoon_hunts_field_guns_and_the_field_gun_strikes_round_where_it_lands() {
    let world = duel();
    let data = world.get_resource::<GameData>().unwrap().clone();
    let (dragoon, gun) = (&data.units["dragoon"], &data.units["field_gun"]);
    let shot = dragoon.attack.as_ref().unwrap();
    let bonus: f32 = shot
        .bonuses
        .iter()
        .filter(|b| gun.tags.contains(&b.against))
        .map(|b| b.amount)
        .sum();
    assert_eq!(bonus, 20.0, "+20 against the field gun (section 5)");
    assert!(
        gun.attack.as_ref().unwrap().area.is_some(),
        "its shot bursts (alan)"
    );
    assert!(
        gun.tags.iter().any(|t| t == "siege"),
        "a siege gun: the star fort's earthworks stand up to it"
    );
    assert_eq!(
        data.units["steam_frigate"].water,
        Some(crate::data::Draught::Deep)
    );
}
