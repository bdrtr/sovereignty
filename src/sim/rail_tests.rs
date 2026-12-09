//! Wagon rails (design document, section 2: "Vagon Rayı — III — 4O+2A/2m — Yalnız Atlı Vagon gider;
//! parça başına 150 can"; England's mining tradition: "Vagon Rayı %25 ucuz"): laid by villagers as
//! a line from the empire age, a piece at a time; each finished piece joins its owner's rail
//! network; a piece destroyed cuts the line there.

use gizmo::ai::NavGrid;
use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use super::*;
use crate::data::{Age, Cost};

const ME: PlayerId = PlayerId(0);
/// How many pieces the line is: 20 m.
const PIECES: i32 = 10;

/// The test duel, its raids off, the first player playing `nation` in `age` with plenty in stock.
fn world(nation: &str, age: Age) -> World {
    let mut data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    // No region tax: what these tests count in the stock is what was carried home.
    data.rules.regions.tax = 0.0;
    data.rules.waves.clear();
    let mut world = World::new();
    setup(
        &mut world,
        data,
        &Scenario::test_duel().with_nations(&[nation.into()]),
    )
    .expect("the test duel sets up");
    world.get_resource_mut::<Stocks>().unwrap().0.insert(
        ME,
        Stock::from_cost(Cost {
            food: 5_000,
            wood: 5_000,
            gold: 5_000,
        }),
    );
    world.get_resource_mut::<Ages>().unwrap().0.insert(ME, age);
    world
}

/// The cells of a straight line of `PIECES` east from 12 m east of the first player's town
/// center, and their centres.
fn line(world: &World) -> (Vec<(i32, i32)>, Vec<Vec2>) {
    let tc = {
        let buildings = world.query::<&SimBuilding>();
        let transforms = world.query::<&Transform>();
        let index = world.get_resource::<SimIndex>().unwrap();
        let found = index.iter().find_map(|(_, e)| {
            buildings
                .get(e)
                .filter(|b| b.owner == ME && b.kind == "town_center")
                .and(transforms.get(e))
                .map(|t| t.position)
        });
        found.unwrap()
    };
    let grid = world.get_resource::<PlacementGrid>().unwrap();
    let start = grid.cell_at(tc + Vec3::new(12.0, 0.0, 0.0));
    let cells: Vec<(i32, i32)> = (0..PIECES).map(|k| (start.0 + k, start.1)).collect();
    let centres = cells
        .iter()
        .map(|&(x, z)| {
            grid.centre_of(CellRect {
                x,
                z,
                width: 1,
                depth: 1,
            })
        })
        .map(|c| Vec2::new(c.x, c.z))
        .collect();
    (cells, centres)
}

fn villagers(world: &World, n: usize) -> Vec<SimId> {
    world
        .query::<&SimUnit>()
        .iter()
        .filter(|u| u.owner == ME && u.kind == "villager")
        .map(|u| u.id)
        .take(n)
        .collect()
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

fn run(world: &mut World, steps: u32) {
    for _ in 0..steps {
        step(world);
    }
}

fn pieces(world: &World) -> Vec<Entity> {
    world
        .query::<(Entity, &SimBuilding)>()
        .iter()
        .filter(|(_, b)| b.kind == "wagon_rail")
        .map(|(e, _)| e)
        .collect()
}

/// What the line cost, wood and gold.
fn paid(world: &mut World) -> (u64, u64) {
    let before = world.get_resource::<Stocks>().unwrap().0[&ME];
    let (_, at) = line(world);
    let units = villagers(world, 4);
    order(
        world,
        CommandKind::BuildLine {
            units,
            building: "wagon_rail".into(),
            at,
        },
    );
    run(world, 1);
    let after = world.get_resource::<Stocks>().unwrap().0[&ME];
    (
        (before.wood - after.wood) / economy::MICRO,
        (before.gold - after.gold) / economy::MICRO,
    )
}

#[test]
fn villagers_lay_a_rail_line_piece_by_piece_and_it_joins_end_to_end() {
    let mut world = world(Scenario::NATION, Age::Empire);
    assert_eq!(
        paid(&mut world),
        (4 * PIECES as u64, 2 * PIECES as u64),
        "4 wood and 2 gold every 2 m"
    );
    assert_eq!(
        pieces(&world).len(),
        PIECES as usize,
        "a foundation on every cell"
    );
    let (cells, centres) = line(&world);
    assert!(
        world.get_resource::<Rails>().unwrap().of(ME).is_none(),
        "no rail until a piece is finished"
    );
    // Ten pieces of 6 s by four villagers: well within two minutes, the walk there included.
    run(&mut world, 120 * HZ);
    assert!(
        pieces(&world)
            .iter()
            .all(|&e| world.query::<&Construction>().get(e).is_none()),
        "every piece finished"
    );
    let rails = world.get_resource::<Rails>().unwrap();
    let net = rails.of(ME).expect("the line laid");
    assert_eq!(
        net.route(cells[0], cells[cells.len() - 1]).map(|r| r.len()),
        Some(PIECES as usize),
        "end to end along it"
    );
    assert!(
        rails.of(PlayerId(1)).is_none(),
        "the other player's network is their own"
    );
    // Walked over, as open ground, no faster.
    let nav = world.get_resource::<NavGrid>().unwrap();
    let middle = Vec3::new(centres[3].x, 0.0, centres[3].y);
    assert_eq!(nav.speed_at_world(middle), 1.0, "rails are no road");
    let hp = world.query::<&Health>().get(pieces(&world)[0]).unwrap().hp;
    assert_eq!(hp, 150.0, "150 a piece");
}

#[test]
fn england_lays_its_rails_a_quarter_cheaper() {
    let mut world = world("england", Age::Empire);
    let (wood, gold) = paid(&mut world);
    assert_eq!(
        (wood * 100 / PIECES as u64, gold * 100 / PIECES as u64),
        (300, 150),
        "3 wood and 1.5 gold a piece: {wood} and {gold} for {PIECES}"
    );
}

#[test]
fn rails_wait_for_the_empire_age() {
    let mut world = world(Scenario::NATION, Age::Kingdom);
    assert_eq!(paid(&mut world), (0, 0));
    assert!(pieces(&world).is_empty(), "not in the kingdom age");
}

/// A piece struck down: the line is cut there, and laid again it joins once more.
#[test]
fn a_rail_piece_destroyed_cuts_the_line() {
    let mut world = world(Scenario::NATION, Age::Empire);
    paid(&mut world);
    run(&mut world, 120 * HZ);
    let (cells, centres) = line(&world);
    let middle = {
        let grid = world.get_resource::<PlacementGrid>().unwrap();
        let pieces = pieces(&world);
        let transforms = world.query::<&Transform>();
        *pieces
            .iter()
            .find(|&&e| {
                transforms
                    .get(e)
                    .is_some_and(|t| grid.cell_at(t.position) == cells[4])
            })
            .unwrap()
    };
    world.query_mut::<&mut Health>().get_mut(middle).unwrap().hp = 0.0;
    run(&mut world, 1);
    assert_eq!(pieces(&world).len(), PIECES as usize - 1, "gone");
    let net = world
        .get_resource::<Rails>()
        .unwrap()
        .of(ME)
        .unwrap()
        .clone();
    assert!(
        !net.has(cells[4]) && net.route(cells[0], cells[PIECES as usize - 1]).is_none(),
        "cut"
    );
    let units = villagers(&world, 2);
    order(
        &mut world,
        CommandKind::BuildLine {
            units,
            building: "wagon_rail".into(),
            at: vec![centres[4]],
        },
    );
    run(&mut world, 30 * HZ);
    let rails = world.get_resource::<Rails>().unwrap();
    assert!(
        rails
            .of(ME)
            .unwrap()
            .route(cells[0], cells[PIECES as usize - 1])
            .is_some(),
        "joined again"
    );
}

/// Two finished stations of the first player's on one row east of its town center — one beside it
/// (writing to the main stock), one `apart` metres farther (a local store) — and a single line of
/// finished rail along their south sides, from the near one's west corner to the far one's east:
/// the line's two ends are their platforms. The stations' ids, and the line's cells.
fn line_between(world: &mut World, apart: f32) -> (SimId, SimId, Vec<(i32, i32)>) {
    let tc = town_center(world);
    let data = world.get_resource::<GameData>().unwrap().clone();
    let near_at = tc + Vec3::new(16.0, 0.0, 0.0);
    let (near, _) =
        building::spawn(world, &data.buildings["station"], ME, near_at).expect("open ground");
    let (far, _) = building::spawn(
        world,
        &data.buildings["station"],
        ME,
        near_at + Vec3::new(apart, 0.0, 0.0),
    )
    .expect("open ground");
    let (cells, centres) = {
        let grid = world.get_resource::<PlacementGrid>().unwrap();
        let rect = |id: SimId| {
            let e = world
                .get_resource::<SimIndex>()
                .unwrap()
                .entity(id)
                .unwrap();
            grid.footprint_at(world.query::<&Transform>().get(e).unwrap().position, (3, 3))
        };
        let (a, b) = (rect(near), rect(far));
        let cells: Vec<(i32, i32)> = (a.x..b.x + b.width as i32).map(|x| (x, a.z - 1)).collect();
        let centres: Vec<Vec3> = cells
            .iter()
            .map(|&(x, z)| {
                grid.centre_of(CellRect {
                    x,
                    z,
                    width: 1,
                    depth: 1,
                })
            })
            .collect();
        (cells, centres)
    };
    for c in centres {
        let e = building::spawn(world, &data.buildings["wagon_rail"], ME, c)
            .unwrap_or_else(|e| panic!("rail at {c}: {e:?}"))
            .1;
        rails::lay(world, e);
    }
    (near, far, cells)
}

fn town_center(world: &World) -> Vec3 {
    let buildings = world.query::<&SimBuilding>();
    let transforms = world.query::<&Transform>();
    let index = world.get_resource::<SimIndex>().unwrap();
    let found = index.iter().find_map(|(_, e)| {
        buildings
            .get(e)
            .filter(|b| b.owner == ME && b.kind == "town_center")
            .and(transforms.get(e))
            .map(|t| t.position)
    });
    found.unwrap()
}

fn entity(world: &World, id: SimId) -> Entity {
    world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap()
}

/// A horse wagon of the first player's out at `station`, as if trained there.
fn wagon(world: &mut World, station: SimId) -> (SimId, Entity) {
    rolling(world, station, "horse_wagon")
}

/// A unit of `kind` that runs on rails, the first player's, out at `station`.
fn rolling(world: &mut World, station: SimId, kind: &str) -> (SimId, Entity) {
    let def = world.get_resource::<GameData>().unwrap().units[kind].clone();
    let at = world
        .query::<&Transform>()
        .get(entity(world, station))
        .unwrap()
        .position;
    let id = unit::spawn(world, &def, ME, at);
    let e = entity(world, id);
    assert!(
        rails::board(world, ME, e, entity(world, station)),
        "the station has a platform"
    );
    (id, e)
}

fn fill(world: &mut World, station: SimId, gold: u64) {
    let e = entity(world, station);
    world.add_component(
        e,
        depot::Store {
            held: Stock {
                gold: gold * economy::MICRO,
                ..Stock::default()
            },
        },
    );
}

/// Whether `at` is on the line: over one of its cells, on the row's middle.
fn on_line(world: &World, cells: &[(i32, i32)], at: Vec3) -> bool {
    let grid = world.get_resource::<PlacementGrid>().unwrap();
    let c = grid.cell_at(at);
    cells.contains(&c)
        && (grid
            .centre_of(CellRect {
                x: c.0,
                z: c.1,
                width: 1,
                depth: 1,
            })
            .z
            - at.z)
            .abs()
            < 1e-3
}

#[test]
fn a_station_trains_its_wagon_onto_the_rails_and_without_rails_it_waits() {
    let mut world = world(Scenario::NATION, Age::Empire);
    let (near, _, cells) = line_between(&mut world, 40.0);
    let data = world.get_resource::<GameData>().unwrap().clone();
    let south = town_center(&world) + Vec3::new(0.0, 0.0, -24.0);
    let lone = building::spawn(&mut world, &data.buildings["station"], ME, south)
        .expect("open ground")
        .0;
    for station in [near, lone] {
        order(
            &mut world,
            CommandKind::Train {
                building: station,
                unit: "horse_wagon".into(),
            },
        );
    }
    run(&mut world, 31 * HZ);
    let wagons: Vec<Vec3> = {
        let units = world.query::<(&SimUnit, &Transform)>();
        units
            .iter()
            .filter(|(u, _)| u.kind == "horse_wagon")
            .map(|(_, t)| t.position)
            .collect()
    };
    assert_eq!(
        wagons.len(),
        1,
        "only the station with rails beside it lets its wagon out"
    );
    assert!(
        on_line(&world, &cells, wagons[0]),
        "out on the rails: {}",
        wagons[0]
    );
    assert!(
        world
            .get_resource::<Notices>()
            .unwrap()
            .latest(ME)
            .is_some_and(|n| n.kind == NoticeKind::NeedsRail),
        "the player is told why the other waits"
    );
}

/// A wagon given a route from the far station to the near one hauls what is there home along the
/// rails, every step on them; at about section 2's rate — 4.7 a second over 100 m, less the 3 s
/// it stands unloading, which the table leaves out.
#[test]
fn a_wagon_hauls_between_two_stations_along_the_rails_at_the_documents_rate() {
    let mut world = world(Scenario::NATION, Age::Empire);
    let (near, far, cells) = line_between(&mut world, 100.0);
    fill(&mut world, far, 1500);
    let (id, e) = wagon(&mut world, near);
    order(
        &mut world,
        CommandKind::Haul {
            units: vec![id],
            from: far,
            to: Some(near),
        },
    );
    let gold = |world: &World| world.get_resource::<Stocks>().unwrap().0[&ME].gold / economy::MICRO;
    let start = gold(&world);
    let (mut first, mut last, mut off) = (None, (0u32, start), 0);
    for s in 0..6 * 60 * HZ {
        step(&mut world);
        if !on_line(
            &world,
            &cells,
            world.query::<&Transform>().get(e).unwrap().position,
        ) {
            off += 1;
        }
        let g = gold(&world);
        if g > last.1 {
            first.get_or_insert((s, g));
            last = (s, g);
        }
    }
    assert_eq!(off, 0, "never off the rails");
    let (s0, g0) = first.expect("it delivered");
    let rate = (last.1 - g0) as f32 / ((last.0 - s0) as f32 / HZ as f32);
    assert!(
        (last.1 - start) % 150 == 0 && last.1 - start >= 1200,
        "loads of 150: {}",
        last.1 - start
    );
    assert!((4.0..=4.8).contains(&rate), "{rate} gold a second");
}

/// Two wagons on the one line, set off from its two ends to haul the same way: on the single line
/// one waits at its end for the other to come through; they never come nearer than the gap
/// between platforms; both deliver.
#[test]
fn two_wagons_on_a_single_line_never_meet() {
    let mut world = world(Scenario::NATION, Age::Empire);
    let (near, far, cells) = line_between(&mut world, 60.0);
    fill(&mut world, far, 1500);
    let (a, ea) = wagon(&mut world, near);
    let (b, eb) = wagon(&mut world, far);
    order(
        &mut world,
        CommandKind::Haul {
            units: vec![a, b],
            from: far,
            to: Some(near),
        },
    );
    let gap = world.get_resource::<GameData>().unwrap().rules.rail_gap;
    let (ends, mut closest) = ((cells[0], cells[cells.len() - 1]), f32::MAX);
    let before = world.get_resource::<Stocks>().unwrap().0[&ME].gold;
    for _ in 0..3 * 60 * HZ {
        step(&mut world);
        let (pa, pb) = (
            world.query::<&Transform>().get(ea).unwrap().position,
            world.query::<&Transform>().get(eb).unwrap().position,
        );
        let grid = world.get_resource::<PlacementGrid>().unwrap();
        let at_end = |p: Vec3| [ends.0, ends.1].contains(&grid.cell_at(p));
        if !at_end(pa) && !at_end(pb) {
            closest = closest.min(pa.distance(pb));
        }
    }
    let delivered = (world.get_resource::<Stocks>().unwrap().0[&ME].gold - before) / economy::MICRO;
    assert!(closest >= gap - 0.01, "{closest} m apart at the nearest");
    assert!(delivered >= 150 * 6, "both hauled: {delivered}");
}

/// Sent somewhere off the rails, a wagon runs to the rail nearest it and stops there; killed, it
/// leaves the line free.
#[test]
fn a_wagon_sent_off_the_rails_goes_to_the_nearest_rail() {
    let mut world = world(Scenario::NATION, Age::Empire);
    let (near, _, cells) = line_between(&mut world, 40.0);
    let (id, e) = wagon(&mut world, near);
    let target = world
        .get_resource::<PlacementGrid>()
        .unwrap()
        .centre_of(CellRect {
            x: cells[10].0,
            z: cells[10].1 - 6,
            width: 1,
            depth: 1,
        });
    order(
        &mut world,
        CommandKind::Move {
            units: vec![id],
            to: Vec2::new(target.x, target.z),
        },
    );
    run(&mut world, 15 * HZ);
    let at = world.query::<&Transform>().get(e).unwrap().position;
    assert_eq!(
        world.get_resource::<PlacementGrid>().unwrap().cell_at(at),
        cells[10],
        "on the rail nearest where it was sent"
    );
    world.query_mut::<&mut Health>().get_mut(e).unwrap().hp = 0.0;
    run(&mut world, 2);
    let (other, oe) = wagon(&mut world, near);
    order(
        &mut world,
        CommandKind::Move {
            units: vec![other],
            to: Vec2::new(target.x, target.z),
        },
    );
    run(&mut world, 15 * HZ);
    assert_eq!(
        world
            .get_resource::<PlacementGrid>()
            .unwrap()
            .cell_at(world.query::<&Transform>().get(oe).unwrap().position),
        cells[10],
        "the line free of the one gone"
    );
}

/// Two wagons sent from the two ends of a single line to the other: without the switch one waits
/// at its end for the other to come through; with it (section 7: "Tek hatta karşı yönden gelen
/// vagonlar birbirini beklemez") they pass on the line and both are through in the time of one.
#[test]
fn with_the_switch_wagons_pass_on_a_single_line() {
    let through = |switch: bool| {
        let mut world = world(Scenario::NATION, Age::Empire);
        if switch {
            tech::complete(&mut world, ME, "switch");
        }
        let (near, far, cells) = line_between(&mut world, 60.0);
        let (a, ea) = wagon(&mut world, near);
        let (b, eb) = wagon(&mut world, far);
        let centre = |world: &World, c: (i32, i32)| {
            let p = world
                .get_resource::<PlacementGrid>()
                .unwrap()
                .centre_of(CellRect {
                    x: c.0,
                    z: c.1,
                    width: 1,
                    depth: 1,
                });
            Vec2::new(p.x, p.z)
        };
        let (west, east) = (
            centre(&world, cells[0]),
            centre(&world, cells[cells.len() - 1]),
        );
        order(
            &mut world,
            CommandKind::Move {
                units: vec![a],
                to: east,
            },
        );
        order(
            &mut world,
            CommandKind::Move {
                units: vec![b],
                to: west,
            },
        );
        let arrived = |world: &World, e: Entity, to: Vec2| {
            let p = world.query::<&Transform>().get(e).unwrap().position;
            Vec2::new(p.x, p.z).distance(to) < 0.01
        };
        let mut steps = 0;
        while !(arrived(&world, ea, east) && arrived(&world, eb, west)) && steps < 60 * HZ {
            step(&mut world);
            steps += 1;
        }
        steps as f32 / HZ as f32
    };
    let (waiting, passing) = (through(false), through(true));
    // 66 m at 7 m/s: about 9.5 s for one.
    assert!(passing < 11.0, "they pass: both through in {passing} s");
    assert!(waiting > 18.0, "one after the other: {waiting} s");
}

#[test]
fn iron_rail_runs_wagons_at_nine() {
    let mut world = world(Scenario::NATION, Age::Sovereignty);
    assert_eq!(modifiers::unit_speed(&world, ME, "horse_wagon"), Some(7.0));
    tech::complete(&mut world, ME, "iron_rail");
    assert_eq!(
        modifiers::unit_speed(&world, ME, "horse_wagon"),
        Some(9.0),
        "7 → 9"
    );
    assert_eq!(
        modifiers::unit_speed(&world, ME, "ox_cart"),
        Some(2.0),
        "the ox cart's rails are no faster"
    );
    let (near, _, cells) = line_between(&mut world, 40.0);
    let (id, e) = wagon(&mut world, near);
    let end = world
        .get_resource::<PlacementGrid>()
        .unwrap()
        .centre_of(CellRect {
            x: cells[cells.len() - 1].0,
            z: cells[0].1,
            width: 1,
            depth: 1,
        });
    order(
        &mut world,
        CommandKind::Move {
            units: vec![id],
            to: Vec2::new(end.x, end.z),
        },
    );
    run(&mut world, 2 * HZ);
    let p = world.query::<&Transform>().get(e).unwrap().position;
    let start = world
        .get_resource::<PlacementGrid>()
        .unwrap()
        .centre_of(CellRect {
            x: cells[0].0,
            z: cells[0].1,
            width: 1,
            depth: 1,
        });
    assert!(
        (p.x - start.x - 18.0).abs() < 0.5,
        "18 m in 2 s: {}",
        p.x - start.x
    );
}

/// Axle grease (section 7: "Kâğnı +%15 hız") is the ox cart's, not every carrier's.
#[test]
fn axle_grease_is_the_ox_carts_alone() {
    let mut world = world(Scenario::NATION, Age::Empire);
    tech::complete(&mut world, ME, "axle_grease");
    assert!((modifiers::unit_speed(&world, ME, "ox_cart").unwrap() - 2.3).abs() < 1e-4);
    assert_eq!(modifiers::unit_speed(&world, ME, "horse_wagon"), Some(7.0));
}

/// The locomotive (section 2): loads of 400 at 14 m/s, 5 wood from the main stock each trip, and
/// with no wood in it, it waits at its source.
#[test]
fn a_locomotive_hauls_four_hundred_a_trip_and_burns_five_wood_each() {
    let mut world = world(Scenario::NATION, Age::Industrial);
    let (near, far, cells) = line_between(&mut world, 100.0);
    fill(&mut world, far, 1500);
    let (id, e) = rolling(&mut world, near, "steam_locomotive");
    let stock = |world: &World| world.get_resource::<Stocks>().unwrap().0[&ME];
    let set_wood = |world: &mut World, wood: u64| {
        world
            .get_resource_mut::<Stocks>()
            .unwrap()
            .0
            .get_mut(&ME)
            .unwrap()
            .wood = wood * economy::MICRO
    };
    set_wood(&mut world, 0);
    order(
        &mut world,
        CommandKind::Haul {
            units: vec![id],
            from: far,
            to: Some(near),
        },
    );
    let start = stock(&world).gold;
    run(&mut world, 60 * HZ);
    assert_eq!(
        stock(&world).gold,
        start,
        "no wood, no trip: it waits at the far station"
    );
    set_wood(&mut world, 10);
    let mut off = 0;
    for _ in 0..90 * HZ {
        step(&mut world);
        if !on_line(
            &world,
            &cells,
            world.query::<&Transform>().get(e).unwrap().position,
        ) {
            off += 1;
        }
    }
    assert_eq!(off, 0, "never off the rails");
    assert_eq!(
        (stock(&world).gold - start) / economy::MICRO,
        800,
        "two loads of 400, then the wood ran out"
    );
    assert_eq!(stock(&world).wood, 0, "5 wood a trip");
    // With wood: section 2's "about 23 a second over the same 100 m" (the platforms' ends being a
    // little nearer than the stations' 100 m, as for the horse wagon).
    set_wood(&mut world, 1000);
    let (mut first, mut last) = (None, (0u32, 0u64));
    for s in 0..120 * HZ {
        step(&mut world);
        let g = stock(&world).gold / economy::MICRO;
        if g > last.1 {
            first.get_or_insert((s, g));
            last = (s, g);
        }
    }
    let (s0, g0) = first.expect("it delivered");
    let rate = (last.1 - g0) as f32 / ((last.0 - s0) as f32 / HZ as f32);
    assert!((20.0..=24.0).contains(&rate), "{rate} gold a second");
}

/// A scenario puts wagons on the map: one beside its owner's rails stands on the piece nearest and
/// runs along them when sent; one whose owner has no rails is left out.
#[test]
fn a_scenarios_wagon_stands_on_its_owners_rails() {
    let data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    let mut scenario = Scenario::test_duel();
    scenario.buildings = (0..PIECES)
        .map(|i| PlacedBuilding {
            player: ME,
            kind: "wagon_rail".into(),
            at: Vec2::new(-9.0 + 2.0 * i as f32, 11.0),
        })
        .collect();
    scenario.units = vec![
        PlacedUnit {
            player: ME,
            kind: "horse_wagon".into(),
            at: Vec2::new(-9.0, 14.0),
        },
        PlacedUnit {
            player: PlayerId(1),
            kind: "horse_wagon".into(),
            at: Vec2::new(0.0, 14.0),
        },
    ];
    let mut world = World::new();
    setup(&mut world, data, &scenario).expect("it sets up");
    let wagons: Vec<SimId> = world
        .query::<&SimUnit>()
        .iter()
        .filter(|u| u.kind == "horse_wagon")
        .map(|u| u.id)
        .collect();
    assert_eq!(
        wagons.len(),
        1,
        "the second player's, with no rails, left out"
    );
    let e = entity(&world, wagons[0]);
    let cell = |world: &World, at: Vec2| {
        world
            .get_resource::<PlacementGrid>()
            .unwrap()
            .cell_at(Vec3::new(at.x, 0.0, at.y))
    };
    let at = |world: &World| world.query::<&Transform>().get(e).unwrap().position;
    let first = cell(&world, Vec2::new(-9.0, 11.0));
    assert_eq!(
        world
            .get_resource::<PlacementGrid>()
            .unwrap()
            .cell_at(at(&world)),
        first,
        "on the piece nearest where it was put"
    );
    order(
        &mut world,
        CommandKind::Move {
            units: wagons.clone(),
            to: Vec2::new(9.0, 11.0),
        },
    );
    run(&mut world, 10 * HZ);
    let last = cell(&world, Vec2::new(9.0, 11.0));
    assert_eq!(
        world
            .get_resource::<PlacementGrid>()
            .unwrap()
            .cell_at(at(&world)),
        last,
        "run along the rails to the other end"
    );
}
