//! Siege at work (design document, sections 4 and 5): what breaks stone and what does not, a shot
//! striking round where it lands, the mangonel's least range and its setting up.

use gizmo::prelude::*;

use super::*;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// The test duel, its raids off, on open ground in the middle of the map.
fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
    world
}

fn data(world: &World) -> GameData {
    world.get_resource::<GameData>().unwrap().clone()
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

fn passive(world: &mut World, e: Entity) {
    combat::set_stance(world, e, Stance::Passive);
}

#[test]
fn stone_shrugs_off_swords_and_arrows_and_gives_to_siege() {
    let mut world = duel();
    let d = data(&world);
    let (_, wall) = building::spawn(
        &mut world,
        &d.buildings["stone_wall"],
        THEM,
        Vec3::new(0.0, 0.0, 0.0),
    )
    .expect("open ground");
    let (_, palisade) = building::spawn(
        &mut world,
        &d.buildings["wooden_wall"],
        THEM,
        Vec3::new(6.0, 0.0, 0.0),
    )
    .expect("open ground");
    let attack = |kind: &str| d.units[kind].attack.clone().unwrap();
    let armour = d.buildings["stone_wall"].armor;
    assert_eq!(
        combat::damage(&world, &attack("swordsman"), &[], wall),
        1.0f32.max(attack("swordsman").damage - armour.melee)
    );
    assert_eq!(
        combat::damage(&world, &attack("archer"), &[], wall),
        1.0,
        "an arrow barely marks it"
    );
    assert_eq!(
        combat::damage(&world, &attack("ram"), &[], wall),
        40.0 - armour.melee,
        "the ram's 40 on a building"
    );
    assert_eq!(
        combat::damage(&world, &attack("ram"), &[], palisade),
        40.0,
        "wood has no armour"
    );
    assert_eq!(
        combat::damage(&world, &attack("cannon"), &[], palisade),
        100.0,
        "the cannon's double on a building"
    );
    let (_, rider) = put(&mut world, "light_cavalry", THEM, 20.0, 0.0);
    assert_eq!(
        combat::damage(&world, &attack("ram"), &[], rider),
        (2.0 - d.units["light_cavalry"].armor.melee).max(1.0),
        "the ram's 2 on a unit"
    );
}

#[test]
fn a_mangonel_stone_strikes_the_crowd_round_its_target() {
    let mut world = duel();
    let (_, engine) = put(&mut world, "mangonel", ME, 0.0, 0.0);
    let (target, aimed) = put(&mut world, "militia", THEM, 0.0, 12.0);
    let (_, beside) = put(&mut world, "militia", THEM, 0.9, 12.0);
    let (_, far) = put(&mut world, "militia", THEM, 6.0, 12.0);
    let (_, friend) = put(&mut world, "militia", ME, -0.9, 12.0);
    for e in [aimed, beside, far, friend] {
        passive(&mut world, e);
    }
    combat::order_attack(&mut world, engine, target);
    let full = data(&world).units["militia"].hp;
    for _ in 0..(6 * HZ) {
        step(&mut world);
    }
    assert!(hp(&world, aimed) < full, "the target is struck");
    assert!(hp(&world, beside) < full, "so is the one beside it");
    assert_eq!(hp(&world, far), full, "not the one 6 m off");
    assert_eq!(hp(&world, friend), full, "nor its own side's");
}

#[test]
fn a_mangonel_shoots_beyond_its_least_range() {
    let mut world = duel();
    let (_, engine) = put(&mut world, "mangonel", ME, 0.0, 0.0);
    combat::set_stance(&mut world, engine, Stance::StandGround);
    let (_, near) = put(&mut world, "militia", THEM, 0.0, 3.0);
    let (far_id, far) = put(&mut world, "militia", THEM, 0.0, -12.0);
    for e in [near, far] {
        passive(&mut world, e);
    }
    step(&mut world);
    assert_eq!(
        world.query::<&Combat>().get(engine).unwrap().target,
        Some(far_id),
        "the nearer is inside its least range"
    );
}

#[test]
fn a_mangonel_sets_up_before_it_shoots_and_packs_before_it_moves() {
    let mut world = duel();
    let d = data(&world);
    let setup = (d.units["mangonel"].attack.as_ref().unwrap().setup.unwrap() * HZ as f32) as u64;
    let (id, engine) = put(&mut world, "mangonel", ME, 0.0, 0.0);
    let (target, aimed) = put(&mut world, "militia", THEM, 0.0, 12.0);
    passive(&mut world, aimed);
    combat::order_attack(&mut world, engine, target);
    let shots = |w: &World| w.query::<&SimProjectile>().iter().count();
    for _ in 0..setup - 1 {
        step(&mut world);
    }
    assert_eq!(shots(&world), 0, "still setting up");
    for _ in 0..3 {
        step(&mut world);
    }
    assert_eq!(shots(&world), 1, "set up, it shoots");

    let before = world.query::<&Transform>().get(engine).unwrap().position;
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: ME,
            step: world.get_resource::<SimClock>().unwrap().step,
            kind: CommandKind::Move {
                units: vec![id],
                to: Vec2::new(-20.0, 0.0),
            },
        });
    for _ in 0..setup - 2 {
        step(&mut world);
    }
    assert!(
        world
            .query::<&Transform>()
            .get(engine)
            .unwrap()
            .position
            .distance(before)
            < 0.01,
        "packing up, it has not moved"
    );
    for _ in 0..(3 * HZ) {
        step(&mut world);
    }
    assert!(
        world
            .query::<&Transform>()
            .get(engine)
            .unwrap()
            .position
            .distance(before)
            > 1.0,
        "packed, it goes"
    );
}

#[test]
fn the_star_fort_takes_two_fifths_less_from_siege_and_shoots_back() {
    let mut world = duel();
    let d = data(&world);
    let (_, fort) = building::spawn(
        &mut world,
        &d.buildings["star_fort"],
        THEM,
        Vec3::new(0.0, 0.0, 0.0),
    )
    .expect("open ground");
    let (_, castle) = building::spawn(
        &mut world,
        &d.buildings["castle"],
        THEM,
        Vec3::new(24.0, 0.0, 0.0),
    )
    .expect("open ground");
    let unit = |kind: &str| {
        (
            d.units[kind].attack.clone().unwrap(),
            d.units[kind].tags.clone(),
        )
    };
    let (cannon, siege) = unit("cannon");
    assert_eq!(
        d.buildings["star_fort"].armor, d.buildings["castle"].armor,
        "the castle's armour, for this check"
    );
    let on_castle = combat::damage(&world, &cannon, &siege, castle);
    assert!(
        (combat::damage(&world, &cannon, &siege, fort) - on_castle * 0.6).abs() < 1e-3,
        "a cannon: 40% less than on a castle"
    );
    let (sword, tags) = unit("swordsman");
    assert_eq!(
        combat::damage(&world, &sword, &tags, fort),
        combat::damage(&world, &sword, &tags, castle),
        "a sword as on a castle"
    );
    // Its riflemen: an enemy soldier within 9 m is shot, four balls at a time.
    let (_, soldier) = put(&mut world, "swordsman", ME, 0.0, 15.0);
    passive(&mut world, soldier);
    let before = hp(&world, soldier);
    for _ in 0..4 * HZ {
        step(&mut world);
    }
    let after = world.query::<&Health>().get(soldier).map_or(0.0, |h| h.hp);
    assert!(
        after <= before - 4.0 * (18.0 - d.units["swordsman"].armor.pierce) + 1e-3,
        "four balls at least: {after} of {before}"
    );
}
