//! The Mongols' buildings packed up and set up elsewhere (design document, section 6): packing
//! takes a while and leaves a packed building bearing the hit points it had; sent somewhere, it
//! sets itself up in 20 s with no worker; the buildings that pack have a fifth less hit points;
//! others' nations pack nothing.

use gizmo::prelude::*;

use super::*;
use crate::data::Age;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn duel_as(nation: &str) -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut scenario = Scenario::test_duel();
    scenario.players[0].nation = nation.into();
    scenario.players[1].nation = "england".into();
    let mut world = World::new();
    setup(&mut world, data, &scenario).expect("the test duel sets up");
    world
}

fn data(world: &World) -> GameData {
    world.get_resource::<GameData>().unwrap().clone()
}

fn building(world: &mut World, kind: &str, owner: PlayerId, x: f32) -> (SimId, Entity) {
    let def = data(world).buildings[kind].clone();
    building::spawn(world, &def, owner, Vec3::new(x, 0.0, 0.0)).expect("open ground")
}

fn entity(world: &World, id: SimId) -> Option<Entity> {
    world.get_resource::<SimIndex>().unwrap().entity(id)
}

fn run(world: &mut World, steps: u64) {
    for _ in 0..steps {
        step(world);
    }
}

fn order(world: &mut World, kind: CommandKind) {
    let now = world.get_resource::<SimClock>().unwrap().step;
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: ME,
            step: now,
            kind,
        });
}

/// The packed building `owner` has, if any.
fn packed(world: &World) -> Option<(SimId, Entity, String)> {
    let index = world.get_resource::<SimIndex>().unwrap();
    let packed = world.query::<&packing::Packed>();
    let found = index
        .iter()
        .find_map(|(id, e)| packed.get(e).map(|p| (id, e, p.building.clone())));
    found
}

fn seconds(n: f32) -> u64 {
    (n * HZ as f32).round() as u64
}

#[test]
fn a_mongol_barracks_packs_up_and_sets_itself_up_elsewhere() {
    let mut world = duel_as("mongol");
    let packs = data(&world).nations["mongol"]
        .packs
        .clone()
        .expect("the Mongols pack");
    let (barracks, e) = building(&mut world, "barracks", ME, 0.0);
    // Hurt to half: the packed building bears half, and so does the one set up.
    let max = world.query::<&Health>().get(e).unwrap().max;
    world.query_mut::<&mut Health>().get_mut(e).unwrap().hp = max * 0.5;
    order(&mut world, CommandKind::Pack { building: barracks });
    run(&mut world, seconds(packs.pack_time) - 1);
    assert!(entity(&world, barracks).is_some(), "still packing");
    assert!(
        production::train(&mut world, ME, barracks, "militia").is_err(),
        "it trains nothing while it packs"
    );
    run(&mut world, 2);
    assert!(
        entity(&world, barracks).is_none(),
        "packed: gone from the ground"
    );
    let (cart, c, kind) = packed(&world).expect("a packed building");
    assert_eq!(kind, "barracks");
    let h = world.query::<&Health>().get(c).copied().unwrap();
    assert!(
        (h.hp / h.max - 0.5).abs() < 1e-4,
        "it bears the half it had"
    );

    order(
        &mut world,
        CommandKind::SetUp {
            unit: cart,
            at: Vec2::new(20.0, 0.0),
        },
    );
    let mut site = None;
    for _ in 0..seconds(30.0) {
        step(&mut world);
        let index = world.get_resource::<SimIndex>().unwrap();
        site = index
            .iter()
            .find(|(_, e)| {
                world
                    .query::<&SimBuilding>()
                    .get(*e)
                    .is_some_and(|b| b.kind == "barracks" && b.owner == ME)
            })
            .map(|(_, e)| e);
        if site.is_some() {
            break;
        }
    }
    let site = site.expect("it went down where it was sent");
    assert!(
        packed(&world).is_none(),
        "the packed building is the building again"
    );
    let at = world.query::<&Transform>().get(site).unwrap().position;
    assert!(
        Vec2::new(at.x, at.z).distance(Vec2::new(20.0, 0.0)) < 2.0,
        "at its spot: {at}"
    );
    assert!(
        world.query::<&Construction>().get(site).is_some(),
        "setting up"
    );
    // Nobody builds it: it raises itself in the setup time (its first step's work done already).
    run(&mut world, seconds(packs.setup_time) - 2);
    assert!(
        world.query::<&Construction>().get(site).is_some(),
        "not yet"
    );
    run(&mut world, 2);
    assert!(
        world.query::<&Construction>().get(site).is_none(),
        "set up in {} s",
        packs.setup_time
    );
    let h = world.query::<&Health>().get(site).copied().unwrap();
    assert!(
        (h.hp / h.max - 0.5).abs() < 1e-3,
        "with the hit points it bore: {}",
        h.hp / h.max
    );
}

#[test]
fn what_packs_has_a_fifth_less_hit_points_and_only_the_mongols_pack() {
    let mut world = duel_as("mongol");
    let d = data(&world);
    for kind in ["house", "barracks", "stable", "archery_range", "ordu"] {
        assert_eq!(
            modifiers::max_hp(&world, ME, kind),
            Some(d.buildings[kind].hp * 0.8),
            "the Mongols' {kind}"
        );
        assert_eq!(
            modifiers::max_hp(&world, THEM, kind),
            Some(d.buildings[kind].hp),
            "England's {kind}"
        );
    }
    let (theirs, _) = building(&mut world, "barracks", THEM, 30.0);
    assert_eq!(
        packing::pack(&mut world, THEM, theirs),
        Err(packing::Refused::NotPackable),
        "England packs nothing"
    );
    let (mill, _) = building(&mut world, "mill", ME, -30.0);
    assert_eq!(
        packing::pack(&mut world, ME, mill),
        Err(packing::Refused::NotPackable),
        "nor do the Mongols their mill"
    );
    assert_eq!(
        packing::pack(&mut world, ME, theirs),
        Err(packing::Refused::NotPackable),
        "nor another's barracks"
    );
}

#[test]
fn a_building_at_work_does_not_pack_and_a_house_takes_its_room_along() {
    let mut world = duel_as("mongol");
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Kingdom);
    world.get_resource_mut::<Stocks>().unwrap().0.insert(
        ME,
        Stock::from_cost(crate::data::Cost {
            food: 5000,
            wood: 5000,
            gold: 5000,
        }),
    );
    let (barracks, _) = building(&mut world, "barracks", ME, 0.0);
    production::train(&mut world, ME, barracks, "militia").unwrap();
    assert_eq!(
        packing::pack(&mut world, ME, barracks),
        Err(packing::Refused::Busy)
    );
    let before = population(&world, ME).cap;
    let (house, _) = building(&mut world, "house", ME, 20.0);
    let with = population(&world, ME).cap;
    assert!(with > before, "the house gives room");
    packing::pack(&mut world, ME, house).unwrap();
    let pack_time = data(&world).nations["mongol"]
        .packs
        .as_ref()
        .unwrap()
        .pack_time;
    run(&mut world, seconds(pack_time) + 1);
    assert_eq!(population(&world, ME).cap, before, "packed, it gives none");
}
