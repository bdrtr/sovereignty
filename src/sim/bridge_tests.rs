//! Bridges (design document, section 2: "Köprü … Nehri geçer, yol ağının parçasıdır; 1.200 can"):
//! laid by villagers from one bank of the river to the other, walked across, sailed under, part of
//! the road network; destroyed, the water comes back and those on it step ashore.

use gizmo::ai::{NavGrid, Surface};
use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use super::*;
use crate::data::{Age, Cost};
use crate::grid::CELL_SIZE;

const ME: PlayerId = PlayerId(0);

/// The river duel, its raids off, the first player in the kingdom age with plenty in stock.
fn river() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    // No region tax: what these tests count in the stock is what was carried home.
    data.rules.regions.tax = 0.0;
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::river_duel()).expect("the river duel sets up");
    world.get_resource_mut::<Stocks>().unwrap().0.insert(
        ME,
        Stock::from_cost(Cost {
            food: 5_000,
            wood: 5_000,
            gold: 5_000,
        }),
    );
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Kingdom);
    world
}

fn middle(x: f32) -> f32 {
    map::MapSpec::RIVER.river.as_ref().unwrap().middle_at(x)
}

/// The bridge a drag across the river at `x` lays: where it stands and its size, metres.
fn crossing(world: &World, x: f32) -> (Vec2, Vec2) {
    let grid = world.get_resource::<PlacementGrid>().unwrap();
    let cell = |z: f32| grid.cell_at(Vec3::new(x, 0.0, z));
    let rect = grid.span(cell(-12.0), cell(16.0), 2, 6);
    let c = grid.centre_of(rect);
    (
        Vec2::new(c.x, c.z),
        Vec2::new(rect.width as f32, rect.depth as f32) * CELL_SIZE,
    )
}

fn entity(world: &World, id: SimId) -> Entity {
    world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap()
}

/// A finished bridge of the first player's across the river at `x`.
fn bridge(world: &mut World, x: f32) -> Entity {
    let (at, size) = crossing(world, x);
    let def = world.get_resource::<GameData>().unwrap().buildings["bridge"].clone();
    let e = building::spawn_sized(world, &def, ME, Vec3::new(at.x, 0.0, at.y), Some(size))
        .expect("across the river")
        .1;
    super::bridge::open(world, e);
    e
}

fn put(world: &mut World, kind: &str, x: f32, z: f32) -> (SimId, Entity) {
    let def = world.get_resource::<GameData>().unwrap().units[kind].clone();
    let id = unit::spawn(world, &def, ME, Vec3::new(x, 0.0, z));
    (id, entity(world, id))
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

fn at(world: &World, e: Entity) -> Vec3 {
    world.query::<&Transform>().get(e).unwrap().position
}

fn ground(world: &World, p: Vec3) -> Surface {
    world.get_resource::<NavGrid>().unwrap().surface_at_world(p)
}

fn bridges(world: &World) -> Vec<Entity> {
    world
        .query::<(Entity, &SimBuilding)>()
        .iter()
        .filter(|(_, b)| b.kind == "bridge")
        .map(|(e, _)| e)
        .collect()
}

#[test]
fn villagers_lay_a_bridge_and_a_soldier_crosses_it_rather_than_go_round_by_the_ford() {
    let mut world = river();
    let villagers: Vec<SimId> = world
        .query::<&SimUnit>()
        .iter()
        .filter(|u| u.owner == ME && u.kind == "villager")
        .map(|u| u.id)
        .take(3)
        .collect();
    let (spot, size) = crossing(&world, 20.0);
    let before = world.get_resource::<Stocks>().unwrap().0[&ME];
    order(
        &mut world,
        CommandKind::BuildSpan {
            units: villagers,
            building: "bridge".into(),
            at: spot,
            size,
        },
    );
    run(&mut world, 1);
    let paid = world.get_resource::<Stocks>().unwrap().0[&ME];
    assert_eq!(
        (
            (before.wood - paid.wood) / economy::MICRO,
            (before.gold - paid.gold) / economy::MICRO
        ),
        (150, 75),
        "once for the whole bridge"
    );
    let site = bridges(&world)[0];
    assert_eq!(
        world.query::<&SimBuilding>().get(site).unwrap().footprint,
        size,
        "as long as the crossing"
    );
    assert_eq!(
        ground(&world, Vec3::new(spot.x, 0.0, middle(spot.x))),
        Surface::Shallow,
        "water until it is finished"
    );
    run(&mut world, 90 * HZ);
    assert!(
        world
            .query::<&construction::Construction>()
            .get(site)
            .is_none(),
        "built from the bank"
    );
    assert_eq!(
        ground(&world, Vec3::new(spot.x, 0.0, middle(spot.x))),
        Surface::Ford,
        "walked over now"
    );

    let (soldier, e) = put(&mut world, "militia", spot.x, -16.0);
    order(
        &mut world,
        CommandKind::Move {
            units: vec![soldier],
            to: Vec2::new(spot.x, 16.0),
        },
    );
    let mut over = 0;
    for _ in 0..30 * HZ {
        step(&mut world);
        let p = at(&world, e);
        if (p.z - middle(p.x)).abs() < 4.0 {
            assert!((p.x - spot.x).abs() < 2.0, "on the bridge, not wading: {p}");
            over += 1;
        }
    }
    assert!(over > 0, "it went over the river");
    assert!(
        at(&world, e).distance(Vec3::new(spot.x, 0.0, 16.0)) < 2.0,
        "across in 30 s: {}",
        at(&world, e)
    );
}

#[test]
fn a_boat_sails_under_a_bridge() {
    let mut world = river();
    bridge(&mut world, 20.0);
    let (boat, e) = put(&mut world, "transport", 6.0, middle(6.0));
    order(
        &mut world,
        CommandKind::Move {
            units: vec![boat],
            to: Vec2::new(34.0, middle(34.0)),
        },
    );
    run(&mut world, 30 * HZ);
    assert!(
        at(&world, e).distance(Vec3::new(34.0, 0.0, middle(34.0))) < 3.0,
        "under it and on: {}",
        at(&world, e)
    );
}

#[test]
fn a_bridge_destroyed_gives_the_water_back_and_who_was_on_it_steps_ashore() {
    let mut world = river();
    let b = bridge(&mut world, 20.0);
    let over = Vec3::new(20.0, 0.0, middle(20.0));
    let (_, e) = put(&mut world, "militia", 20.0, middle(20.0) + 1.0);
    world.query_mut::<&mut Health>().get_mut(b).unwrap().hp = 0.0;
    run(&mut world, 1);
    assert!(bridges(&world).is_empty(), "gone");
    assert_eq!(ground(&world, over), Surface::Shallow, "water again");
    let p = at(&world, e);
    assert_eq!(ground(&world, p), Surface::Land, "ashore: {p}");
    assert!(
        p.z > middle(20.0) && (p.x - 20.0).abs() < 2.0,
        "onto the nearer bank, where it stood across: {p}"
    );
}

#[test]
fn a_bridge_goes_only_from_bank_to_bank_as_wide_as_it_is_and_from_the_kingdom_age() {
    let mut world = river();
    let villager = world
        .query::<&SimUnit>()
        .iter()
        .find(|u| u.owner == ME && u.kind == "villager")
        .unwrap()
        .id;
    let (spot, size) = crossing(&world, 20.0);
    let lay = |world: &mut World, at: Vec2, size: Vec2| {
        order(
            world,
            CommandKind::BuildSpan {
                units: vec![villager],
                building: "bridge".into(),
                at,
                size,
            },
        );
        run(world, 1);
        bridges(world).len()
    };
    assert_eq!(
        lay(&mut world, Vec2::new(20.0, 30.0), size),
        0,
        "on dry land"
    );
    assert_eq!(
        lay(&mut world, spot, size + Vec2::new(2.0, 0.0)),
        0,
        "wider than a bridge"
    );
    assert_eq!(
        lay(&mut world, spot, Vec2::new(size.x, size.y - 4.0)),
        0,
        "short of the far bank"
    );
    assert_eq!(
        lay(
            &mut world,
            spot + Vec2::new(0.0, 0.0),
            Vec2::new(size.x, size.y)
        ),
        1,
        "across"
    );
    // A house where a bridge should go is not a bridge.
    order(
        &mut world,
        CommandKind::BuildSpan {
            units: vec![villager],
            building: "house".into(),
            at: Vec2::new(-20.0, 30.0),
            size: Vec2::new(4.0, 4.0),
        },
    );
    run(&mut world, 1);
    assert_eq!(
        world
            .query::<&SimBuilding>()
            .iter()
            .filter(|b| b.kind == "house" && b.owner == ME)
            .count(),
        0
    );
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Tribal);
    let (other, other_size) = crossing(&world, -20.0);
    assert_eq!(
        lay(&mut world, other, other_size),
        1,
        "not before the kingdom age"
    );
}

/// The river's one ford under deep water: its banks are two lands.
fn part_the_banks(world: &mut World) {
    let mut nav = world.get_resource_mut::<NavGrid>().unwrap();
    for x in -40..40 {
        for z in -40..40 {
            let cell = Vec3::new(x as f32 * 2.0 + 1.0, 0.0, z as f32 * 2.0 + 1.0);
            if nav.surface_at_world(cell) == Surface::Ford {
                nav.set_surface_world(cell, Surface::Deep);
            }
        }
    }
    drop(nav);
    reach::ground_changed(world);
}

/// Sent across a river with no crossing, a soldier goes to its bank and waits there, where it used
/// to stay where it stood; one of the same order already across goes on to the point.
#[test]
fn with_no_way_over_a_soldier_goes_to_the_bank_and_the_one_across_goes_on() {
    let mut world = river();
    part_the_banks(&mut world);
    let (here, here_e) = put(&mut world, "militia", 20.0, -24.0);
    let (across, across_e) = put(&mut world, "militia", 10.0, 24.0);
    order(
        &mut world,
        CommandKind::Move {
            units: vec![here, across],
            to: Vec2::new(20.0, 14.0),
        },
    );
    run(&mut world, 30 * HZ);
    let p = at(&world, here_e);
    assert_eq!(ground(&world, p), Surface::Land, "dry: {p}");
    assert!(
        p.z < middle(p.x) && middle(p.x) - p.z < 8.0 && (p.x - 20.0).abs() < 6.0,
        "on its own bank, nearest the point: {p}"
    );
    assert!(
        at(&world, across_e).distance(Vec3::new(20.0, 0.0, 14.0)) < 2.0,
        "the other at the point: {}",
        at(&world, across_e)
    );
}

/// A worker takes its load to a drop-off it can walk to, though one over the river is nearer.
/// (Until 2026-12-11 it made for the nearer, found no route and stood there with its load.)
#[test]
fn a_load_goes_to_the_drop_off_on_the_worker_s_own_bank() {
    let mut world = river();
    part_the_banks(&mut world);
    let home = world
        .query::<(&SimBuilding, &Transform)>()
        .iter()
        .find(|(b, _)| b.owner == ME && b.kind == "town_center")
        .map(|(_, t)| t.position)
        .unwrap();
    let side = (home.z - middle(home.x)).signum();
    // A tree by the water of that bank, and a lumber camp right over it.
    let data = world.get_resource::<GameData>().unwrap().clone();
    let stands = Vec3::new(home.x, 0.0, middle(home.x) + side * 13.0);
    let tree = resource::spawn(&mut world, &data.resources["tree"], stands);
    let camp = (4..12)
        .map(|k| middle(stands.x) - side * 2.0 * k as f32)
        .find_map(|z| {
            let at = Vec3::new(stands.x, 0.0, z);
            building::spawn(&mut world, &data.buildings["lumber_camp"], ME, at).ok()
        })
        .expect("room for a camp over the river");
    let camp = at(&world, camp.1);
    assert!(
        camp.distance(stands) < home.distance(stands),
        "the camp over the river is the nearer: {camp}, {home} from {stands}"
    );
    let (villager, _) = put(&mut world, "villager", stands.x, stands.z + side * 3.0);
    order(
        &mut world,
        CommandKind::Gather {
            units: vec![villager],
            node: tree,
        },
    );
    let wood = |world: &World| world.get_resource::<Stocks>().unwrap().0[&ME].wood;
    let before = wood(&world);
    run(&mut world, 150 * HZ);
    assert!(wood(&world) > before, "its wood came home");
}

/// An order given the moment the bridge opens is read by the ground as it then is.
#[test]
fn a_bridge_just_open_is_crossed_at_once() {
    let mut world = river();
    part_the_banks(&mut world);
    let (soldier, e) = put(&mut world, "militia", 20.0, -16.0);
    // Past the first step, which labels every match's ground.
    run(&mut world, 7);
    bridge(&mut world, 20.0);
    order(
        &mut world,
        CommandKind::Move {
            units: vec![soldier],
            to: Vec2::new(20.0, 16.0),
        },
    );
    run(&mut world, 30 * HZ);
    assert!(
        at(&world, e).distance(Vec3::new(20.0, 0.0, 16.0)) < 2.0,
        "across: {}",
        at(&world, e)
    );
}

/// A granary across the river, joined by stone road and the bridge to the town center: connected.
#[test]
fn a_bridge_carries_the_road_network_over_the_river() {
    let mut world = river();
    let x = 1.0;
    let (spot, size) = crossing(&world, x);
    let def = world.get_resource::<GameData>().unwrap().buildings.clone();
    let b = building::spawn_sized(
        &mut world,
        &def["bridge"],
        ME,
        Vec3::new(spot.x, 0.0, spot.y),
        Some(size),
    )
    .unwrap()
    .1;
    super::bridge::open(&mut world, b);
    let granary = building::spawn(&mut world, &def["granary"], ME, Vec3::new(x, 0.0, -18.0))
        .unwrap()
        .0;
    let (bridge_cells, granary_cells, centre_cells) = {
        let grid = world.get_resource::<PlacementGrid>().unwrap();
        let rect = |e: Entity| {
            let (bb, t) = world
                .query::<(&SimBuilding, &Transform)>()
                .get(e)
                .map(|(bb, t)| (bb.clone(), t.position))
                .unwrap();
            grid.footprint_at(
                t,
                (
                    (bb.footprint.x / CELL_SIZE) as u32,
                    (bb.footprint.y / CELL_SIZE) as u32,
                ),
            )
        };
        let centre = world
            .query::<(Entity, &SimBuilding)>()
            .iter()
            .find(|(_, bb)| bb.owner == ME && bb.kind == "town_center")
            .unwrap()
            .0;
        (rect(b), rect(entity(&world, granary)), rect(centre))
    };
    // Stone road down the bridge's first lane: from the town center to the bridge, and from the
    // bridge to the granary.
    let lane = bridge_cells.x;
    let road: Vec<i32> = (bridge_cells.z + bridge_cells.depth as i32..centre_cells.z)
        .chain(granary_cells.z + granary_cells.depth as i32..bridge_cells.z)
        .collect();
    let centres: Vec<Vec3> = {
        let grid = world.get_resource::<PlacementGrid>().unwrap();
        road.iter()
            .map(|&z| {
                grid.centre_of(CellRect {
                    x: lane,
                    z,
                    width: 1,
                    depth: 1,
                })
            })
            .collect()
    };
    for c in centres {
        building::spawn(&mut world, &def["stone_road"], ME, c)
            .unwrap_or_else(|e| panic!("road at {c}: {e:?}"));
    }
    run(&mut world, 1);
    assert!(
        world
            .get_resource::<roads::Depots>()
            .unwrap()
            .connected
            .contains(&granary),
        "joined over the bridge"
    );
    world.query_mut::<&mut Health>().get_mut(b).unwrap().hp = 0.0;
    // Gone at the end of one step; the network sorted again at the start of the next.
    run(&mut world, 2);
    assert!(
        !world
            .get_resource::<roads::Depots>()
            .unwrap()
            .connected
            .contains(&granary),
        "cut off with it"
    );
}

fn run(world: &mut World, steps: u32) {
    for _ in 0..steps {
        step(world);
    }
}
