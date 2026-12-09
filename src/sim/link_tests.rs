//! Linked regions (design document, section 2, "Bağlı bölge"): a held region joined to its
//! holder's town center by road, rail or sea is worth 0.25 more.

use gizmo::prelude::*;

use super::map::MapSpec;
use super::region::{RegionId, RegionKind, Regions};
use super::sovereignty::rate;
use super::*;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn world_on(scenario: &Scenario) -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, scenario).expect("the map sets up");
    world
}

fn give(world: &mut World, player: PlayerId, id: RegionId) {
    let mut regions = world.get_resource_mut::<Regions>().unwrap();
    let r = regions.list.iter_mut().find(|r| r.id == id).unwrap();
    (r.owner, r.claim, r.amount) = (Some(player), Some(player), 1.0);
}

fn region_at(world: &World, at: Vec2) -> RegionId {
    world.get_resource::<Regions>().unwrap().at(at).unwrap()
}

fn linked(world: &World, id: RegionId) -> bool {
    world.get_resource::<Regions>().unwrap().get(id).linked
}

fn town_center(world: &World, player: PlayerId) -> Vec3 {
    world
        .query::<(&building::SimBuilding, &Transform)>()
        .iter()
        .find(|(b, _)| b.kind == building::TOWN_CENTER && b.owner == player)
        .map(|(_, t)| t.position)
        .unwrap()
}

/// Lays `kind` pieces, finished, a cell at a time through `points`, from each to the next north–south
/// first, then east–west; cells already taken (a town center's, a harbour's) are passed over.
/// Returns the pieces.
fn lay(world: &mut World, kind: &str, owner: PlayerId, points: &[Vec2]) -> Vec<Entity> {
    let def = world.get_resource::<GameData>().unwrap().buildings[kind].clone();
    let snap = |v: f32| (v / 2.0).floor() * 2.0 + 1.0;
    let (mut x, mut z) = (snap(points[0].x), snap(points[0].y));
    let mut cells = vec![(x, z)];
    for to in &points[1..] {
        let (tx, tz) = (snap(to.x), snap(to.y));
        while z != tz {
            z += 2.0 * (tz - z).signum();
            cells.push((x, z));
        }
        while x != tx {
            x += 2.0 * (tx - x).signum();
            cells.push((x, z));
        }
    }
    cells
        .into_iter()
        .filter_map(|(x, z)| {
            building::spawn(world, &def, owner, Vec3::new(x, 0.0, z))
                .ok()
                .map(|(_, e)| e)
        })
        .collect()
}

#[test]
fn a_road_from_the_town_center_links_a_held_region_and_cutting_it_unlinks_it() {
    let mut world = world_on(&Scenario::test_duel());
    let middle = region_at(&world, Vec2::ZERO);
    give(&mut world, ME, middle);
    step(&mut world);
    assert!(!linked(&world, middle), "no road yet");
    let before = rate(&world, ME);
    let tc = town_center(&world, ME);
    let road = lay(
        &mut world,
        "track",
        ME,
        &[Vec2::new(tc.x, tc.z), Vec2::ZERO],
    );
    step(&mut world);
    assert!(
        linked(&world, middle),
        "a track from the town center into it"
    );
    assert!(
        (rate(&world, ME) - before - 0.25).abs() < 1e-6,
        "worth 0.25 more"
    );
    // Near the town center, before the road leaves its region.
    world.despawn(road[2]);
    step(&mut world);
    assert!(!linked(&world, middle), "the road cut");
}

#[test]
fn only_the_holders_own_roads_link_and_a_town_centers_own_region_never_is() {
    let mut world = world_on(&Scenario::test_duel());
    let middle = region_at(&world, Vec2::ZERO);
    give(&mut world, ME, middle);
    let tc = town_center(&world, THEM);
    lay(
        &mut world,
        "track",
        THEM,
        &[Vec2::new(tc.x, tc.z), Vec2::ZERO],
    );
    let mine = town_center(&world, ME);
    lay(
        &mut world,
        "track",
        ME,
        &[Vec2::new(mine.x, mine.z), Vec2::new(mine.x + 12.0, mine.z)],
    );
    step(&mut world);
    assert!(!linked(&world, middle), "the other player's road");
    let regions = world.get_resource::<Regions>().unwrap();
    assert!(
        regions
            .list
            .iter()
            .filter(|r| matches!(r.kind, RegionKind::Start(_)))
            .all(|r| !r.linked),
        "start regions hold the town centers"
    );
}

#[test]
fn rails_link_as_roads_do() {
    let mut world = world_on(&Scenario::test_duel());
    let middle = region_at(&world, Vec2::ZERO);
    give(&mut world, ME, middle);
    let tc = town_center(&world, ME);
    lay(
        &mut world,
        "wagon_rail",
        ME,
        &[Vec2::new(tc.x, tc.z), Vec2::ZERO],
    );
    step(&mut world);
    assert!(linked(&world, middle));
}

#[test]
fn a_harbour_in_a_held_region_links_it_by_sea_to_one_joined_to_the_town_center() {
    let mut world = world_on(&Scenario::coast_duel());
    let def = world.get_resource::<GameData>().unwrap().buildings["harbour"].clone();
    let shore = |z: f32| MapSpec::COAST.sea.unwrap().shore_at(z);
    let tc = town_center(&world, ME);
    let side = tc.z.signum();
    // Along the shore from `z` until a place is open.
    let place = |world: &mut World, z: f32| -> Vec3 {
        let (_, e) = (0..12)
            .find_map(|k| {
                let z = z + k as f32 * 2.0 * side;
                building::spawn(world, &def, ME, Vec3::new(shore(z), 0.0, z)).ok()
            })
            .expect("an open place on the shore");
        world.query::<&Transform>().get(e).unwrap().position
    };
    // The shore region on the other player's side, held by the first, a harbour in it.
    let region = region_at(&world, Vec2::new(20.0, -24.0 * side));
    give(&mut world, ME, region);
    let far = place(&mut world, -24.0 * side);
    assert_eq!(
        region_at(&world, Vec2::new(far.x, far.z)),
        region,
        "the harbour stands in the held region"
    );
    step(&mut world);
    assert!(!linked(&world, region), "one harbour: no route");
    let home = place(&mut world, tc.z);
    assert_ne!(region_at(&world, Vec2::new(home.x, home.z)), region);
    step(&mut world);
    assert!(
        !linked(&world, region),
        "the home harbour is not joined to the town center"
    );
    // Out of the town center toward the middle, east to well short of the shore, back level with
    // the harbour and into it from the land: the cells under it are taken, so the track stops at
    // its side.
    let (out, inland) = (tc.z - 10.0 * side, home.x - 12.0);
    let points = [
        Vec2::new(tc.x, tc.z),
        Vec2::new(tc.x, out),
        Vec2::new(inland, out),
        Vec2::new(inland, home.z),
        Vec2::new(home.x, home.z),
    ];
    lay(&mut world, "track", ME, &points);
    step(&mut world);
    assert!(
        linked(&world, region),
        "two harbours, one joined to the town center by road"
    );
}
