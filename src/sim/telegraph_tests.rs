//! The telegraph tower (design document, section 4).

use gizmo::prelude::*;

use super::region::{RegionKind, Regions};
use super::*;

const ME: PlayerId = PlayerId(0);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
    world
}

/// A finished telegraph tower of `ME`'s on open ground within a few metres of `at`.
fn tower(world: &mut World, at: Vec2) -> Entity {
    let def = world.get_resource::<GameData>().unwrap().buildings["telegraph_tower"].clone();
    (0..32)
        .find_map(|k| {
            let (r, turn) = (2.0 * (k / 8) as f32, k as f32 * std::f32::consts::TAU / 8.0);
            building::spawn(
                world,
                &def,
                ME,
                Vec3::new(at.x + r * turn.cos(), 0.0, at.y + r * turn.sin()),
            )
            .ok()
        })
        .expect("open ground for a tower")
        .1
}

#[test]
fn a_tower_wires_its_holders_home_region_and_a_linked_one_once_finished() {
    let mut world = duel();
    let base = Scenario::test_duel().players[0].base;
    let home = world.get_resource::<Regions>().unwrap().at(base).unwrap();
    assert!(
        telegraph::wired(&world, ME).is_empty(),
        "no tower, nothing wired"
    );
    tower(&mut world, base + Vec2::new(10.0, 10.0));
    world
        .get_resource_mut::<Regions>()
        .unwrap()
        .list
        .iter_mut()
        .find(|r| r.id == home)
        .unwrap()
        .home = true;
    assert_eq!(
        telegraph::wired(&world, ME).into_iter().collect::<Vec<_>>(),
        [home],
        "the town center's own region"
    );
    // A neutral region: wired while held and linked, and only by a finished tower.
    let (id, centre) = world
        .get_resource::<Regions>()
        .unwrap()
        .list
        .iter()
        .find(|r| r.kind == RegionKind::Rich)
        .map(|r| (r.id, r.centre))
        .unwrap();
    let there = tower(&mut world, centre + Vec2::new(10.0, 0.0));
    let set = |w: &mut World, owner: Option<PlayerId>, linked: bool| {
        let mut regions = w.get_resource_mut::<Regions>().unwrap();
        let r = regions.list.iter_mut().find(|r| r.id == id).unwrap();
        (r.owner, r.linked) = (owner, linked);
    };
    set(&mut world, None, false);
    assert!(!telegraph::wired(&world, ME).contains(&id), "no one's");
    set(&mut world, Some(ME), false);
    assert!(
        !telegraph::wired(&world, ME).contains(&id),
        "held, not linked"
    );
    set(&mut world, Some(ME), true);
    assert!(
        telegraph::wired(&world, ME).contains(&id),
        "held and linked"
    );
    world.add_component(
        there,
        Construction {
            work_done: 0,
            work_total: 100,
        },
    );
    assert!(
        !telegraph::wired(&world, ME).contains(&id),
        "a foundation wires nothing"
    );
    assert!(
        telegraph::wired(&world, PlayerId(1)).is_empty(),
        "the rival has none"
    );
}
