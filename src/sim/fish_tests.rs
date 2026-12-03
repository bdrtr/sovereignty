//! Fish (design document, sections 7 and 9): two shallows of 800 before each base and four great
//! shoals of 1,200 out at sea on a coast map; worked by fishing boats alone, which bring the catch
//! to a harbour.

use gizmo::ai::{NavAgent, Surface};
use gizmo::prelude::*;

use super::map::MapSpec;
use super::worker::{Task, Worker};
use super::*;

const ME: PlayerId = PlayerId(0);

fn duel(scenario: &Scenario) -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, scenario).expect("the scenario sets up");
    world
}

/// `(position, remaining whole units)` of every node of `kind`.
fn nodes(world: &World, kind: &str) -> Vec<(Vec3, u64, SimId)> {
    world.query::<(&SimResource, &Transform)>().iter().filter(|(n, _)| n.kind == kind).map(|(n, t)| (t.position, n.remaining / economy::MICRO, n.id)).collect()
}

fn put(world: &mut World, kind: &str, x: f32, z: f32) -> (SimId, Entity) {
    let def = world.get_resource::<GameData>().unwrap().units[kind].clone();
    let id = unit::spawn(world, &def, ME, Vec3::new(x, 0.0, z));
    (id, world.get_resource::<SimIndex>().unwrap().entity(id).unwrap())
}

fn order(world: &mut World, kind: CommandKind) {
    let step = world.get_resource::<SimClock>().unwrap().step;
    world.get_resource_mut::<CommandQueue>().unwrap().push(Command { player: ME, step, kind });
}

#[test]
fn a_coast_map_has_two_shallows_before_each_base_and_four_shoals_at_sea() {
    let scenario = Scenario::coast_duel();
    let world = duel(&scenario);
    let map = MapSpec::COAST;
    let shallows = nodes(&world, "fish_shallows");
    let shoals = nodes(&world, "fish_shoal");
    assert_eq!(shallows.len(), 4, "two for each of two players");
    assert_eq!(shoals.len(), 4);
    for start in &scenario.players {
        let near = shallows.iter().filter(|(p, _, _)| (p.z - start.base.y).abs() <= 6.0).count();
        assert_eq!(near, 2, "two before the base at {}", start.base);
    }
    for (p, amount, _) in &shallows {
        assert_eq!(map.surface_at(p.x, p.z), Surface::Shallow, "{p}");
        assert_eq!(*amount, 800);
    }
    for (p, amount, _) in &shoals {
        assert_eq!(map.surface_at(p.x, p.z), Surface::Deep, "{p}");
        assert_eq!(*amount, 1200);
    }
    let duel = duel(&Scenario::test_duel());
    assert!(nodes(&duel, "fish_shallows").is_empty() && nodes(&duel, "fish_shoal").is_empty(), "no sea, no fish");
}

#[test]
fn a_fishing_boat_brings_its_catch_to_the_harbour() {
    let mut world = duel(&Scenario::coast_duel());
    let sea = MapSpec::COAST.sea.unwrap();
    // The first player's shallows lie at z = 43 and 53; a harbour on the shore between them.
    let (_, fish_at, fish) = {
        let mut s = nodes(&world, "fish_shallows");
        s.sort_by(|a, b| a.0.z.total_cmp(&b.0.z));
        let (p, _, id) = s.into_iter().find(|(p, _, _)| p.z > 0.0).unwrap();
        ((), p, id)
    };
    let def = world.get_resource::<GameData>().unwrap().buildings["harbour"].clone();
    // Where the shore slants a harbour stands a little out from it to have half its ground wet.
    let harbour = (0..6)
        .find_map(|k| building::spawn(&mut world, &def, ME, Vec3::new(sea.shore_at(48.0) + k as f32, 0.0, 48.0)).ok())
        .expect("the shore between the shallows")
        .1;
    let (boat, boat_e) = put(&mut world, "fishing_boat", fish_at.x + 3.0, fish_at.z);
    let food = |w: &World| w.get_resource::<Stocks>().unwrap().0[&ME].food + w.query::<&Store>().get(harbour).map_or(0, |s| s.held.food);
    let before = food(&world);
    order(&mut world, CommandKind::Gather { units: vec![boat], node: fish });
    // 10 at 0.5 a second, the way to the harbour and back: three loads in a minute or so.
    for _ in 0..70 * HZ {
        step(&mut world);
        let p = world.query::<&Transform>().get(boat_e).unwrap().position;
        assert_ne!(MapSpec::COAST.surface_at(p.x, p.z), Surface::Land, "the boat stays afloat: {p}");
    }
    let caught = (food(&world) - before) / economy::MICRO;
    assert!(caught >= 20, "at least two loads landed at the harbour: {caught}");
    let left = nodes(&world, "fish_shallows").into_iter().find(|(_, _, id)| *id == fish).map(|(_, a, _)| a).unwrap();
    assert!(left <= 800 - caught, "taken from the shallows: {left} left");
}

#[test]
fn a_villager_sent_to_fish_stops_at_the_shore_and_takes_no_work() {
    let mut world = duel(&Scenario::coast_duel());
    let sea = MapSpec::COAST.sea.unwrap();
    let (fish_at, fish) = nodes(&world, "fish_shallows").into_iter().find(|(p, _, _)| p.z > 0.0).map(|(p, _, id)| (p, id)).unwrap();
    let (villager, e) = put(&mut world, "villager", sea.shore_at(fish_at.z) - 8.0, fish_at.z);
    order(&mut world, CommandKind::Gather { units: vec![villager], node: fish });
    for _ in 0..10 * HZ {
        step(&mut world);
    }
    let p = world.query::<&Transform>().get(e).unwrap().position;
    assert_eq!(MapSpec::COAST.surface_at(p.x, p.z), Surface::Land, "{p}");
    assert!(sea.shore_at(p.z) - p.x < 3.0, "it went to the water's edge: {p}");
    assert_eq!(world.query::<&Worker>().get(e).unwrap().task, Task::Idle, "no fishing from the shore");
    assert!(world.query::<&NavAgent>().get(e).unwrap().target.is_none(), "and stands there");
}
