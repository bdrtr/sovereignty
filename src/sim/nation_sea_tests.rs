//! The nations' seafaring and logistics bonuses (design document, section 6's "Deniz ve lojistik
//! bonusları"), each nation played on the coast map by the first player, the second playing the
//! Ottomans' neighbour for comparison.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::*;
use crate::data::{Cost, Stat};

const ME: PlayerId = PlayerId(0);

/// The coast duel, the first player playing `nation`; no raids.
fn playing(nation: &str) -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut scenario = Scenario::coast_duel();
    scenario.players[0].nation = nation.into();
    let mut world = World::new();
    setup(&mut world, data, &scenario).expect("the coast duel sets up");
    world
}

fn tags(world: &World, id: &str) -> Vec<String> {
    let data = world.get_resource::<GameData>().unwrap();
    match data.unit(id) {
        Some(u) => modifiers::unit_tags(u),
        None => modifiers::building_tags(&data.buildings[id]),
    }
}

fn factor(world: &World, id: &str, stat: Stat) -> f32 {
    world
        .get_resource::<Modifiers>()
        .unwrap()
        .factor(ME, &tags(world, id), stat)
}

fn bonus(world: &World, id: &str, stat: Stat) -> f32 {
    world
        .get_resource::<Modifiers>()
        .unwrap()
        .bonus(ME, &tags(world, id), stat)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn ottomans_cheap_galleys_and_galleons_and_quick_stone_roads() {
    let w = playing("ottoman");
    assert_eq!(
        modifiers::price(&w, ME, "galley"),
        Cost {
            food: 0,
            wood: 77,
            gold: 26
        },
        "90 W + 30 G, 15% off"
    );
    assert_eq!(
        modifiers::price(&w, ME, "galleon"),
        Cost {
            food: 0,
            wood: 170,
            gold: 85
        }
    );
    assert_eq!(
        modifiers::price(&w, ME, "siege_ship"),
        w.get_resource::<GameData>().unwrap().units["siege_ship"].cost,
        "not the others"
    );
    // Menzilhane: a stone road at a track's speed, 4 s a piece to the track's 2.
    let d = w.get_resource::<GameData>().unwrap().clone();
    let (road, track) = (
        d.buildings["stone_road"].build_time,
        d.buildings["track"].build_time,
    );
    assert!(close(
        road / factor(&w, "stone_road", Stat::BuildSpeed),
        track
    ));
    assert!(close(factor(&w, "track", Stat::BuildSpeed), 1.0));
}

#[test]
fn mongol_ships_are_frailer_their_transport_cheaper_and_their_roads_faster() {
    let w = playing("mongol");
    for ship in ["galley", "transport", "fishing_boat"] {
        assert!(close(factor(&w, ship, Stat::Hp), 0.9), "{ship}");
    }
    assert_eq!(
        modifiers::price(&w, ME, "transport"),
        Cost {
            food: 0,
            wood: 84,
            gold: 0
        },
        "125 W, 33% off"
    );
    // Yam: every unit of theirs on a road, and none of the other player's.
    let agents: Vec<(PlayerId, f32)> = w
        .query::<(&SimUnit, &NavAgent)>()
        .iter()
        .map(|(u, a)| (u.owner, a.road_bonus))
        .collect();
    assert!(agents.iter().any(|(p, _)| *p == ME) && agents.iter().any(|(p, _)| *p != ME));
    for (owner, road) in agents {
        assert!(
            close(road, if owner == ME { 1.1 } else { 1.0 }),
            "player {} at {road}",
            owner.0
        );
    }
    assert!(close(modifiers::road_bonus(&w, ME, "ox_cart"), 1.1));
}

#[test]
fn byzantine_greek_fire_harbour_fish_and_trade_ships() {
    let w = playing("byzantine");
    assert!(
        close(factor(&w, "fire_ship", Stat::Attack), 1.25),
        "Greek fire"
    );
    assert!(close(factor(&w, "galley", Stat::Attack), 1.0));
    assert!(
        close(factor(&w, "fishing_boat", Stat::GatherRate), 1.2),
        "the harbour's fish"
    );
    assert!(
        close(factor(&w, "villager", Stat::GatherRate), 1.0),
        "not the villagers'"
    );
    assert!(close(factor(&w, "trade_ship", Stat::TradeGold), 1.2));
    // "Ambar ve İstasyon +%25 kapasite": every local store, the station's 1,500 among them.
    let mut w = w;
    let def = w.get_resource::<GameData>().unwrap().buildings["station"].clone();
    let station = (0..40)
        .find_map(|i| {
            building::spawn(
                &mut w,
                &def,
                ME,
                Vec3::new(-60.0 + 4.0 * i as f32, 0.0, -30.0),
            )
            .ok()
        })
        .expect("room for a station")
        .1;
    assert_eq!(depot::capacity(&w, station), Some(1875));
}

#[test]
fn england_reaches_further_at_sea_and_trains_warships_faster() {
    let w = playing("england");
    for ship in ["galley", "fire_ship", "siege_ship", "galleon"] {
        assert!(close(bonus(&w, ship, Stat::Range), 1.0), "{ship}");
        assert!(close(factor(&w, ship, Stat::TrainSpeed), 1.2), "{ship}");
    }
    for ship in ["fishing_boat", "transport", "trade_ship"] {
        assert!(
            close(bonus(&w, ship, Stat::Range), 0.0),
            "{ship} is no warship"
        );
    }
}
