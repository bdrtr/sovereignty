//! Sea regions (design document, section 8, "Deniz bölgeleri").

use gizmo::prelude::*;

use super::map::MapSpec;
use super::region::{RegionKind, Regions};
use super::*;

const ME: PlayerId = PlayerId(0);

fn coast() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::coast_duel()).expect("the coast duel sets up");
    world
}

fn sea_region(world: &World) -> region::Region {
    world
        .get_resource::<Regions>()
        .unwrap()
        .list
        .iter()
        .find(|r| r.kind == RegionKind::Sea)
        .unwrap()
        .clone()
}

fn put(world: &mut World, kind: &str, at: Vec2) {
    let def = world.get_resource::<GameData>().unwrap().units[kind].clone();
    unit::spawn(world, &def, ME, Vec3::new(at.x, 0.0, at.y));
}

#[test]
fn the_coast_has_two_sea_regions_on_the_deep_water_worth_one() {
    let world = coast();
    let regions = world.get_resource::<Regions>().unwrap();
    let sea: Vec<_> = regions
        .list
        .iter()
        .filter(|r| r.kind == RegionKind::Sea)
        .collect();
    assert_eq!(sea.len(), 2, "section 8: 2–4 on a coast map");
    let deep = MapSpec::COAST.sea.unwrap();
    for r in sea {
        assert!(
            r.centre.x > deep.shore_at(r.centre.y) + deep.shallows,
            "{} on the deep water",
            r.centre
        );
        assert_eq!(
            regions.value(
                r.id,
                &world.get_resource::<GameData>().unwrap().rules.regions
            ),
            1.0
        );
    }
}

#[test]
fn only_a_warship_takes_a_buoy_tower() {
    for (kind, takes) in [
        ("galley", true),
        ("fishing_boat", false),
        ("transport", false),
    ] {
        let mut world = coast();
        let r = sea_region(&world);
        put(&mut world, kind, r.centre);
        for _ in 0..31 * HZ {
            step(&mut world);
        }
        let owner = world.get_resource::<Regions>().unwrap().get(r.id).owner;
        assert_eq!(owner == Some(ME), takes, "{kind}");
    }
}

#[test]
fn a_held_sea_regions_fish_come_a_quarter_faster_to_its_holder_alone() {
    let world = coast();
    let r = sea_region(&world);
    let at = Vec3::new(r.centre.x, 0.0, r.centre.y);
    let fish = world
        .get_resource::<GameData>()
        .unwrap()
        .resources
        .values()
        .find(|d| d.water.is_some())
        .unwrap()
        .id
        .clone();
    let plain = region::fishing(&world, ME, &fish, at, 1000);
    assert_eq!(plain, 1000, "unheld");
    {
        let mut regions = world.get_resource_mut::<Regions>().unwrap();
        let held = regions.list.iter_mut().find(|x| x.id == r.id).unwrap();
        (held.owner, held.claim, held.amount) = (Some(ME), Some(ME), 1.0);
    }
    assert_eq!(region::fishing(&world, ME, &fish, at, 1000), 1250);
    assert_eq!(
        region::fishing(&world, PlayerId(1), &fish, at, 1000),
        1000,
        "not the other player's"
    );
    let tree = world
        .get_resource::<GameData>()
        .unwrap()
        .resources
        .values()
        .find(|d| d.water.is_none())
        .unwrap()
        .id
        .clone();
    assert_eq!(
        region::fishing(&world, ME, &tree, at, 1000),
        1000,
        "only what lies on the water"
    );
}

#[test]
fn a_warship_takes_no_land_point() {
    let mut world = coast();
    let regions = world.get_resource::<Regions>().unwrap().clone();
    // The land region by the shore on the first player's side: a galley off its flag point's edge
    // in the shallows would be needed; put it on the point itself — it still takes nothing.
    let land = regions
        .list
        .iter()
        .find(|r| r.kind == RegionKind::Normal && r.centre.x > 0.0)
        .unwrap();
    put(&mut world, "galley", land.centre);
    for _ in 0..31 * HZ {
        step(&mut world);
    }
    assert_eq!(
        world.get_resource::<Regions>().unwrap().get(land.id).owner,
        None
    );
}
