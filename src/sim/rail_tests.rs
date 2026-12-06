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
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel().with_nations(&[nation.into()])).expect("the test duel sets up");
    world.get_resource_mut::<Stocks>().unwrap().0.insert(ME, Stock::from_cost(Cost { food: 5_000, wood: 5_000, gold: 5_000 }));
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
        let found = index.iter().find_map(|(_, e)| buildings.get(e).filter(|b| b.owner == ME && b.kind == "town_center").and(transforms.get(e)).map(|t| t.position));
        found.unwrap()
    };
    let grid = world.get_resource::<PlacementGrid>().unwrap();
    let start = grid.cell_at(tc + Vec3::new(12.0, 0.0, 0.0));
    let cells: Vec<(i32, i32)> = (0..PIECES).map(|k| (start.0 + k, start.1)).collect();
    let centres = cells.iter().map(|&(x, z)| grid.centre_of(CellRect { x, z, width: 1, depth: 1 })).map(|c| Vec2::new(c.x, c.z)).collect();
    (cells, centres)
}

fn villagers(world: &World, n: usize) -> Vec<SimId> {
    world.query::<&SimUnit>().iter().filter(|u| u.owner == ME && u.kind == "villager").map(|u| u.id).take(n).collect()
}

fn order(world: &mut World, kind: CommandKind) {
    let step = world.get_resource::<SimClock>().unwrap().step;
    world.get_resource_mut::<CommandQueue>().unwrap().push(Command { player: ME, step, kind });
}

fn run(world: &mut World, steps: u32) {
    for _ in 0..steps {
        step(world);
    }
}

fn pieces(world: &World) -> Vec<Entity> {
    world.query::<(Entity, &SimBuilding)>().iter().filter(|(_, b)| b.kind == "wagon_rail").map(|(e, _)| e).collect()
}

/// What the line cost, wood and gold.
fn paid(world: &mut World) -> (u64, u64) {
    let before = world.get_resource::<Stocks>().unwrap().0[&ME];
    let (_, at) = line(world);
    let units = villagers(world, 4);
    order(world, CommandKind::BuildLine { units, building: "wagon_rail".into(), at });
    run(world, 1);
    let after = world.get_resource::<Stocks>().unwrap().0[&ME];
    ((before.wood - after.wood) / economy::MICRO, (before.gold - after.gold) / economy::MICRO)
}

#[test]
fn villagers_lay_a_rail_line_piece_by_piece_and_it_joins_end_to_end() {
    let mut world = world(Scenario::NATION, Age::Empire);
    assert_eq!(paid(&mut world), (4 * PIECES as u64, 2 * PIECES as u64), "4 wood and 2 gold every 2 m");
    assert_eq!(pieces(&world).len(), PIECES as usize, "a foundation on every cell");
    let (cells, centres) = line(&world);
    assert!(world.get_resource::<Rails>().unwrap().of(ME).is_none(), "no rail until a piece is finished");
    // Ten pieces of 6 s by four villagers: well within two minutes, the walk there included.
    run(&mut world, 120 * HZ);
    assert!(pieces(&world).iter().all(|&e| world.query::<&Construction>().get(e).is_none()), "every piece finished");
    let rails = world.get_resource::<Rails>().unwrap();
    let net = rails.of(ME).expect("the line laid");
    assert_eq!(net.route(cells[0], cells[cells.len() - 1]).map(|r| r.len()), Some(PIECES as usize), "end to end along it");
    assert!(rails.of(PlayerId(1)).is_none(), "the other player's network is their own");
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
    assert_eq!((wood * 100 / PIECES as u64, gold * 100 / PIECES as u64), (300, 150), "3 wood and 1.5 gold a piece: {wood} and {gold} for {PIECES}");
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
        *pieces.iter().find(|&&e| transforms.get(e).is_some_and(|t| grid.cell_at(t.position) == cells[4])).unwrap()
    };
    world.query_mut::<&mut Health>().get_mut(middle).unwrap().hp = 0.0;
    run(&mut world, 1);
    assert_eq!(pieces(&world).len(), PIECES as usize - 1, "gone");
    let net = world.get_resource::<Rails>().unwrap().of(ME).unwrap().clone();
    assert!(!net.has(cells[4]) && net.route(cells[0], cells[PIECES as usize - 1]).is_none(), "cut");
    let units = villagers(&world, 2);
    order(&mut world, CommandKind::BuildLine { units, building: "wagon_rail".into(), at: vec![centres[4]] });
    run(&mut world, 30 * HZ);
    let rails = world.get_resource::<Rails>().unwrap();
    assert!(rails.of(ME).unwrap().route(cells[0], cells[PIECES as usize - 1]).is_some(), "joined again");
}
