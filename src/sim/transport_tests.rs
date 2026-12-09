//! How fast gold comes home from a mine 100 m away, by each way of bringing it (design document,
//! section 2, "Fark ne kadar büyük?"): a villager on open ground, a villager on a stone road, an ox
//! cart on a stone road. Measured over ten minutes of a match, after the first delivery.
//!
//! The document's table counts only the journey and 3 s of loading: 0.11, 0.16 and 1.0 gold a
//! second. A villager also has to dig its 10 gold (33 s at 0.3 a second), so it brings less than
//! the table; the cart hauls from a granary kept full beside the mine, as the table means. Measured
//! from the first delivery to the last within ten minutes, so whole trips are counted.

use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use super::*;
use crate::data::Resource;
use crate::sim::economy::MICRO;

/// The ways measured.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Villager,
    VillagerOnRoad,
    CartOnRoad,
}

const DISTANCE: f32 = 100.0;
const MINUTES: u32 = 10;

/// The test duel with no raids: nothing but the journey.
fn world() -> World {
    let mut data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    // No region tax: what these tests count in the stock is what was carried home.
    data.rules.regions.tax = 0.0;
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
    world
}

fn gold(world: &World) -> u64 {
    world.get_resource::<Stocks>().unwrap().0[&PlayerId(0)].gold
}

/// Gold a second into player 0's main stock from a mine `DISTANCE` m east of its town center.
fn measure(way: Way) -> f32 {
    let mut world = world();
    let data = world.get_resource::<GameData>().unwrap().clone();
    let (tc_at, villager) = {
        let index = world.get_resource::<SimIndex>().unwrap();
        let buildings = world.query::<(&SimBuilding, &Transform)>();
        let units = world.query::<&SimUnit>();
        let tc = index
            .iter()
            .find_map(|(_, e)| {
                buildings
                    .get(e)
                    .filter(|(b, _)| b.owner == PlayerId(0) && b.kind == "town_center")
                    .map(|(_, t)| t.position)
            })
            .unwrap();
        let v = index
            .iter()
            .find(|(_, e)| {
                units
                    .get(*e)
                    .is_some_and(|u| u.owner == PlayerId(0) && u.kind == "villager")
            })
            .unwrap()
            .0;
        (tc, v)
    };
    // East, along the town center's row: away from the other base, over open ground.
    let mine_at = tc_at + Vec3::new(DISTANCE, 0.0, 0.0);
    let mine = resource::spawn(&mut world, &data.resources["gold_mine"], mine_at);
    let granary_at = mine_at + Vec3::new(-6.0, 0.0, 0.0);
    let granary = (way == Way::CartOnRoad).then(|| {
        building::spawn(
            &mut world,
            &data.buildings["granary"],
            PlayerId(0),
            granary_at,
        )
        .expect("open ground")
    });
    if way != Way::Villager {
        // A stone road from the town center's edge to the mine's (or the granary's).
        let grid = world.get_resource::<PlacementGrid>().unwrap().clone();
        let end = if granary.is_some() {
            granary_at - Vec3::new(4.0, 0.0, 0.0)
        } else {
            mine_at - Vec3::new(2.5, 0.0, 0.0)
        };
        let cells = grid
            .route(
                grid.cell_at(tc_at + Vec3::new(6.0, 0.0, 0.0)),
                grid.cell_at(end),
                200,
            )
            .expect("open ground");
        for (x, z) in cells {
            let at = grid.centre_of(CellRect {
                x,
                z,
                width: 1,
                depth: 1,
            });
            if let Ok((_, piece)) =
                building::spawn(&mut world, &data.buildings["stone_road"], PlayerId(0), at)
            {
                roads::pave(&mut world, piece);
            }
        }
    }
    let kind = match way {
        Way::CartOnRoad => {
            let (granary, store) = granary.unwrap();
            let cart = unit::spawn(
                &mut world,
                &data.units["ox_cart"],
                PlayerId(0),
                granary_at + Vec3::new(-5.0, 0.0, 0.0),
            );
            (
                CommandKind::Haul {
                    units: vec![cart],
                    from: granary,
                    to: None,
                },
                Some(store),
            )
        }
        _ => (
            CommandKind::Gather {
                units: vec![villager],
                node: mine,
            },
            None,
        ),
    };
    let (order, store) = kind;
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: PlayerId(0),
            step: 0,
            kind: order,
        });
    let fill = |world: &mut World| {
        if let Some(store) = store {
            let held = world
                .query::<&Store>()
                .get(store)
                .map_or(0, |s| s.held.gold);
            if held < 300 * MICRO {
                depot::deliver(world, PlayerId(0), store, Resource::Gold, 300 * MICRO);
            }
        }
    };
    // Until the first delivery, then ten minutes.
    let start = gold(&world);
    let mut warm = 0;
    while gold(&world) == start {
        fill(&mut world);
        step(&mut world);
        warm += 1;
        assert!(warm < 300 * HZ, "{way:?}: nothing delivered in 5 minutes");
    }
    // From the first delivery to the last one in ten minutes: whole trips, so a 60-gold load
    // does not round the answer to a tenth.
    let from = gold(&world);
    let (mut last, mut last_step) = (from, 0);
    for i in 1..=(MINUTES * 60 * HZ) {
        fill(&mut world);
        step(&mut world);
        if gold(&world) != last {
            (last, last_step) = (gold(&world), i);
        }
    }
    (last - from) as f32 / MICRO as f32 / (last_step as f32 / HZ as f32)
}

/// The three ways, side by side; the cart beats a villager by an order of magnitude, as the
/// document means it to, and a road beats no road.
#[test]
fn gold_from_a_mine_100_m_away_by_each_way() {
    // Three separate matches: measured side by side.
    let [plain, road, cart] = std::thread::scope(|s| {
        [Way::Villager, Way::VillagerOnRoad, Way::CartOnRoad]
            .map(|w| s.spawn(move || measure(w)))
            .map(|h| h.join().expect("a measure"))
    });
    println!("gold a second from 100 m: villager {plain:.3}, villager on a stone road {road:.3}, ox cart on a stone road {cart:.3} (document: 0.11, 0.16, 1.0)");
    assert!(
        road > plain * 1.15,
        "a road speeds a villager: {plain} → {road}"
    );
    assert!(
        (0.8..1.3).contains(&cart),
        "an ox cart brings about 1 gold a second: {cart}"
    );
    assert!(
        cart > plain * 8.0,
        "a cart line beats a villager many times over: {plain} vs {cart}"
    );
}
