//! Supply (design document, section 2, "İkmal").

use gizmo::prelude::*;

use super::region::Regions;
use super::supply::{attack_factor, cut_off, OutOfSupply};
use super::*;

const ME: PlayerId = PlayerId(0);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
    world
}

fn put(world: &mut World, kind: &str, at: Vec2) -> Entity {
    let def = world.get_resource::<GameData>().unwrap().units[kind].clone();
    let id = unit::spawn(world, &def, ME, Vec3::new(at.x, 0.0, at.y));
    world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap()
}

fn seconds(world: &mut World, s: u32) {
    for _ in 0..s * HZ {
        step(world);
    }
}

/// A neutral place far from both bases: the west corner's region, away from its flag point.
fn neutral_ground(world: &World) -> Vec2 {
    let regions = world.get_resource::<Regions>().unwrap();
    let r = regions
        .list
        .iter()
        .find(|r| r.owner.is_none() && r.centre.x < -40.0 && r.centre.y < -40.0)
        .unwrap();
    r.centre + Vec2::new(0.0, 14.0)
}

#[test]
fn an_army_ninety_seconds_out_of_supply_strikes_a_tenth_weaker() {
    let mut world = duel();
    let at = neutral_ground(&world);
    let militia = put(&mut world, "militia", at);
    seconds(&mut world, 89);
    assert!(
        world.query::<&OutOfSupply>().get(militia).is_some(),
        "marked out of supply"
    );
    assert!(!cut_off(&world, militia), "not yet");
    seconds(&mut world, 2);
    assert!(cut_off(&world, militia));
    assert!((attack_factor(&world, militia) - 0.9).abs() < 1e-6);
}

#[test]
fn at_home_or_in_a_linked_region_it_is_in_supply_and_villagers_are_no_army() {
    let mut world = duel();
    let home = {
        let regions = world.get_resource::<Regions>().unwrap();
        regions
            .list
            .iter()
            .find(|r| r.owner == Some(ME))
            .unwrap()
            .centre
            + Vec2::new(12.0, -12.0)
    };
    let at_home = put(&mut world, "militia", home);
    let away = neutral_ground(&world);
    let villager = put(&mut world, "villager", away);
    seconds(&mut world, 2);
    assert!(
        world.query::<&OutOfSupply>().get(at_home).is_none(),
        "the town center's region"
    );
    assert!(
        world.query::<&OutOfSupply>().get(villager).is_none(),
        "a villager is no army"
    );
}

#[test]
fn back_in_supply_it_strikes_as_before_and_out_again_the_wait_starts_over() {
    let mut world = duel();
    let at = neutral_ground(&world);
    let militia = put(&mut world, "militia", at);
    seconds(&mut world, 91);
    assert!(cut_off(&world, militia));
    // Its region taken: in supply while it holds it, as long as it is linked — it is not (no
    // road): still out.
    let id = world.get_resource::<Regions>().unwrap().at(at).unwrap();
    {
        let mut regions = world.get_resource_mut::<Regions>().unwrap();
        let r = regions.list.iter_mut().find(|r| r.id == id).unwrap();
        (r.owner, r.claim, r.amount) = (Some(ME), Some(ME), 1.0);
    }
    step(&mut world);
    assert!(cut_off(&world, militia), "held but not linked");
    // Walked home.
    let home = world
        .get_resource::<Regions>()
        .unwrap()
        .list
        .iter()
        .find(|r| r.home && r.owner == Some(ME))
        .unwrap()
        .centre
        + Vec2::new(12.0, -12.0);
    world
        .query_mut::<&mut Transform>()
        .get_mut(militia)
        .unwrap()
        .position = Vec3::new(home.x, 0.0, home.y);
    step(&mut world);
    assert!(!cut_off(&world, militia));
    assert_eq!(attack_factor(&world, militia), 1.0);
}

#[test]
fn no_building_heals_a_unit_cut_off_but_a_healer_does() {
    // The Ottomans' külliye heals the units of its owner's near it (section 6).
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(
        &mut world,
        data,
        &Scenario::test_duel().with_nations(&["ottoman".into(), "ottoman".into()]),
    )
    .expect("the duel sets up");
    let at = neutral_ground(&world);
    let kulliye = world.get_resource::<GameData>().unwrap().buildings["kulliye"].clone();
    building::spawn(&mut world, &kulliye, ME, Vec3::new(at.x + 8.0, 0.0, at.y))
        .expect("open ground");
    let militia = put(&mut world, "militia", at);
    // Out of supply but not cut off yet: the külliye heals it.
    seconds(&mut world, 10);
    world
        .query_mut::<&mut Health>()
        .get_mut(militia)
        .unwrap()
        .hp -= 10.0;
    let hurt = world.query::<&Health>().get(militia).unwrap().hp;
    seconds(&mut world, 3);
    assert!(
        world.query::<&Health>().get(militia).unwrap().hp > hurt,
        "healed before it is cut off"
    );
    seconds(&mut world, 81);
    assert!(cut_off(&world, militia));
    world
        .query_mut::<&mut Health>()
        .get_mut(militia)
        .unwrap()
        .hp -= 10.0;
    let hurt = world.query::<&Health>().get(militia).unwrap().hp;
    seconds(&mut world, 3);
    assert_eq!(
        world.query::<&Health>().get(militia).unwrap().hp,
        hurt,
        "the külliye does not heal it"
    );
    let priest = world
        .get_resource::<GameData>()
        .unwrap()
        .units
        .values()
        .find(|u| u.heal.is_some())
        .unwrap()
        .id
        .clone();
    put(&mut world, &priest, at + Vec2::new(1.5, 0.0));
    seconds(&mut world, 3);
    assert!(
        world.query::<&Health>().get(militia).unwrap().hp > hurt,
        "a healer still heals it"
    );
}
