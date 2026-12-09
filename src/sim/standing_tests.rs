//! Where a technology stands for a player, as the technology page shows it: for a later age,
//! open, waiting for the one it requires, being researched and how far, researched; another
//! nation's own, not at all.

use gizmo::prelude::*;

use super::tech::{standing, Standing};
use super::*;
use crate::data::Age;

const ME: PlayerId = PlayerId(0);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
    world
}

fn tech(world: &World, id: &str) -> crate::data::TechDef {
    world.get_resource::<GameData>().unwrap().techs[id].clone()
}

#[test]
fn a_technology_stands_later_open_researching_and_researched() {
    let mut world = duel();
    // Bow Saw opens in the Kingdom age: later, in the first.
    assert_eq!(
        standing(&world, ME, &tech(&world, "bow_saw")),
        Some((Standing::Later(Age::Kingdom), Age::Kingdom))
    );
    // Double Axe, the first age's: open; queued at a lumber camp, being researched.
    let axe = tech(&world, "double_axe");
    assert_eq!(
        standing(&world, ME, &axe).map(|s| s.0),
        Some(Standing::Open)
    );
    let camp = raise_for_test(&mut world, "lumber_camp", ME, Vec2::new(10.0, 10.0));
    world
        .get_resource_mut::<Stocks>()
        .unwrap()
        .0
        .get_mut(&ME)
        .unwrap()
        .food += 1000 * economy::MICRO;
    let step = world.get_resource::<SimClock>().unwrap().step;
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: ME,
            step,
            kind: CommandKind::Research {
                building: camp,
                tech: "double_axe".into(),
            },
        });
    for _ in 0..(5 * HZ) {
        step_world(&mut world);
    }
    match standing(&world, ME, &axe).map(|s| s.0) {
        Some(Standing::Researching(f)) => assert!(f > 0.0 && f < 1.0, "part done: {f}"),
        other => panic!("being researched, not {other:?}"),
    }
    for _ in 0..((axe.time as u32 + 5) * HZ) {
        step_world(&mut world);
    }
    assert_eq!(
        standing(&world, ME, &axe).map(|s| s.0),
        Some(Standing::Researched)
    );
}

#[test]
fn one_that_requires_another_waits_for_it_and_another_nations_own_is_not_there() {
    let world = duel();
    world
        .get_resource_mut::<super::age::Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Industrial);
    let data = world.get_resource::<GameData>().unwrap().clone();
    let waiting = data
        .techs
        .values()
        .find(|t| !t.requires.is_empty() && standing(&world, ME, t).is_some())
        .expect("a technology that requires another");
    assert_eq!(
        standing(&world, ME, waiting).map(|s| s.0),
        Some(Standing::Waits),
        "{}",
        waiting.id
    );
    let mine = world
        .get_resource::<Nations>()
        .and_then(|n| n.0.get(&ME).cloned());
    let theirs = data
        .nations
        .values()
        .filter(|n| Some(&n.id) != mine.as_ref())
        .flat_map(|n| n.techs.clone())
        .next()
        .expect("another nation's own technology");
    assert_eq!(
        standing(&world, ME, &data.techs[&theirs]),
        None,
        "{theirs} is not mine"
    );
}

fn step_world(world: &mut World) {
    step(world);
}
