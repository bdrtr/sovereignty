//! The nations' own soldiers at work (design document, section 6): the janissary going through half
//! the armour, the cataphract taking half the spearmen's bonus, the mangudai shooting on the move.

use gizmo::prelude::*;

use super::*;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// The test duel, its raids off, on open ground in the middle of the map.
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

fn tags(world: &World, kind: &str) -> Vec<String> {
    data(world).units[kind].tags.clone()
}

#[test]
fn a_janissary_goes_through_half_the_armour() {
    let mut world = duel();
    let d = data(&world);
    let (_, rider) = put(&mut world, "cataphract", THEM, 20.0, 0.0);
    let shot = d.units["janissary"].attack.clone().unwrap();
    let pierce = d.units["cataphract"].armor.pierce;
    assert!(pierce > 0.0, "the test needs an armoured target");
    assert_eq!(
        combat::damage(&world, &shot, &tags(&world, "janissary"), rider),
        shot.damage - pierce * 0.5
    );
    let arrow = d.units["archer"].attack.clone().unwrap();
    assert_eq!(
        combat::damage(&world, &arrow, &tags(&world, "archer"), rider),
        (arrow.damage - pierce).max(1.0),
        "an arrow meets all of it"
    );
}

#[test]
fn a_cataphract_takes_half_the_spearmens_bonus() {
    let mut world = duel();
    let d = data(&world);
    let (_, cataphract) = put(&mut world, "cataphract", THEM, 20.0, 0.0);
    let (_, knight) = put(&mut world, "heavy_cavalry", THEM, 24.0, 0.0);
    let spear = d.units["spearman"].attack.clone().unwrap();
    let bonus = spear
        .bonuses
        .iter()
        .find(|b| b.against == "cavalry")
        .expect("spearmen are good against horse")
        .amount;
    let blow = |world: &World, target: Entity, armour: f32| {
        combat::damage(world, &spear, &tags(world, "spearman"), target) + armour - spear.damage
    };
    assert_eq!(
        blow(&world, knight, d.units["heavy_cavalry"].armor.melee),
        bonus,
        "another rider takes all of it"
    );
    assert_eq!(
        blow(&world, cataphract, d.units["cataphract"].armor.melee),
        bonus * 0.5,
        "the cataphract half"
    );
    // The same blow from an attacker that is no spearman is whole: the share is the spearmen's.
    let whole = combat::damage(&world, &spear, &["infantry".to_string()], cataphract);
    assert_eq!(
        whole + d.units["cataphract"].armor.melee - spear.damage,
        bonus
    );
}

#[test]
fn a_mangudai_shoots_on_the_move_and_keeps_going() {
    let mut world = duel();
    let (id, rider) = put(&mut world, "mangudai", ME, 0.0, -20.0);
    let (_, foe) = put(&mut world, "militia", THEM, 4.0, 0.0);
    combat::set_stance(&mut world, foe, Stance::Passive);
    // Sent past the militia, 4 m to its side: well inside its 7 m.
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: ME,
            step: 0,
            kind: CommandKind::Move {
                units: vec![id],
                to: Vec2::new(0.0, 20.0),
            },
        });
    let full = data(&world).units["militia"].hp;
    let mut stood = 0;
    for _ in 0..(14 * HZ) {
        let before = world.query::<&Transform>().get(rider).unwrap().position;
        step(&mut world);
        let now = world.query::<&Transform>().get(rider).unwrap().position;
        if now.distance(before) < 1e-4 && now.z < 18.0 {
            stood += 1;
        }
    }
    assert!(hp(&world, foe) < full, "it shot the militia it rode past");
    assert_eq!(stood, 0, "and never stopped on the way");
    assert!(
        world.query::<&Transform>().get(rider).unwrap().position.z > 18.0,
        "it got where it was sent"
    );
}

#[test]
fn a_horse_archer_without_it_rides_past() {
    let mut world = duel();
    let (id, _) = put(&mut world, "mangudai", ME, 0.0, -20.0);
    let (_, foe) = put(&mut world, "militia", THEM, 4.0, 0.0);
    combat::set_stance(&mut world, foe, Stance::Passive);
    let mut d = data(&world);
    d.units
        .get_mut("mangudai")
        .unwrap()
        .attack
        .as_mut()
        .unwrap()
        .on_the_move = false;
    world.insert_resource(d);
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: ME,
            step: 0,
            kind: CommandKind::Move {
                units: vec![id],
                to: Vec2::new(0.0, 20.0),
            },
        });
    for _ in 0..(14 * HZ) {
        step(&mut world);
    }
    assert_eq!(
        hp(&world, foe),
        data(&world).units["militia"].hp,
        "a move order is a move order"
    );
}
