//! Taking flag points (design document, section 8, "Bölge ele geçirme").

use gizmo::prelude::*;

use super::region::{RegionId, Regions};
use super::*;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// The duel, its raids off.
fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
    world
}

fn put(world: &mut World, kind: &str, owner: PlayerId, at: Vec2) -> Entity {
    let def = world.get_resource::<GameData>().unwrap().units[kind].clone();
    let id = unit::spawn(world, &def, owner, Vec3::new(at.x, 0.0, at.y));
    world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap()
}

fn steps(world: &mut World, n: u32) {
    for _ in 0..n {
        step(world);
    }
}

/// The rich region in the duel's middle, and its flag point.
fn middle(world: &World) -> (RegionId, Vec2) {
    let regions = world.get_resource::<Regions>().unwrap();
    let id = regions.at(Vec2::ZERO).unwrap();
    (id, regions.get(id).centre)
}

fn region(world: &World, id: RegionId) -> region::Region {
    world.get_resource::<Regions>().unwrap().get(id).clone()
}

fn start_of(world: &World, player: PlayerId) -> RegionId {
    let regions = world.get_resource::<Regions>().unwrap();
    regions
        .list
        .iter()
        .find(|r| r.kind == region::RegionKind::Start(player))
        .unwrap()
        .id
}

#[test]
fn one_soldier_takes_a_neutral_point_in_thirty_seconds() {
    let mut world = duel();
    let (id, at) = middle(&world);
    put(&mut world, "militia", ME, at);
    steps(&mut world, 30 * HZ - 2);
    assert_eq!(region(&world, id).owner, None, "not before 30 s");
    steps(&mut world, 3);
    assert_eq!(region(&world, id).owner, Some(ME));
    assert_eq!(
        world
            .get_resource::<Notices>()
            .unwrap()
            .latest(THEM)
            .map(|n| n.kind),
        Some(NoticeKind::RegionTaken { who: ME }),
        "everyone is told"
    );
}

#[test]
fn more_soldiers_are_faster_up_to_three_times_and_a_standard_bearer_counts_two() {
    for (army, seconds) in [
        (&["militia", "militia"][..], 15),
        (&["militia"; 5][..], 10),
        (&["standard_bearer"][..], 15),
    ] {
        let mut world = duel();
        let (id, at) = middle(&world);
        for (i, kind) in army.iter().enumerate() {
            put(&mut world, kind, ME, at + Vec2::new(i as f32 - 2.0, 0.0));
        }
        steps(&mut world, seconds * HZ - 2);
        assert_eq!(
            region(&world, id).owner,
            None,
            "{army:?}: not before {seconds} s"
        );
        steps(&mut world, 3);
        assert_eq!(
            region(&world, id).owner,
            Some(ME),
            "{army:?}: by {seconds} s"
        );
    }
}

#[test]
fn villagers_and_siege_engines_take_nothing() {
    let mut world = duel();
    let (id, at) = middle(&world);
    put(&mut world, "villager", ME, at);
    let siege = world
        .get_resource::<GameData>()
        .unwrap()
        .units
        .values()
        .find(|u| u.tags.iter().any(|t| t == "siege"))
        .unwrap()
        .id
        .clone();
    put(&mut world, &siege, ME, at + Vec2::new(2.0, 0.0));
    steps(&mut world, 40 * HZ);
    let r = region(&world, id);
    assert_eq!((r.owner, r.amount), (None, 0.0));
}

#[test]
fn a_held_point_is_neutralised_then_taken_each_in_thirty_seconds() {
    let mut world = duel();
    let (id, at) = middle(&world);
    let mine = put(&mut world, "militia", ME, at);
    steps(&mut world, 31 * HZ);
    assert_eq!(region(&world, id).owner, Some(ME));
    world.despawn(mine);
    put(&mut world, "militia", THEM, at);
    steps(&mut world, 30 * HZ + 1);
    assert_eq!(region(&world, id).owner, None, "neutralised");
    assert_eq!(
        world
            .get_resource::<Notices>()
            .unwrap()
            .latest(ME)
            .map(|n| n.kind),
        Some(NoticeKind::RegionLost)
    );
    steps(&mut world, 30 * HZ - 2);
    assert_eq!(region(&world, id).owner, None);
    steps(&mut world, 3);
    assert_eq!(region(&world, id).owner, Some(THEM), "then taken");
}

#[test]
fn two_sides_on_a_point_stop_it_and_an_empty_point_fills_back_in_ten_seconds() {
    let mut world = duel();
    let (id, at) = middle(&world);
    // Standard bearers do not fight: the two stand together.
    let mine = put(&mut world, "standard_bearer", ME, at);
    steps(&mut world, 16 * HZ);
    assert_eq!(region(&world, id).owner, Some(ME));
    let theirs = put(
        &mut world,
        "standard_bearer",
        THEM,
        at + Vec2::new(1.5, 0.0),
    );
    steps(&mut world, 20 * HZ);
    assert_eq!(region(&world, id).amount, 1.0, "contested: nothing moves");
    world.despawn(mine);
    steps(&mut world, 5 * HZ);
    let worn = region(&world, id).amount;
    assert!((worn - (1.0 - 2.0 * 5.0 / 30.0)).abs() < 0.01, "{worn}");
    world.despawn(theirs);
    steps(&mut world, 10 * HZ);
    let r = region(&world, id);
    assert_eq!(
        (r.owner, r.claim, r.amount),
        (Some(ME), Some(ME), 1.0),
        "filled back to its holder"
    );
}

#[test]
fn a_start_region_cannot_be_worn_while_its_town_center_stands() {
    let mut world = duel();
    let id = start_of(&world, ME);
    let at = region(&world, id).centre + Vec2::new(0.0, 9.0);
    // At the flag point's edge, beside the town center.
    let at = at - Vec2::new(0.0, 2.0);
    put(&mut world, "militia", THEM, at);
    steps(&mut world, 5 * HZ);
    assert_eq!(region(&world, id).amount, 1.0);
    let centre = world
        .query::<(Entity, &building::SimBuilding)>()
        .iter()
        .find(|(_, b)| b.kind == "town_center" && b.owner == ME)
        .map(|(e, _)| e)
        .unwrap();
    world.despawn(centre);
    steps(&mut world, 30 * HZ + 1);
    assert_eq!(
        region(&world, id).owner,
        None,
        "worn once the town center is gone"
    );
}

#[test]
fn the_same_orders_take_the_same_points() {
    let run = || {
        let mut world = duel();
        let (_, at) = middle(&world);
        put(&mut world, "militia", ME, at);
        put(&mut world, "militia", THEM, at + Vec2::new(6.0, 0.0));
        steps(&mut world, 40 * HZ);
        state_hash(&world)
    };
    assert_eq!(run(), run());
}
