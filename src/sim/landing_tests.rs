//! Landing (design document, section 7): units board a transport from the shore, it comes
//! alongside another shore and puts ten ashore in five seconds; if it sinks loaded, those aboard
//! die.

use gizmo::ai::{NavGrid, Surface};
use gizmo::prelude::*;

use super::garrison::Garrison;
use super::map::MapSpec;
use super::*;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// The coast duel without its raids.
fn coast() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::coast_duel()).expect("the coast duel sets up");
    world
}

fn shore(z: f32) -> f32 {
    MapSpec::COAST.sea.unwrap().shore_at(z)
}

fn put(world: &mut World, kind: &str, owner: PlayerId, x: f32, z: f32) -> (SimId, Entity) {
    let def = world.get_resource::<GameData>().unwrap().units[kind].clone();
    let id = unit::spawn(world, &def, owner, Vec3::new(x, 0.0, z));
    (
        id,
        world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(id)
            .unwrap(),
    )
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

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds * HZ as f32) as u32 {
        step(world);
    }
}

fn aboard(world: &World, ship: Entity) -> Vec<SimId> {
    world
        .query::<&Garrison>()
        .get(ship)
        .map_or(Vec::new(), |g| g.0.iter().map(|s| s.id).collect())
}

fn on_map(world: &World, id: SimId) -> Option<Vec3> {
    let e = world.get_resource::<SimIndex>().unwrap().entity(id)?;
    world.query::<&Transform>().get(e).map(|t| t.position)
}

/// Eleven soldiers on the shore at z = 0 and a transport off it; the first ten ordered aboard.
fn loaded() -> (World, SimId, Entity, Vec<SimId>, SimId) {
    let mut world = coast();
    let (ship, ship_e) = put(&mut world, "transport", ME, shore(0.0) + 5.0, 0.0);
    let soldiers: Vec<SimId> = (0..11)
        .map(|i| {
            put(
                &mut world,
                "militia",
                ME,
                shore(0.0) - 6.0 - (i / 4) as f32 * 1.5,
                (i % 4) as f32 * 1.5 - 2.0,
            )
            .0
        })
        .collect();
    let (ten, eleventh) = (soldiers[..10].to_vec(), soldiers[10]);
    order(
        &mut world,
        CommandKind::Board {
            units: soldiers.clone(),
            transport: ship,
        },
    );
    run(&mut world, 15.0);
    (world, ship, ship_e, ten, eleventh)
}

#[test]
fn ten_board_a_transport_from_the_shore_and_the_eleventh_stays() {
    let (world, _, ship_e, ten, eleventh) = loaded();
    let mut inside = aboard(&world, ship_e);
    inside.sort();
    assert_eq!(inside.len(), 10, "a full hold: {inside:?}");
    assert!(
        ten.iter()
            .chain([&eleventh])
            .filter(|id| inside.contains(id))
            .count()
            == 10
    );
    let left: Vec<SimId> = ten
        .iter()
        .chain([&eleventh])
        .copied()
        .filter(|id| !inside.contains(id))
        .collect();
    assert_eq!(left.len(), 1, "one left over");
    let p = on_map(&world, left[0]).expect("the one left over is still on the map");
    assert_eq!(
        MapSpec::COAST.surface_at(p.x, p.z),
        Surface::Land,
        "and on land: {p}"
    );
    // Those aboard are still theirs: the population counts them.
    let militia = world.get_resource::<GameData>().unwrap().units["militia"].pop;
    let start = economy::population(&coast(), ME).used;
    assert_eq!(
        economy::population(&world, ME).used,
        start + 1 + 11 * militia,
        "the ship and all eleven"
    );
}

#[test]
fn a_loaded_transport_puts_ten_ashore_in_five_seconds() {
    let (mut world, ship, ship_e, _, _) = loaded();
    let inside = aboard(&world, ship_e);
    // Twenty metres up the coast, a point on land past the beach.
    let to = Vec2::new(shore(20.0) - 4.0, 20.0);
    order(
        &mut world,
        CommandKind::Unload {
            units: vec![ship],
            at: to,
        },
    );
    let mut first = None;
    let mut last = None;
    for k in 0..40 * HZ {
        step(&mut world);
        let n = aboard(&world, ship_e).len();
        if n < 10 && first.is_none() {
            first = Some(k);
        }
        if n == 0 {
            last = Some(k);
            break;
        }
        let p = world.query::<&Transform>().get(ship_e).unwrap().position;
        assert_ne!(
            MapSpec::COAST.surface_at(p.x, p.z),
            Surface::Land,
            "the ship stays afloat: {p}"
        );
    }
    let (first, last) = (
        first.expect("someone landed"),
        last.expect("everyone landed"),
    );
    let seconds = (last - first) as f32 / HZ as f32;
    assert!(
        (4.0..=5.0).contains(&seconds),
        "ten ashore over five seconds: the last {seconds} s after the first"
    );
    for id in &inside {
        let p = on_map(&world, *id).unwrap_or_else(|| panic!("{id:?} is back on the map"));
        assert_eq!(
            MapSpec::COAST.surface_at(p.x, p.z),
            Surface::Land,
            "{id:?} ashore: {p}"
        );
        assert!(
            Vec2::new(p.x, p.z).distance(to) < 12.0,
            "{id:?} landed near the point: {p}"
        );
    }
}

#[test]
fn a_hurt_unit_lands_as_hurt_as_it_boarded() {
    let mut world = coast();
    let (ship, ship_e) = put(&mut world, "transport", ME, shore(0.0) + 4.0, 0.0);
    let (soldier, e) = put(&mut world, "militia", ME, shore(0.0) - 3.0, 0.0);
    world.query_mut::<&mut Health>().get_mut(e).unwrap().hp = 17.0;
    order(
        &mut world,
        CommandKind::Board {
            units: vec![soldier],
            transport: ship,
        },
    );
    run(&mut world, 5.0);
    assert_eq!(aboard(&world, ship_e), vec![soldier]);
    order(
        &mut world,
        CommandKind::Unload {
            units: vec![ship],
            at: Vec2::new(shore(0.0) - 5.0, 0.0),
        },
    );
    run(&mut world, 5.0);
    let e = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(soldier)
        .expect("ashore again");
    assert_eq!(world.query::<&Health>().get(e).unwrap().hp, 17.0);
}

#[test]
fn a_transport_sunk_loaded_takes_its_units_down_with_it() {
    let (mut world, _, ship_e, ten, eleventh) = loaded();
    let inside = aboard(&world, ship_e);
    let before = economy::population(&world, ME).used;
    // The one left ashore goes inland, out of the galleys' reach (they shoot the shore too).
    let ashore: Vec<SimId> = ten
        .into_iter()
        .chain([eleventh])
        .filter(|id| !inside.contains(id))
        .collect();
    order(
        &mut world,
        CommandKind::Move {
            units: ashore,
            to: Vec2::new(shore(0.0) - 30.0, 0.0),
        },
    );
    let at = world.query::<&Transform>().get(ship_e).unwrap().position;
    // Two enemy galleys beside it.
    put(&mut world, "galley", THEM, at.x + 3.0, at.z + 2.0);
    put(&mut world, "galley", THEM, at.x + 3.0, at.z - 2.0);
    run(&mut world, 60.0);
    assert!(world.live(ship_e).is_none(), "the transport sank");
    for id in inside {
        assert!(on_map(&world, id).is_none(), "{id:?} went down with it");
    }
    let militia = world.get_resource::<GameData>().unwrap().units["militia"].pop;
    assert_eq!(
        economy::population(&world, ME).used,
        before - 1 - 10 * militia,
        "the ship and its ten are gone from the population"
    );
}

/// A lake inland, its bank the shore nearest the point: the ship at sea has no way onto it, and
/// lands its units on the coast, the nearest of its own water's shore, for them to walk on from.
/// (Until 2026-12-11 it was sent to the lake, found no route and stayed where it was.)
#[test]
fn a_transport_sent_inland_by_a_lake_lands_on_its_own_water() {
    let (mut world, ship, ship_e, _, _) = loaded();
    let inside = aboard(&world, ship_e);
    let lake = Vec2::new(shore(0.0) - 22.0, 0.0);
    {
        let mut nav = world.get_resource_mut::<NavGrid>().unwrap();
        for dx in -2..=2 {
            for dz in -2..=2 {
                let at = Vec3::new(lake.x + dx as f32 * 2.0, 0.0, dz as f32 * 2.0);
                nav.set_surface_world(at, Surface::Deep);
            }
        }
    }
    reach::ground_changed(&mut world);
    run(&mut world, 0.1);
    let to = |x: f32| Vec3::new(x, 0.0, 0.0);
    assert!(
        !reach::can_get_to(&world, ship_e, to(lake.x)),
        "no way onto the lake"
    );
    assert!(
        reach::can_get_to(&world, ship_e, to(shore(0.0) - 3.0)),
        "nor is the coast out of its reach"
    );
    order(
        &mut world,
        CommandKind::Unload {
            units: vec![ship],
            at: lake - Vec2::new(6.0, 0.0),
        },
    );
    run(&mut world, 30.0);
    assert!(aboard(&world, ship_e).is_empty(), "everyone landed");
    for id in inside {
        let p = on_map(&world, id).unwrap_or_else(|| panic!("{id:?} is back on the map"));
        assert!(
            (0.0..10.0).contains(&(shore(p.z) - p.x)),
            "{id:?} ashore on the coast: {p}"
        );
    }
}
