//! The fleet (design document, section 7): ships trained at the harbour and the dockyard come out on
//! the water and keep to the water their draught allows; a ship fights ships before the shore; the
//! coastal tower shoots ships; a trade ship trades between harbours; the harbour and the dockyard
//! mend ships nearby.

use gizmo::ai::{NavAgent, Surface, Travel};
use gizmo::prelude::*;

use super::map::MapSpec;
use super::*;
use crate::data::{Age, Cost, Draught};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// The coast duel, its raids off, every ship trained in a second and taking no room in the
/// population, the first player rich and in the last age.
fn coast() -> World {
    let mut data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    // No region tax: what these tests count in the stock is what was carried home.
    data.rules.regions.tax = 0.0;
    data.rules.waves.clear();
    for u in data.units.values_mut().filter(|u| u.water.is_some()) {
        u.train_time = Some(1.0);
        u.pop = 0;
    }
    let mut world = World::new();
    setup(&mut world, data, &Scenario::coast_duel()).expect("the coast duel sets up");
    let rich = Cost {
        food: 50_000,
        wood: 50_000,
        gold: 50_000,
    };
    world
        .get_resource_mut::<Stocks>()
        .unwrap()
        .0
        .insert(ME, Stock::from_cost(rich));
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Sovereignty);
    world
}

fn sea() -> map::Sea {
    MapSpec::COAST.sea.unwrap()
}

fn data(world: &World) -> GameData {
    world.get_resource::<GameData>().unwrap().clone()
}

/// A finished `kind` of `owner`'s on the shore at `z`.
fn on_shore(world: &mut World, kind: &str, owner: PlayerId, z: f32) -> SimId {
    let def = data(world).buildings[kind].clone();
    building::spawn(world, &def, owner, Vec3::new(sea().shore_at(z), 0.0, z))
        .unwrap_or_else(|b| panic!("{kind} at {z}: {b:?}"))
        .0
}

fn put(world: &mut World, kind: &str, owner: PlayerId, x: f32, z: f32) -> (SimId, Entity) {
    let def = data(world).units[kind].clone();
    let id = unit::spawn(world, &def, owner, Vec3::new(x, 0.0, z));
    (
        id,
        world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(id)
            .unwrap(),
    )
}

fn order(world: &mut World, player: PlayerId, kind: CommandKind) {
    let step = world.get_resource::<SimClock>().unwrap().step;
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command { player, step, kind });
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * HZ {
        step(world);
    }
}

fn at(world: &World, e: Entity) -> Vec3 {
    world.query::<&Transform>().get(e).unwrap().position
}

fn hp(world: &World, e: Entity) -> f32 {
    world.query::<&Health>().get(e).map_or(0.0, |h| h.hp)
}

fn alive(world: &World, id: SimId) -> bool {
    world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .is_some()
}

fn surface(p: Vec3) -> Surface {
    MapSpec::COAST.surface_at(p.x, p.z)
}

#[test]
fn every_ship_is_trained_at_its_building_and_comes_out_on_water_it_sails() {
    let mut world = coast();
    let harbour = on_shore(&mut world, "harbour", ME, 0.0);
    let dockyard = on_shore(&mut world, "dockyard", ME, -40.0);
    let ships = [
        (harbour, "fishing_boat"),
        (harbour, "transport"),
        (harbour, "trade_ship"),
        (dockyard, "galley"),
        (dockyard, "fire_ship"),
        (dockyard, "siege_ship"),
        (dockyard, "galleon"),
    ];
    for (building, unit) in ships {
        order(
            &mut world,
            ME,
            CommandKind::Train {
                building,
                unit: unit.into(),
            },
        );
    }
    run(&mut world, 10);
    let d = data(&world);
    for (_, kind) in ships {
        let found: Vec<(Entity, Travel)> = world
            .query::<(Entity, &SimUnit, &NavAgent)>()
            .iter()
            .filter(|(_, u, _)| u.kind == kind)
            .map(|(e, _, a)| (e, a.travel))
            .collect();
        assert_eq!(found.len(), 1, "one {kind} trained");
        let (e, travel) = found[0];
        let want = match d.units[kind].water {
            Some(Draught::Shallow) => Travel::ShallowDraught,
            Some(Draught::Deep) => Travel::DeepDraught,
            None => panic!("{kind} is a ship"),
        };
        assert_eq!(travel, want, "{kind}");
        let p = at(&world, e);
        assert!(
            travel.crosses(surface(p)),
            "{kind} on water it sails: {p} is {:?}",
            surface(p)
        );
    }
}

#[test]
fn ships_keep_to_their_water_and_a_mixed_order_parts_at_the_shore() {
    let mut world = coast();
    let shore = sea().shore_at(0.0);
    let (galley, galley_e) = put(&mut world, "galley", ME, shore + 5.0, 0.0);
    let (galleon, galleon_e) = put(&mut world, "galleon", ME, shore + 20.0, -10.0);
    let (soldier, soldier_e) = put(&mut world, "militia", ME, shore - 6.0, 0.0);
    // All three out to sea; then the galleon into the shallows.
    let out = Vec2::new(shore + 25.0, 20.0);
    order(
        &mut world,
        ME,
        CommandKind::Move {
            units: vec![galley, soldier],
            to: out,
        },
    );
    order(
        &mut world,
        ME,
        CommandKind::Move {
            units: vec![galleon],
            to: Vec2::new(shore + 2.0, -10.0),
        },
    );
    for _ in 0..30 * HZ {
        step(&mut world);
        for (e, travel) in [
            (galley_e, Travel::ShallowDraught),
            (galleon_e, Travel::DeepDraught),
            (soldier_e, Travel::Land),
        ] {
            let p = at(&world, e);
            assert!(
                travel.crosses(surface(p)),
                "{travel:?} on {:?} at {p}",
                surface(p)
            );
        }
    }
    assert!(
        at(&world, galley_e).distance(Vec3::new(out.x, 0.0, out.y)) < 4.0,
        "the galley sailed out: {}",
        at(&world, galley_e)
    );
    let s = at(&world, soldier_e);
    assert!(
        sea().shore_at(s.z) - s.x < 8.0,
        "the soldier went to the shore and stopped: {s}"
    );
    let g = at(&world, galleon_e);
    assert!(
        g.x - sea().deep_at(g.z) < 3.0,
        "the galleon stopped where the deep water ends: {g}"
    );
}

#[test]
fn a_ship_fights_ships_before_the_shore() {
    let mut world = coast();
    let shore = sea().shore_at(0.0);
    let (_, galley) = put(&mut world, "galley", ME, shore + 4.0, 0.0);
    let (boat, boat_e) = put(&mut world, "fishing_boat", THEM, shore + 8.0, 4.0);
    // An enemy soldier on the shore beside the galley, nearer than the boat, within its reach.
    let (_, soldier) = put(&mut world, "militia", THEM, shore - 1.5, 0.0);
    let (galley_hp, soldier_hp) = (hp(&world, galley), hp(&world, soldier));
    run(&mut world, 3);
    assert!(
        hp(&world, boat_e) < data(&world).units["fishing_boat"].hp,
        "the galley shot the boat first"
    );
    assert_eq!(hp(&world, soldier), soldier_hp, "and not yet the soldier");
    run(&mut world, 27);
    assert!(!alive(&world, boat), "the galley sank the fishing boat");
    assert_eq!(
        hp(&world, galley),
        galley_hp,
        "the soldier could not strike the galley"
    );
    let s = at(&world, soldier);
    assert_eq!(surface(s), Surface::Land, "nor waded after it: {s}");
}

#[test]
fn the_fire_ship_burns_every_ship_round_it() {
    let mut world = coast();
    let x = sea().deep_at(0.0) + 6.0;
    let (_, fire) = put(&mut world, "fire_ship", ME, x, 0.0);
    let (_, a) = put(&mut world, "galley", THEM, x + 3.0, 0.0);
    let (_, b) = put(&mut world, "galley", THEM, x + 3.0, 2.5);
    combat::set_stance(&mut world, a, combat::Stance::Passive);
    combat::set_stance(&mut world, b, combat::Stance::Passive);
    let full = hp(&world, a);
    run(&mut world, 5);
    assert!(hp(&world, fire) > 0.0);
    assert!(
        hp(&world, a) < full && hp(&world, b) < full,
        "both galleys burn: {} and {}",
        hp(&world, a),
        hp(&world, b)
    );
}

#[test]
fn the_coastal_tower_shoots_ships() {
    let mut world = coast();
    on_shore(&mut world, "coastal_tower", ME, 0.0);
    let (_, galley) = put(&mut world, "galley", THEM, sea().shore_at(0.0) + 7.0, 0.0);
    combat::set_stance(&mut world, galley, combat::Stance::Passive);
    let full = hp(&world, galley);
    run(&mut world, 10);
    assert!(hp(&world, galley) < full, "struck: {}", hp(&world, galley));
}

#[test]
fn a_trade_ship_brings_home_a_third_more_gold_than_a_caravan() {
    let mut world = coast();
    // Where the shore runs straightest out, 70 m apart.
    let home = on_shore(&mut world, "harbour", ME, 0.0);
    let away = on_shore(&mut world, "harbour", ME, 70.0);
    let (ship, _) = put(&mut world, "trade_ship", ME, sea().shore_at(0.0) + 7.0, 0.0);
    let gold = |w: &World| w.get_resource::<Stocks>().unwrap().0[&ME].gold;
    let before = gold(&world);
    order(
        &mut world,
        ME,
        CommandKind::Trade {
            units: vec![ship],
            market: away,
        },
    );
    // Out 70 m and back at 4.2 m/s, with the way round the piers: one run.
    run(&mut world, 45);
    let centre = |id: SimId| {
        let e = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(id)
            .unwrap();
        at(&world, e)
    };
    let distance = centre(home).distance(centre(away));
    let per_metre = data(&world).rules.market.gold_per_metre;
    let one_run =
        (f64::from(distance) * f64::from(per_metre) * f64::from(1.3f32) * economy::MICRO as f64)
            .round() as u64;
    assert_eq!(gold(&world) - before, one_run, "one run home, {distance} m");
}

#[test]
fn a_ship_near_a_harbour_or_dockyard_mends_two_a_second() {
    let mut world = coast();
    on_shore(&mut world, "harbour", ME, 0.0);
    let shore = sea().shore_at(0.0);
    let (_, near) = put(&mut world, "galley", ME, shore + 7.0, 0.0);
    let (_, far) = put(&mut world, "galley", ME, shore + 7.0, 40.0);
    let (_, theirs) = put(&mut world, "galley", THEM, shore + 7.0, -6.0);
    let (_, soldier) = put(&mut world, "militia", ME, shore - 6.0, 0.0);
    for e in [near, far, theirs] {
        combat::set_stance(&mut world, e, combat::Stance::Passive);
        world.query_mut::<&mut Health>().get_mut(e).unwrap().hp = 50.0;
    }
    world
        .query_mut::<&mut Health>()
        .get_mut(soldier)
        .unwrap()
        .hp = 20.0;
    run(&mut world, 1);
    assert!(
        (hp(&world, near) - 52.0).abs() < 1e-3,
        "2 a second beside the harbour: {}",
        hp(&world, near)
    );
    assert_eq!(hp(&world, far), 50.0, "not 40 m off");
    assert_eq!(hp(&world, theirs), 50.0, "nor another player's");
    assert_eq!(
        hp(&world, soldier),
        20.0,
        "the harbour mends ships, not soldiers"
    );
    let d = data(&world);
    assert_eq!(
        d.buildings["dockyard"].heal, d.buildings["harbour"].heal,
        "the dockyard mends as the harbour does"
    );
}
