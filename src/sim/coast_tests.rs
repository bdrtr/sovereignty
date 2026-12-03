//! The coast test map (design document, section 9's "Kıyı"): both starts on land, and soldiers
//! sent out to sea going to the nearest shore and no farther.

use gizmo::ai::{NavAgent, Surface};
use gizmo::prelude::*;

use super::map::MapSpec;
use super::*;

fn coast() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::coast_duel()).expect("the coast duel sets up");
    world
}

#[test]
fn everything_of_both_starts_stands_on_land() {
    let world = coast();
    let map = MapSpec::COAST;
    let index = world.get_resource::<SimIndex>().unwrap();
    let transforms = world.query::<&Transform>();
    let mut count = 0;
    for (id, e) in index.iter() {
        let at = transforms.get(e).unwrap().position;
        assert_eq!(map.surface_at(at.x, at.z), Surface::Land, "{id:?} at {at}");
        count += 1;
    }
    assert!(count > 60, "two whole starts: {count}");
}

#[test]
fn soldiers_sent_out_to_sea_stop_at_the_nearest_shore() {
    let mut world = coast();
    let def = world.get_resource::<GameData>().unwrap().units["militia"].clone();
    let sea = MapSpec::COAST.sea.unwrap();
    let ids: Vec<SimId> = (0..4).map(|i| unit::spawn(&mut world, &def, PlayerId(0), Vec3::new(0.0, 0.0, i as f32 * 2.0))).collect();
    // 20 m out to sea from where the shore runs at z = 0 (its farthest point out, 38 m).
    world.get_resource_mut::<CommandQueue>().unwrap().push(Command { player: PlayerId(0), step: 0, kind: CommandKind::Move { units: ids.clone(), to: Vec2::new(58.0, 0.0) } });
    for _ in 0..(30 * HZ) {
        step(&mut world);
    }
    for id in ids {
        let e = world.get_resource::<SimIndex>().unwrap().entity(id).unwrap();
        let at = world.query::<&Transform>().get(e).unwrap().position;
        assert_eq!(MapSpec::COAST.surface_at(at.x, at.z), Surface::Land, "{id:?} on land");
        assert!(sea.shore_at(at.z) - at.x < 4.0 && at.z.abs() < 6.0, "{id:?} at the shore nearest the point: {at}");
        assert!(world.query::<&NavAgent>().get(e).unwrap().target.is_none(), "{id:?} arrived");
    }
}
