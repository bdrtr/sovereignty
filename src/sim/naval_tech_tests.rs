//! The seafaring technologies at work (design document, section 7's logistics and seafaring tree):
//! the harbour's Fishing Net, Compass and Merchant Fleet, the dockyard's Caulking, Long Oars and
//! Naval Gunnery, each changing what the ships it names do.

use gizmo::prelude::*;

use super::*;
use crate::data::{Stat, TechDef};

const ME: PlayerId = PlayerId(0);

fn coast() -> World {
    let mut data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::coast_duel()).expect("the coast duel sets up");
    world
}

fn data(world: &World) -> GameData {
    world.get_resource::<GameData>().unwrap().clone()
}

fn factor(world: &World, unit: &str, stat: Stat) -> f32 {
    let tags = modifiers::unit_tags(&data(world).units[unit]);
    world
        .get_resource::<Modifiers>()
        .unwrap()
        .factor(ME, &tags, stat)
}

fn shore() -> f32 {
    map::MapSpec::COAST.sea.unwrap().shore_at(0.0)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn the_harbour_and_the_dockyard_research_the_seafaring_tree() {
    let d = data(&coast());
    let at = |t: &str| -> &TechDef { &d.techs[t] };
    for t in ["fishing_net", "compass", "merchant_fleet"] {
        assert_eq!(at(t).building, "harbour", "{t}");
    }
    for t in ["caulking", "long_oars", "naval_gunnery"] {
        assert_eq!(at(t).building, "dockyard", "{t}");
    }
}

#[test]
fn fishing_net_compass_and_merchant_fleet() {
    let mut world = coast();
    tech::complete(&mut world, ME, "fishing_net");
    assert!(
        close(factor(&world, "fishing_boat", Stat::GatherRate), 1.15),
        "the fishing boat fishes 15% faster"
    );
    assert!(
        close(factor(&world, "galley", Stat::GatherRate), 1.0),
        "nothing else"
    );
    let ships: Vec<String> = data(&world)
        .units
        .values()
        .filter(|u| u.water.is_some())
        .map(|u| u.id.clone())
        .collect();
    tech::complete(&mut world, ME, "compass");
    for ship in &ships {
        let base = data(&world).units[ship].speed;
        assert!(
            close(modifiers::unit_speed(&world, ME, ship).unwrap(), base * 1.1),
            "compass: {ship} 10% faster"
        );
    }
    assert!(
        close(
            modifiers::unit_speed(&world, ME, "militia").unwrap(),
            data(&world).units["militia"].speed
        ),
        "a soldier no faster"
    );
    tech::complete(&mut world, ME, "merchant_fleet");
    assert!(
        close(factor(&world, "trade_ship", Stat::TradeGold), 1.2),
        "trade ships bring 20% more gold"
    );
    assert!(
        close(factor(&world, "caravan", Stat::TradeGold), 1.0),
        "caravans no more"
    );
}

#[test]
fn caulking_long_oars_and_naval_gunnery() {
    let mut world = coast();
    let d = data(&world);
    let galley = d.units["galley"].clone();
    let id = unit::spawn(&mut world, &galley, ME, Vec3::new(shore() + 5.0, 0.0, 0.0));
    let e = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap();
    tech::complete(&mut world, ME, "caulking");
    let h = *world.query::<&Health>().get(e).unwrap();
    assert!(
        close(h.max, galley.hp * 1.15),
        "caulking: 15% more, for a galley afloat already"
    );
    assert_eq!(h.hp, h.max, "a whole galley stays whole");

    tech::complete(&mut world, ME, "long_oars");
    for (ship, faster) in [
        ("galley", 1.15),
        ("fire_ship", 1.15),
        ("galleon", 1.0),
        ("transport", 1.0),
    ] {
        assert!(
            close(
                modifiers::unit_speed(&world, ME, ship).unwrap(),
                d.units[ship].speed * faster
            ),
            "long oars: {ship}"
        );
    }

    tech::complete(&mut world, ME, "naval_gunnery");
    for ship in ["galleon", "siege_ship"] {
        let was = d.units[ship].attack.clone().unwrap();
        let now = combat::attack_of(&world, ME, &d.units[ship]).unwrap();
        assert!(
            close(now.range, was.range + 1.0),
            "naval gunnery: {ship} 1 m further"
        );
        assert!(close(now.damage, was.damage * 1.15), "and 15% harder");
    }
    let galley_now = combat::attack_of(&world, ME, &galley).unwrap();
    assert_eq!(
        galley_now.range,
        galley.attack.unwrap().range,
        "not the galley"
    );
}
