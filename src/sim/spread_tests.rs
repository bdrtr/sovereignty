//! Workers sent together spread over the clump (the owner's wish, 2026-12-09): one to a tree while
//! there are free ones, the next tree found apart, and never two on one spot.

use gizmo::prelude::*;

use super::worker::{Task, Worker};
use super::*;

const ME: PlayerId = PlayerId(0);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
    world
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

/// `n` nodes of `kind` in a row along +x from `at`, `apart` metres apart.
fn row(world: &mut World, kind: &str, at: Vec2, n: usize, apart: f32) -> Vec<SimId> {
    let def = world.get_resource::<GameData>().unwrap().resources[kind].clone();
    (0..n)
        .map(|i| resource::spawn(world, &def, Vec3::new(at.x + i as f32 * apart, 0.0, at.y)))
        .collect()
}

fn task(world: &World, unit: SimId) -> Task {
    let e = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(unit)
        .unwrap();
    world.query::<&Worker>().get(e).unwrap().task.clone()
}

/// The node `unit` is sent to or works.
fn node_of(world: &World, unit: SimId) -> Option<SimId> {
    match task(world, unit) {
        Task::ToNode(n) | Task::Gathering(n) => Some(n),
        _ => None,
    }
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds * HZ as f32) as u32 {
        step(world);
    }
}

#[test]
fn villagers_sent_to_one_tree_take_a_tree_each_and_more_than_the_clump_double_up_evenly() {
    let mut world = duel();
    let trees = row(&mut world, "tree", Vec2::new(-4.0, 24.0), 4, 2.0);
    let villagers: Vec<SimId> = (0..4)
        .map(|i| spawn_for_test(&mut world, "villager", ME, Vec2::new(-4.0 + i as f32, 16.0)))
        .collect();
    order(
        &mut world,
        CommandKind::Gather {
            units: villagers.clone(),
            node: trees[0],
        },
    );
    run(&mut world, 0.1);
    let mut sent: Vec<SimId> = villagers
        .iter()
        .filter_map(|v| node_of(&world, *v))
        .collect();
    sent.sort();
    assert_eq!(sent, trees, "one to each tree of the clump");

    // Eight more to the same clump: three to a tree.
    let more: Vec<SimId> = (0..8)
        .map(|i| spawn_for_test(&mut world, "villager", ME, Vec2::new(-4.0 + i as f32, 14.0)))
        .collect();
    order(
        &mut world,
        CommandKind::Gather {
            units: more.clone(),
            node: trees[0],
        },
    );
    run(&mut world, 0.1);
    for tree in &trees {
        let on = villagers
            .iter()
            .chain(&more)
            .filter(|v| node_of(&world, **v) == Some(*tree))
            .count();
        assert_eq!(on, 3, "tree {tree:?} has {on}");
    }
}

#[test]
fn a_tree_far_from_the_clicked_one_is_not_the_clumps() {
    let mut world = duel();
    let near = row(&mut world, "tree", Vec2::new(-4.0, 24.0), 1, 2.0)[0];
    // A second tree beyond the clump's reach.
    row(
        &mut world,
        "tree",
        Vec2::new(-4.0 + gather::SPREAD_RADIUS + 4.0, 24.0),
        1,
        2.0,
    );
    let villagers: Vec<SimId> = (0..2)
        .map(|i| spawn_for_test(&mut world, "villager", ME, Vec2::new(i as f32, 16.0)))
        .collect();
    order(
        &mut world,
        CommandKind::Gather {
            units: villagers.clone(),
            node: near,
        },
    );
    run(&mut world, 0.1);
    assert!(
        villagers.iter().all(|v| node_of(&world, *v) == Some(near)),
        "both to the one clicked, the other is too far"
    );
}

#[test]
fn one_sent_to_a_tree_another_works_takes_its_own_spot() {
    let mut world = duel();
    let tree = row(&mut world, "tree", Vec2::new(0.0, 26.0), 1, 0.0)[0];
    let at = |w: &World, id: SimId| {
        w.get_resource::<SimIndex>()
            .unwrap()
            .entity(id)
            .and_then(|e| w.query::<&Transform>().get(e).map(|t| t.position))
            .unwrap()
    };
    let first = spawn_for_test(&mut world, "villager", ME, Vec2::new(0.0, 20.0));
    order(
        &mut world,
        CommandKind::Gather {
            units: vec![first],
            node: tree,
        },
    );
    run(&mut world, 4.0);
    assert_eq!(task(&world, first), Task::Gathering(tree));
    // A second from the same side.
    let second = spawn_for_test(&mut world, "villager", ME, Vec2::new(0.0, 20.0));
    order(
        &mut world,
        CommandKind::Gather {
            units: vec![second],
            node: tree,
        },
    );
    let mut apart = None;
    for _ in 0..(8 * HZ) {
        step(&mut world);
        if task(&world, second) == Task::Gathering(tree) {
            apart = Some(at(&world, first).distance(at(&world, second)));
            break;
        }
    }
    let apart = apart.expect("the second got to work within 8 s");
    // (held short behind the first, it stood 1.5 m off it)
    assert!(
        apart >= 1.8,
        "it works the tree from a spot of its own: {apart} m from the first"
    );
}
