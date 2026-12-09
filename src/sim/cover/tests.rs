use super::*;
use crate::sim::{setup, spawn_for_test, step as sim_step, Scenario, HZ};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
    world
}

/// A grove of `n` trees, a row of three wide, from `at` toward +x, 2 m apart.
fn grove(world: &mut World, at: Vec2, n: usize) -> Vec<Vec2> {
    let def = world.get_resource::<GameData>().unwrap().resources["tree"].clone();
    (0..n)
        .map(|i| {
            let p = at + Vec2::new((i / 3) as f32 * 2.0, (i % 3) as f32 * 2.0);
            crate::sim::resource::spawn(world, &def, Vec3::new(p.x, 0.0, p.y));
            p
        })
        .collect()
}

/// Where unit `id` stands, world `(x, z)`.
fn position(world: &World, id: SimId) -> Vec2 {
    let e = world
        .get_resource::<crate::sim::SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap();
    let t = world.query::<&Transform>().get(e).unwrap().position;
    Vec2::new(t.x, t.z)
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * HZ {
        sim_step(world);
    }
}

#[test]
fn a_unit_among_a_forests_trees_is_hidden_from_the_other_side_but_one_near_it_sees_it() {
    let mut world = duel();
    let middle = Vec2::new(0.0, 20.0);
    grove(&mut world, middle, 12);
    // Among the trees, by the grove's middle row.
    let hiding = spawn_for_test(&mut world, "militia", THEM, middle + Vec2::new(3.0, 2.0));
    let out = spawn_for_test(&mut world, "militia", THEM, middle + Vec2::new(-10.0, 2.0));
    run(&mut world, 1);
    assert!(hides(&world, ME, hiding), "in the forest: hidden from me");
    assert!(!hides(&world, THEM, hiding), "never from its own side");
    assert!(!hides(&world, ME, out), "out of it: not");
    // Once it has settled among the trees, a soldier of mine stands on open ground 3.5 m from it,
    // south of the grove: it sees in.
    run(&mut world, 2);
    let there = position(&world, hiding);
    assert!(hides(&world, ME, hiding));
    spawn_for_test(&mut world, "militia", ME, Vec2::new(there.x, there.y - 3.5));
    run(&mut world, 1);
    assert!(!hides(&world, ME, hiding), "within 5 m it is seen");
}

#[test]
fn a_forest_hides_as_many_as_its_trees_allow_and_the_rest_are_seen() {
    let mut world = duel();
    let middle = Vec2::new(0.0, 20.0);
    let rules = world
        .get_resource::<GameData>()
        .unwrap()
        .rules
        .cover
        .clone()
        .unwrap();
    // Nine trees: room for three.
    grove(&mut world, middle, 9);
    let units: Vec<SimId> = (0..5)
        .map(|i| {
            spawn_for_test(
                &mut world,
                "militia",
                THEM,
                middle + Vec2::new(1.0 + (i % 2) as f32 * 2.0, 1.0 + (i / 2) as f32),
            )
        })
        .collect();
    run(&mut world, 1);
    let hidden = units.iter().filter(|u| hides(&world, ME, **u)).count();
    assert_eq!(
        hidden,
        9 / rules.per_unit as usize,
        "nine trees hide three; the rest are seen"
    );
    assert!(
        hides(&world, ME, units[0]) && !hides(&world, ME, units[4]),
        "the first by id"
    );
}

#[test]
fn a_hidden_soldier_is_not_taken_up_by_a_passing_one_and_is_seen_while_it_strikes() {
    let mut world = duel();
    let middle = Vec2::new(0.0, 20.0);
    grove(&mut world, middle, 12);
    // A militiaman lying in wait (passive: it takes up no one), and my archer some 7 m off: in the
    // archer's sight (11 m), beyond the cover's 5.
    let hiding = spawn_for_test(&mut world, "militia", THEM, middle + Vec2::new(3.0, 2.0));
    let now = world.get_resource::<crate::sim::SimClock>().unwrap().step;
    world
        .get_resource_mut::<crate::sim::CommandQueue>()
        .unwrap()
        .push(crate::sim::Command {
            player: THEM,
            step: now,
            kind: crate::sim::CommandKind::SetStance {
                units: vec![hiding],
                stance: crate::sim::Stance::Passive,
            },
        });
    run(&mut world, 1);
    let there = position(&world, hiding);
    let mine = spawn_for_test(&mut world, "archer", ME, Vec2::new(there.x - 7.0, there.y));
    run(&mut world, 1);
    let target = |w: &World| {
        w.get_resource::<crate::sim::SimIndex>()
            .unwrap()
            .entity(mine)
            .and_then(|e| w.query::<&Combat>().get(e).and_then(|c| c.target))
    };
    assert!(hides(&world, ME, hiding));
    assert_ne!(target(&world), Some(hiding), "not taken up while hidden");
    // The archer shoots it: seen while it strikes.
    world
        .get_resource_mut::<crate::sim::CommandQueue>()
        .unwrap()
        .push(crate::sim::Command {
            player: THEM,
            step: world.get_resource::<crate::sim::SimClock>().unwrap().step,
            kind: crate::sim::CommandKind::Attack {
                units: vec![hiding],
                target: mine,
            },
        });
    let mut seen = false;
    for _ in 0..(4 * HZ) {
        sim_step(&mut world);
        seen |= !hides(&world, ME, hiding);
    }
    assert!(seen, "striking, it shows");
}
