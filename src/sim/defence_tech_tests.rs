//! The defence technologies at work (design document, section 7): the watch lantern, architecture,
//! murder holes, hot oil, chemistry, healing mastery and fortified bastions.

use gizmo::prelude::*;

use super::*;
use crate::data::Age;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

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

fn put(world: &mut World, kind: &str, owner: PlayerId, x: f32, z: f32) -> Entity {
    let def = data(world).units[kind].clone();
    let id = unit::spawn(world, &def, owner, Vec3::new(x, 0.0, z));
    world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap()
}

fn building(world: &mut World, kind: &str, owner: PlayerId, x: f32) -> (SimId, Entity) {
    let def = data(world).buildings[kind].clone();
    building::spawn(world, &def, owner, Vec3::new(x, 0.0, 0.0)).expect("open ground")
}

fn hp(world: &World, e: Entity) -> f32 {
    world.query::<&Health>().get(e).unwrap().hp
}

#[test]
fn the_watch_lantern_lets_the_town_center_and_towers_see_farther() {
    let mut world = duel();
    let d = data(&world);
    tech::complete(&mut world, ME, "watch_lantern");
    for kind in ["town_center", "arrow_tower", "watch_tower"] {
        assert_eq!(
            modifiers::sight(&world, ME, kind),
            d.buildings[kind].sight.map(|s| s + 3.0),
            "{kind}"
        );
    }
    assert_eq!(
        modifiers::sight(&world, ME, "barracks"),
        d.buildings["barracks"].sight,
        "not the barracks"
    );
    assert_eq!(
        modifiers::sight(&world, THEM, "town_center"),
        d.buildings["town_center"].sight,
        "nor the rival's"
    );
}

#[test]
fn architecture_makes_buildings_sturdier_and_quicker_to_raise() {
    let mut world = duel();
    let d = data(&world);
    let (_, house) = building(&mut world, "house", ME, 20.0);
    tech::complete(&mut world, ME, "architecture");
    assert!(
        (world.query::<&Health>().get(house).unwrap().max - d.buildings["house"].hp * 1.1).abs()
            < 1e-3,
        "a house standing already"
    );
    assert_eq!(
        modifiers::max_hp(&world, ME, "militia"),
        Some(d.units["militia"].hp),
        "not units"
    );
    // One villager at a foundation: 20% more work a step.
    let site = |world: &mut World, owner: PlayerId, x: f32| {
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            owner,
            Stock::from_cost(crate::data::Cost {
                food: 0,
                wood: 5000,
                gold: 0,
            }),
        );
        let (id, e) = construction::place(world, owner, "house", Vec2::new(x, 30.0)).unwrap();
        let v = put(world, "villager", owner, x, 32.5);
        construction::assign(world, v, id);
        e
    };
    let mine = site(&mut world, ME, 0.0);
    let theirs = site(&mut world, THEM, 20.0);
    for _ in 0..(10 * HZ) {
        step(&mut world);
    }
    let done = |w: &World, e| {
        w.query::<&Construction>()
            .get(e)
            .map_or(1.0, |c| c.progress())
    };
    let ratio = done(&world, mine) / done(&world, theirs);
    assert!((ratio - 1.2).abs() < 0.05, "{ratio}");
}

#[test]
fn murder_holes_add_an_arrow_and_chemistry_a_point_of_pierce() {
    let mut world = duel();
    let d = data(&world);
    building(&mut world, "arrow_tower", ME, 0.0);
    let foe = put(&mut world, "militia", THEM, 0.0, 5.0);
    combat::set_stance(&mut world, foe, Stance::Passive);
    tech::complete(&mut world, ME, "murder_holes");
    step(&mut world);
    let arrows = world
        .query::<&combat::SimProjectile>()
        .iter()
        .filter(|p| p.owner == ME)
        .count();
    assert_eq!(
        arrows as u32,
        d.buildings["arrow_tower"]
            .attack
            .as_ref()
            .unwrap()
            .shots
            .max(1)
            + 1
    );
    let archer = combat::attack_of(&world, ME, &d.units["archer"])
        .unwrap()
        .damage;
    let militia = combat::attack_of(&world, ME, &d.units["militia"])
        .unwrap()
        .damage;
    tech::complete(&mut world, ME, "chemistry");
    assert_eq!(
        combat::attack_of(&world, ME, &d.units["archer"])
            .unwrap()
            .damage,
        archer + 1.0,
        "a bow"
    );
    assert_eq!(
        combat::attack_of(&world, ME, &d.units["militia"])
            .unwrap()
            .damage,
        militia,
        "not a sword"
    );
    let gunpowder = &d.techs["matchlock"];
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(THEM, Age::Sovereignty);
    assert!(
        !tech::available(&world, THEM, "foundry", gunpowder),
        "no gunpowder before chemistry"
    );
}

#[test]
fn hot_oil_hurts_who_strikes_the_wall() {
    let mut world = duel();
    let (wall, _) = building(&mut world, "wooden_wall", ME, 0.0);
    let striker = put(&mut world, "militia", THEM, 0.0, 1.8);
    let full = hp(&world, striker);
    tech::complete(&mut world, ME, "hot_oil");
    combat::order_attack(&mut world, striker, wall);
    for _ in 0..(3 * HZ) {
        step(&mut world);
    }
    assert!(
        hp(&world, striker) <= full - 4.0,
        "{} of {full}",
        hp(&world, striker)
    );
}

#[test]
fn healing_mastery_doubles_the_priests_and_the_kulliyes_healing() {
    let mut world = duel();
    put(&mut world, "priest", ME, 0.0, 0.0);
    let hurt = put(&mut world, "militia", ME, 2.0, 0.0);
    world.query_mut::<&mut Health>().get_mut(hurt).unwrap().hp = 10.0;
    for _ in 0..HZ {
        step(&mut world);
    }
    let once = hp(&world, hurt) - 10.0;
    tech::complete(&mut world, ME, "healing_mastery");
    world.query_mut::<&mut Health>().get_mut(hurt).unwrap().hp = 10.0;
    for _ in 0..HZ {
        step(&mut world);
    }
    assert!(once > 0.0);
    assert!(
        (hp(&world, hurt) - 10.0 - once * 2.0).abs() < 1e-3,
        "{} then {}",
        once,
        hp(&world, hurt) - 10.0
    );
    // The Ottomans research it at the külliye, which stands in for the temple.
    let world = duel();
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Empire);
    let t = data(&world).techs["healing_mastery"].clone();
    assert!(tech::available(&world, ME, "kulliye", &t), "at the külliye");
}

#[test]
fn fortified_bastions_take_a_fifth_off_siege() {
    let mut world = duel();
    let d = data(&world);
    let (_, castle) = building(&mut world, "castle", ME, 0.0);
    let ram = d.units["ram"].attack.clone().unwrap();
    let before = combat::damage(&world, &ram, &d.units["ram"].tags, castle);
    let sword = d.units["militia"].attack.clone().unwrap();
    let sword_before = combat::damage(&world, &sword, &d.units["militia"].tags, castle);
    tech::complete(&mut world, ME, "fortified_bastions");
    assert!(
        (combat::damage(&world, &ram, &d.units["ram"].tags, castle) - before * 0.8).abs() < 1e-3,
        "a ram"
    );
    assert_eq!(
        combat::damage(&world, &sword, &d.units["militia"].tags, castle),
        sword_before,
        "a sword as before"
    );
    assert!(
        (world.query::<&Health>().get(castle).unwrap().max - d.buildings["castle"].hp * 1.25).abs()
            < 1e-2
    );
}
