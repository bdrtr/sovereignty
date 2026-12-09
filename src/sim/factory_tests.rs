//! Factories (design document, section 4, "Sanayi Çağı binaları").

use gizmo::prelude::*;

use super::*;
use crate::data::{Age, Resource};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    // No region tax: what is counted is what the factories make.
    data.rules.regions.tax = 0.0;
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
    world
}

fn stock(world: &World, resource: Resource) -> u64 {
    world.get_resource::<Stocks>().unwrap().0[&ME].whole(resource)
}

fn seconds(world: &mut World, s: u32) {
    for _ in 0..s * HZ {
        step(world);
    }
}

/// A finished factory of `ME`'s `distance` metres from its town center, on open ground.
fn factory(world: &mut World, distance: f32) -> (SimId, Entity) {
    let def = world.get_resource::<GameData>().unwrap().buildings["factory"].clone();
    let centre = {
        let index = world.get_resource::<SimIndex>().unwrap();
        let buildings = world.query::<&SimBuilding>();
        let (_, tc) = index
            .iter()
            .find(|(_, e)| {
                buildings
                    .get(*e)
                    .is_some_and(|b| b.owner == ME && b.kind == TOWN_CENTER)
            })
            .unwrap();
        world.query::<&Transform>().get(tc).unwrap().position
    };
    (0..24)
        .find_map(|k| {
            let turn = k as f32 * std::f32::consts::TAU / 24.0;
            building::spawn(
                world,
                &def,
                ME,
                centre + Vec3::new(turn.cos(), 0.0, turn.sin()) * distance,
            )
            .ok()
        })
        .expect("open ground for a factory")
}

fn order(world: &mut World, player: PlayerId, kind: CommandKind) {
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player,
            step: 0,
            kind,
        });
    step(world);
}

#[test]
fn a_factory_by_the_town_center_makes_one_food_a_second_then_what_its_owner_picks() {
    let mut world = duel();
    let (id, _) = factory(&mut world, 16.0);
    let before = [Resource::Food, Resource::Gold].map(|r| stock(&world, r));
    seconds(&mut world, 10);
    assert_eq!(
        stock(&world, Resource::Food) - before[0],
        10,
        "food until picked, into the main stock"
    );
    // The rival cannot change it.
    order(
        &mut world,
        THEM,
        CommandKind::SetOutput {
            building: id,
            resource: Resource::Wood,
        },
    );
    order(
        &mut world,
        ME,
        CommandKind::SetOutput {
            building: id,
            resource: Resource::Gold,
        },
    );
    let gold = stock(&world, Resource::Gold);
    seconds(&mut world, 10);
    assert_eq!(stock(&world, Resource::Gold) - gold, 10, "gold once picked");
    assert_eq!(gold - before[1], 0, "the rival's pick changed nothing");
}

#[test]
fn a_factory_far_out_keeps_what_it_makes_and_one_going_up_makes_nothing() {
    let mut world = duel();
    let far = world.get_resource::<GameData>().unwrap().rules.main_radius + 12.0;
    let (_, e) = factory(&mut world, far);
    let food = stock(&world, Resource::Food);
    seconds(&mut world, 5);
    assert_eq!(
        stock(&world, Resource::Food),
        food,
        "nothing into the main stock"
    );
    assert_eq!(
        world.query::<&depot::Store>().get(e).map(|s| s.total()),
        Some(5),
        "five in its own store"
    );
    world.add_component(
        e,
        Construction {
            work_done: 0,
            work_total: 100,
        },
    );
    seconds(&mut world, 5);
    assert_eq!(
        world.query::<&depot::Store>().get(e).map(|s| s.total()),
        Some(5),
        "not while it is going up"
    );
}

#[test]
fn a_player_may_lay_three_factories_and_not_a_fourth() {
    let mut world = duel();
    world
        .get_resource_mut::<age::Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Industrial);
    world.get_resource_mut::<Stocks>().unwrap().0.insert(
        ME,
        Stock::from_cost(crate::data::Cost {
            food: 0,
            wood: 10_000,
            gold: 10_000,
        }),
    );
    for _ in 0..2 {
        factory(&mut world, 18.0);
    }
    let at = |k: f32| {
        let turn = k * 0.9;
        Vec2::new(turn.cos(), turn.sin()) * 40.0
    };
    let third =
        (0..8).find_map(|k| construction::place(&mut world, ME, "factory", at(k as f32)).ok());
    assert!(third.is_some(), "a third, as a foundation");
    assert_eq!(construction::at_limit(&world, ME, "factory"), Some(3));
    let fourth = (0..8)
        .map(|k| construction::place(&mut world, ME, "factory", at(k as f32 + 0.5)))
        .find(|r| r != &Err(construction::Refused::Taken));
    assert_eq!(fourth, Some(Err(construction::Refused::AtLimit(3))));
}
