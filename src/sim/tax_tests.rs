//! Region tax and the technologies of the regions (design document, sections 2, 7 and 8).

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::region::{RegionKind, Regions};
use super::*;
use crate::data::Resource;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn duel_of(nations: [&str; 2]) -> World {
    let mut data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    data.rules.waves.clear();
    let mut world = World::new();
    setup(
        &mut world,
        data,
        &Scenario::test_duel().with_nations(&nations.map(String::from)),
    )
    .expect("the duel sets up");
    world
}

fn duel() -> World {
    duel_of(["ottoman", "ottoman"])
}

fn gold(world: &World, player: PlayerId) -> f64 {
    world.get_resource::<Stocks>().unwrap().0[&player].gold as f64 / economy::MICRO as f64
}

fn seconds(world: &mut World, s: u32) {
    for _ in 0..s * HZ {
        step(world);
    }
}

fn give_middle(world: &mut World, player: PlayerId, linked: bool) {
    let mut regions = world.get_resource_mut::<Regions>().unwrap();
    let r = regions
        .list
        .iter_mut()
        .find(|r| r.kind == RegionKind::Rich)
        .unwrap();
    (r.owner, r.claim, r.amount, r.linked) = (Some(player), Some(player), 1.0, linked);
}

/// What one more region pays a second, measured over 20 s against the other player.
fn middle_pays(world: &mut World) -> f64 {
    give_middle(world, ME, false);
    let (mine, theirs) = (gold(world, ME), gold(world, THEM));
    seconds(world, 20);
    ((gold(world, ME) - mine) - (gold(world, THEM) - theirs)) / 20.0
}

#[test]
fn every_held_region_pays_half_a_gold_a_second_the_start_one_too() {
    let mut world = duel();
    let before = gold(&world, ME);
    seconds(&mut world, 60);
    assert!(
        (gold(&world, ME) - before - 30.0).abs() < 1e-6,
        "{}",
        gold(&world, ME) - before
    );
    assert!((middle_pays(&mut world) - 0.5).abs() < 1e-6);
}

#[test]
fn a_linked_region_pays_a_quarter_more_and_the_ledger_and_banking_a_quarter_each() {
    // What the regions pay now, from `tax::rate`: a link lasts until the next step works it out
    // again from the roads.
    let mut world = duel();
    give_middle(&mut world, ME, true);
    assert!(
        (tax::rate(&world, ME) - (0.5 + 0.625)).abs() < 1e-9,
        "section 2: +25% linked"
    );
    give_middle(&mut world, ME, false);
    tech::complete(&mut world, ME, "tax_ledger");
    assert!((tax::rate(&world, ME) - 1.0 * 1.25).abs() < 1e-9);
    tech::complete(&mut world, ME, "banking");
    assert!((tax::rate(&world, ME) - 1.0 * 1.25 * 1.25).abs() < 1e-9);
    assert_eq!(tax::rate(&world, THEM), 0.5);
}

#[test]
fn the_byzantines_take_a_fifth_more_tax() {
    let mut world = duel_of(["byzantine", "ottoman"]);
    let (mine, theirs) = (gold(&world, ME), gold(&world, THEM));
    seconds(&mut world, 20);
    let (a, b) = (gold(&world, ME) - mine, gold(&world, THEM) - theirs);
    assert!((a - b * 1.2).abs() < 1e-6, "{a} against {b}");
}

#[test]
fn the_divan_brings_a_sixth_more_sovereignty_from_regions() {
    let mut world = duel();
    give_middle(&mut world, ME, false);
    let before = sovereignty::rate(&world, ME);
    tech::complete(&mut world, ME, "divan");
    assert!((sovereignty::rate(&world, ME) - before * 1.15).abs() < 1e-6);
}

#[test]
fn the_holy_banner_takes_a_point_a_quarter_faster() {
    let mut world = duel();
    tech::complete(&mut world, ME, "holy_banner");
    let (id, at) = {
        let regions = world.get_resource::<Regions>().unwrap();
        let id = regions.at(Vec2::ZERO).unwrap();
        (id, regions.get(id).centre)
    };
    let def = world.get_resource::<GameData>().unwrap().units["militia"].clone();
    unit::spawn(&mut world, &def, ME, Vec3::new(at.x, 0.0, at.y));
    // 30 s / 1.25 = 24 s.
    for _ in 0..24 * HZ - 2 {
        step(&mut world);
    }
    assert_eq!(world.get_resource::<Regions>().unwrap().get(id).owner, None);
    for _ in 0..3 {
        step(&mut world);
    }
    assert_eq!(
        world.get_resource::<Regions>().unwrap().get(id).owner,
        Some(ME)
    );
}

#[test]
fn post_relays_speed_units_in_a_linked_region_only() {
    let mut world = duel();
    tech::complete(&mut world, ME, "post_relays");
    let def = world.get_resource::<GameData>().unwrap().units["militia"].clone();
    let id = unit::spawn(&mut world, &def, ME, Vec3::new(1.0, 0.0, 1.0));
    let e = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap();
    let speed = |world: &World| world.query::<&NavAgent>().get(e).unwrap().max_speed;
    step(&mut world);
    assert_eq!(speed(&world), def.speed, "the middle is no one's");
    give_middle(&mut world, ME, true);
    // `link` works it out again from the roads: there are none, so hold it linked by hand
    // before the step that reads it.
    let mut regions = world.remove_resource::<Regions>().unwrap();
    regions
        .list
        .iter_mut()
        .find(|r| r.kind == RegionKind::Rich)
        .unwrap()
        .linked = true;
    world.insert_resource(regions);
    modifiers::linked_speeds(&mut world);
    assert!(
        (speed(&world) - def.speed * 1.1).abs() < 1e-5,
        "{}",
        speed(&world)
    );
    step(&mut world);
    assert_eq!(speed(&world), def.speed, "unlinked again: no roads");
}

#[test]
fn banking_moves_the_price_two_percent_a_lot_instead_of_three() {
    let mut world = duel();
    let market = world.get_resource::<GameData>().unwrap().buildings["market"].clone();
    let (m, _) =
        building::spawn(&mut world, &market, ME, Vec3::new(-30.0, 0.0, 30.0)).expect("open ground");
    world
        .get_resource_mut::<Stocks>()
        .unwrap()
        .0
        .get_mut(&ME)
        .unwrap()
        .add(Resource::Gold, 10_000 * economy::MICRO);
    let price = |world: &World| {
        world
            .get_resource::<Prices>()
            .and_then(|p| p.0.get(&(ME, Resource::Food)).map(|p| p.now))
    };
    let start = market::balance_price(&world.get_resource::<GameData>().unwrap().rules.market);
    market::barter(&mut world, ME, m, Resource::Food, true).unwrap();
    let plain = price(&world).unwrap() - start;
    let mut world = duel();
    let (m, _) =
        building::spawn(&mut world, &market, ME, Vec3::new(-30.0, 0.0, 30.0)).expect("open ground");
    world
        .get_resource_mut::<Stocks>()
        .unwrap()
        .0
        .get_mut(&ME)
        .unwrap()
        .add(Resource::Gold, 10_000 * economy::MICRO);
    tech::complete(&mut world, ME, "banking");
    market::barter(&mut world, ME, m, Resource::Food, true).unwrap();
    let banked = price(&world).unwrap() - start;
    assert_eq!((plain * 2) % 3, 0);
    assert_eq!(banked, plain * 2 / 3, "3% → 2% of the balance price");
}
