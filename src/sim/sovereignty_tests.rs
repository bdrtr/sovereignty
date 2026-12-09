//! Sovereignty points (design document, section 8).

use gizmo::prelude::*;

use super::region::{RegionKind, Regions};
use super::sovereignty::{rate, Sovereignty};
use super::*;
use crate::data::Age;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
    world
}

/// Gives `player` the neutral regions of `kind`, `count` of them.
fn hold(world: &mut World, player: PlayerId, kind: RegionKind, count: usize) {
    let mut regions = world.get_resource_mut::<Regions>().unwrap();
    for r in regions
        .list
        .iter_mut()
        .filter(|r| r.kind == kind && r.owner.is_none())
        .take(count)
    {
        (r.owner, r.claim, r.amount) = (Some(player), Some(player), 1.0);
    }
}

#[test]
fn a_start_region_alone_earns_half_a_point_a_second() {
    let mut world = duel();
    for _ in 0..60 * HZ {
        step(&mut world);
    }
    let points = world.get_resource::<Sovereignty>().unwrap();
    for p in [ME, THEM] {
        assert!(
            (points.of(p) - 30.0).abs() < 1e-6,
            "{p:?}: {}",
            points.of(p)
        );
    }
}

#[test]
fn each_held_region_adds_its_worth_times_the_age() {
    let mut world = duel();
    hold(&mut world, ME, RegionKind::Rich, 1);
    hold(&mut world, ME, RegionKind::Normal, 2);
    assert_eq!(rate(&world, ME), 0.5 + 1.5 + 2.0);
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Sovereignty);
    assert_eq!(
        rate(&world, ME),
        (0.5 + 1.5 + 2.0) * 2.0,
        "the Sovereignty age doubles it"
    );
    assert_eq!(rate(&world, THEM), 0.5, "the other's own");
}

#[test]
fn four_regions_held_in_the_empire_age_reach_the_target_in_about_nineteen_minutes() {
    // Section 8: "1v1 haritada 4 bölge tutan ve Çağ III'teki bir oyuncu bunları kesintisiz tutarsa
    // yaklaşık 19 dakikada hedefe ulaşır" — the start region and three normal ones, to the target
    // of a match without the Industrial age (with it, the target is higher).
    let mut world = duel();
    hold(&mut world, ME, RegionKind::Normal, 3);
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Empire);
    let files = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    let target = settings::MatchSettings::default_target(&files, false) as f64;
    let minutes = target / rate(&world, ME) / 60.0;
    assert!((18.5..19.5).contains(&minutes), "{minutes}");
}

#[test]
fn a_finished_wonder_adds_three_a_second_and_one_going_up_nothing() {
    let mut world = duel();
    let def = world.get_resource::<GameData>().unwrap().buildings["wonder"].clone();
    let (_, wonder) =
        building::spawn(&mut world, &def, ME, Vec3::new(0.0, 0.0, 20.0)).expect("open ground");
    assert_eq!(rate(&world, ME), 0.5 + 3.0);
    world.add_component(
        wonder,
        construction::Construction {
            work_done: 0,
            work_total: 100,
        },
    );
    assert_eq!(rate(&world, ME), 0.5);
}
