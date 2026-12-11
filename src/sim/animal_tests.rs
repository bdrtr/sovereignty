//! Hunted animals (`super::animal`, the owner's call, 2026-12-11): a deer grazes about its place,
//! runs from a blow, falls to the hunters' blows, and only then is cut up and carried home.

use gizmo::prelude::*;

use super::animal::{self, Animal, Pose};
use super::worker::{Task, Worker};
use super::*;
use crate::data::Resource;

const ME: PlayerId = PlayerId(0);
/// Open ground in the middle of the test duel, away from both bases and their nodes.
const MIDDLE: Vec2 = Vec2::new(0.0, 0.0);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
    world
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds * HZ as f32) as u32 {
        step(world);
    }
}

fn deer(world: &mut World, at: Vec2) -> SimId {
    let def = world.get_resource::<GameData>().unwrap().resources["deer"].clone();
    resource::spawn(world, &def, Vec3::new(at.x, 0.0, at.y))
}

fn entity(world: &World, id: SimId) -> Option<Entity> {
    world.get_resource::<SimIndex>().unwrap().entity(id)
}

fn at(world: &World, id: SimId) -> Vec3 {
    let e = entity(world, id).expect("it stands");
    world.query::<&Transform>().get(e).unwrap().position
}

fn pose(world: &World, id: SimId) -> Pose {
    let e = entity(world, id).expect("it stands");
    world.query::<&Animal>().get(e).unwrap().pose()
}

fn strike(world: &mut World, id: SimId, from: Vec2, damage: f32) {
    let e = entity(world, id).unwrap();
    animal::strike(world, e, Vec3::new(from.x, 0.0, from.y), damage);
}

/// Whether building may go on the cell at `at`.
fn cell_free(world: &World, at: Vec3) -> bool {
    let grid = world.get_resource::<gizmo::rts::PlacementGrid>().unwrap();
    let (x, z) = grid.cell_at(at);
    grid.is_free(gizmo::rts::CellRect {
        x,
        z,
        width: 1,
        depth: 1,
    })
}

fn wander(world: &World) -> f32 {
    let data = world.get_resource::<GameData>().unwrap();
    data.resources["deer"].animal.clone().unwrap().wander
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
fn a_deer_grazes_and_wanders_about_its_place_and_holds_no_ground_on_its_feet() {
    let mut world = duel();
    let id = deer(&mut world, MIDDLE);
    let home = at(&world, id);
    let reach = wander(&world);
    let (mut farthest, mut walked) = (0.0_f32, false);
    for _ in 0..120 * HZ {
        step(&mut world);
        farthest = farthest.max(at(&world, id).distance(home));
        walked |= pose(&world, id) == Pose::Walking;
        // On its feet it does not keep anything from being built where it stands.
        assert!(cell_free(&world, at(&world, id)));
    }
    assert!(walked, "in two minutes it moved on from where it grazed");
    assert!(farthest > 0.5, "it went somewhere ({farthest} m)");
    assert!(
        farthest <= reach + 0.01,
        "it kept within {reach} m of its place ({farthest} m)"
    );
}

#[test]
fn a_blow_sends_it_running_away_and_the_next_fells_it_where_it_stops() {
    let mut world = duel();
    let id = deer(&mut world, MIDDLE);
    let flee = world.get_resource::<GameData>().unwrap().resources["deer"]
        .animal
        .clone()
        .unwrap()
        .flee;
    // Struck from the west: it runs east.
    strike(&mut world, id, MIDDLE - Vec2::X, 3.0);
    assert_eq!(pose(&world, id), Pose::Running);
    run(&mut world, 3.0);
    let stopped = at(&world, id);
    assert!(stopped.x >= flee * 0.9, "it ran east, {flee} m ({stopped})");
    assert_ne!(pose(&world, id), Pose::Running, "and stopped there");
    // A blow as hard as its hit points left: down, a node like any other.
    strike(&mut world, id, Vec2::new(stopped.x - 1.0, stopped.z), 3.0);
    assert_eq!(pose(&world, id), Pose::Down);
    let e = entity(&world, id).unwrap();
    assert!(!animal::alive(&world, e));
    run(&mut world, 30.0);
    assert_eq!(at(&world, id), stopped, "it lies where it fell");
    assert!(
        !cell_free(&world, stopped),
        "struck down, it holds its cell from building"
    );
    // Eaten, it gives the cell back.
    resource::take(&mut world, e, u64::MAX);
    assert!(entity(&world, id).is_none());
    assert!(cell_free(&world, stopped));
}

#[test]
fn a_deer_runs_aside_where_the_way_straight_away_is_blocked() {
    let mut world = duel();
    let id = deer(&mut world, MIDDLE);
    // A house just east of it, and the blow from the west.
    raise_for_test(&mut world, "house", ME, MIDDLE + Vec2::new(4.0, 0.0));
    strike(&mut world, id, MIDDLE - Vec2::X, 3.0);
    run(&mut world, 3.0);
    let stopped = at(&world, id);
    assert!(
        stopped.distance(Vec3::ZERO) >= 3.0,
        "it got away all the same ({stopped})"
    );
    let nav = world.get_resource::<gizmo::ai::NavGrid>().unwrap();
    assert!(
        nav.is_walkable(nav.world_to_grid(stopped)),
        "on open ground"
    );
}

#[test]
fn a_deer_walks_out_from_under_a_building_put_up_over_it() {
    let mut world = duel();
    let id = deer(&mut world, MIDDLE);
    raise_for_test(&mut world, "barracks", ME, MIDDLE);
    run(&mut world, 5.0);
    let now = at(&world, id);
    let nav = world.get_resource::<gizmo::ai::NavGrid>().unwrap();
    assert!(
        nav.is_walkable(nav.world_to_grid(now)),
        "it stands on open ground beside the barracks ({now})"
    );
}

/// A villager sent to hunt a deer on open ground, the town center far off; what the match is
/// after `seconds`.
fn hunt(seconds: f32) -> (World, SimId, SimId) {
    let mut world = duel();
    let id = deer(&mut world, MIDDLE);
    let villager = spawn_for_test(&mut world, "villager", ME, MIDDLE + Vec2::new(-8.0, 0.0));
    order(
        &mut world,
        CommandKind::Gather {
            units: vec![villager],
            node: id,
        },
    );
    run(&mut world, seconds);
    (world, id, villager)
}

#[test]
fn a_villager_runs_a_deer_down_strikes_it_down_and_carries_its_meat_home() {
    let (mut world, id, villager) = hunt(0.0);
    let start = at(&world, id);
    let food = |w: &World| w.get_resource::<Stocks>().unwrap().0[&ME].get(Resource::Food);
    let before = food(&world);
    let (mut ran, mut fell) = (false, None);
    for _ in 0..120 * HZ {
        step(&mut world);
        match entity(&world, id).map(|_| pose(&world, id)) {
            Some(Pose::Running) => ran = true,
            Some(Pose::Down) if fell.is_none() => fell = Some(at(&world, id)),
            _ => {}
        }
    }
    assert!(ran, "the first blow sent it running");
    let fell = fell.expect("the villager struck it down");
    assert!(
        fell.distance(start) >= 3.0,
        "it fell away from where it was first struck ({start} → {fell})"
    );
    let e = entity(&world, id).expect("not eaten in two minutes");
    let left = world.query::<&SimResource>().get(e).unwrap().remaining;
    let full = u64::from(world.get_resource::<GameData>().unwrap().resources["deer"].amount)
        * economy::MICRO;
    assert!(left < full, "it is being cut up");
    assert!(food(&world) > before, "and its meat was carried home");
    let v = entity(&world, villager).unwrap();
    assert!(matches!(
        world.query::<&Worker>().get(v).unwrap().task,
        Task::Gathering(n) | Task::ToNode(n) | Task::ToDrop { node: Some(n) } if n == id
    ));
}

#[test]
fn a_hunt_plays_the_same_twice() {
    let (a, ..) = hunt(60.0);
    let (b, ..) = hunt(60.0);
    assert_eq!(state_hash(&a), state_hash(&b));
}

#[test]
fn the_state_tells_where_a_deer_has_gone() {
    // Two matches the same but for one blow: their states differ.
    let mut a = duel();
    let mut b = duel();
    let (da, db) = (deer(&mut a, MIDDLE), deer(&mut b, MIDDLE));
    strike(&mut b, db, MIDDLE - Vec2::X, 1.0);
    let _ = da;
    run(&mut a, 2.0);
    run(&mut b, 2.0);
    assert_ne!(state_hash(&a), state_hash(&b));
}
