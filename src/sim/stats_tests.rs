//! The match's record: what each player trained, killed and lost, what their workers brought in.

use gizmo::prelude::*;

use super::stats::Records;
use super::*;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
    world
}

fn record(world: &World, player: PlayerId) -> stats::Record {
    world.get_resource::<Records>().unwrap().0[&player].clone()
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

#[test]
fn every_player_starts_with_a_blank_record() {
    let world = duel();
    let records = world.get_resource::<Records>().unwrap();
    assert_eq!(records.0.len(), 2);
    assert!(records.0.values().all(|r| *r == stats::Record::default()));
}

#[test]
fn a_kill_is_the_killers_and_a_loss_the_dead_ones() {
    let mut world = duel();
    let killer = spawn_for_test(&mut world, "militia", ME, Vec2::new(0.0, 0.0));
    let victim = spawn_for_test(&mut world, "villager", THEM, Vec2::new(1.5, 0.0));
    let victim_entity = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(victim)
        .unwrap();
    world
        .query_mut::<&mut Health>()
        .get_mut(victim_entity)
        .unwrap()
        .hp = 1.0;
    order(
        &mut world,
        CommandKind::Attack {
            units: vec![killer],
            target: victim,
        },
    );
    for _ in 0..(10 * HZ) {
        step(&mut world);
        if world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(victim)
            .is_none()
        {
            break;
        }
    }
    assert!(
        world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(victim)
            .is_none(),
        "the villager fell"
    );
    assert_eq!((record(&world, ME).killed, record(&world, ME).lost), (1, 0));
    assert_eq!(
        (record(&world, THEM).killed, record(&world, THEM).lost),
        (0, 1)
    );
}

#[test]
fn a_unit_trained_and_food_gathered_are_counted() {
    let mut world = duel();
    let centre = world
        .query::<&SimBuilding>()
        .iter()
        .find(|b| b.owner == ME && b.kind == TOWN_CENTER)
        .map(|b| b.id)
        .unwrap();
    order(
        &mut world,
        CommandKind::Train {
            building: centre,
            unit: "villager".into(),
        },
    );
    let bush = world
        .query::<&SimResource>()
        .iter()
        .find(|r| r.resource == crate::data::Resource::Food)
        .map(|r| r.id);
    let workers: Vec<SimId> = world
        .query::<&SimUnit>()
        .iter()
        .filter(|u| u.owner == ME && u.kind == "villager")
        .map(|u| u.id)
        .collect();
    if let Some(node) = bush {
        order(
            &mut world,
            CommandKind::Gather {
                units: workers,
                node,
            },
        );
    }
    for _ in 0..(60 * HZ) {
        step(&mut world);
    }
    let mine = record(&world, ME);
    assert_eq!(mine.trained, 1, "the villager queued came out");
    assert!(
        mine.gathered.food > 0,
        "food brought in: {:?}",
        mine.gathered
    );
    assert_eq!(record(&world, THEM).trained, 0);
}

/// Razing by age (the owner's call): a militiaman pulls a house down fast while its owner is in
/// the first ages, hardly at all once they are in the stone ones; a ram as fast in every age.
#[test]
fn soldiers_raze_wood_fast_and_stone_hardly_siege_alike() {
    let lost = |attacker: &str, age: crate::data::Age| {
        let mut world = duel();
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(THEM, age);
        let house = raise_for_test(&mut world, "house", THEM, Vec2::new(10.0, 10.0));
        let unit = spawn_for_test(&mut world, attacker, ME, Vec2::new(10.0, 14.0));
        order(
            &mut world,
            CommandKind::Attack {
                units: vec![unit],
                target: house,
            },
        );
        let e = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(house)
            .unwrap();
        let full = world.query::<&Health>().get(e).unwrap().hp;
        for _ in 0..(20 * HZ) {
            step(&mut world);
        }
        let left = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(house)
            .and_then(|e| world.query::<&Health>().get(e).map(|h| h.hp))
            .unwrap_or(0.0);
        full - left
    };
    use crate::data::Age;
    let (tribal, empire) = (lost("militia", Age::Tribal), lost("militia", Age::Empire));
    assert!(
        tribal > 4.0 * empire,
        "the wood ages' house falls far faster: {tribal} against {empire}"
    );
    let (ram_tribal, ram_empire) = (lost("ram", Age::Tribal), lost("ram", Age::Empire));
    assert!(
        (ram_tribal - ram_empire).abs() < 1.0,
        "siege is not slowed: {ram_tribal} and {ram_empire}"
    );
}
