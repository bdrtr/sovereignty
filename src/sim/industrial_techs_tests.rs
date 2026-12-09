//! The Industrial Age's technologies (design document, section 7, "Sanayi Çağı teknolojileri").

use gizmo::prelude::*;

use super::region::{RegionKind, Regions};
use super::*;
use crate::data::{Age, Cost, Resource, Stat};

const ME: PlayerId = PlayerId(0);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    // No region tax: what is counted is what the factories make.
    data.rules.regions.tax = 0.0;
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
    world.get_resource_mut::<Stocks>().unwrap().0.insert(
        ME,
        Stock::from_cost(Cost {
            food: 5000,
            wood: 5000,
            gold: 5000,
        }),
    );
    world
        .get_resource_mut::<age::Ages>()
        .unwrap()
        .0
        .insert(ME, Age::Industrial);
    world
}

/// A finished building of `ME`'s of `kind`, on open ground round its town center.
fn building_of(world: &mut World, kind: &str) -> SimId {
    let def = world.get_resource::<GameData>().unwrap().buildings[kind].clone();
    let base = Scenario::test_duel().players[0].base;
    (0..48)
        .find_map(|k| {
            let (distance, turn) = (
                16.0 + 4.0 * (k / 12) as f32,
                k as f32 * std::f32::consts::TAU / 12.0,
            );
            building::spawn(
                world,
                &def,
                ME,
                Vec3::new(
                    base.x + turn.cos() * distance,
                    0.0,
                    base.y + turn.sin() * distance,
                ),
            )
            .ok()
        })
        .unwrap_or_else(|| panic!("no open ground for a {kind}"))
        .0
}

fn factor(world: &World, unit: &str, stat: Stat) -> f32 {
    let def = world.get_resource::<GameData>().unwrap().units[unit].clone();
    world
        .get_resource::<Modifiers>()
        .map_or(1.0, |m| m.factor(ME, &modifiers::unit_tags(&def), stat))
}

#[test]
fn six_technologies_one_at_each_industrial_building_at_the_tables_costs() {
    let world = duel();
    let data = world.get_resource::<GameData>().unwrap();
    for (id, building, (food, wood, gold)) in [
        ("steam_engine", "station", (0, 500, 400)),
        ("firearm_reform", "barracks", (600, 0, 500)),
        ("mass_production", "factory", (0, 400, 400)),
        ("telegraph_network", "town_center", (0, 300, 300)),
        ("steel_casting", "foundry", (400, 0, 400)),
        ("steam_ship", "dockyard", (0, 400, 300)),
    ] {
        let t = &data.techs[id];
        assert_eq!(
            (
                t.age,
                t.building.as_str(),
                t.cost.food,
                t.cost.wood,
                t.cost.gold
            ),
            (Age::Industrial, building, food, wood, gold),
            "{id}"
        );
    }
}

#[test]
fn steam_engine_and_steam_ship_open_the_locomotive_and_the_frigate() {
    let mut world = duel();
    let station = building_of(&mut world, "station");
    assert_eq!(
        production::train(&mut world, ME, station, "steam_locomotive"),
        Err(production::Refused::NeedsTech)
    );
    for (unit, tech) in [
        ("steam_locomotive", "steam_engine"),
        ("steam_frigate", "steam_ship"),
    ] {
        assert!(
            !nation::open_now(&world, ME, unit),
            "{unit} not offered before {tech}"
        );
        tech::complete(&mut world, ME, tech);
        assert!(
            nation::open_now(&world, ME, unit),
            "{unit} offered after {tech}"
        );
    }
    assert_eq!(
        production::train(&mut world, ME, station, "steam_locomotive"),
        Ok(())
    );
    for ship in ["galley", "galleon", "steam_frigate", "transport_ship"]
        .into_iter()
        .filter(|s| {
            world
                .get_resource::<GameData>()
                .unwrap()
                .units
                .contains_key(*s)
        })
    {
        assert!(
            (factor(&world, ship, Stat::Speed) - 1.1).abs() < 1e-6,
            "{ship} 10% faster"
        );
    }
    assert_eq!(
        factor(&world, "rifleman", Stat::Speed),
        1.0,
        "nothing on land"
    );
}

#[test]
fn mass_production_makes_a_factory_a_quarter_more() {
    let mut world = duel();
    let base = Scenario::test_duel().players[0].base;
    let def = world.get_resource::<GameData>().unwrap().buildings["factory"].clone();
    // Beside the town center: what it makes goes into the main stock.
    (0..24)
        .find_map(|k| {
            let turn = k as f32 * std::f32::consts::TAU / 24.0;
            building::spawn(
                &mut world,
                &def,
                ME,
                Vec3::new(base.x + 16.0 * turn.cos(), 0.0, base.y + 16.0 * turn.sin()),
            )
            .ok()
        })
        .expect("open ground for a factory");
    let food = |w: &World| w.get_resource::<Stocks>().unwrap().0[&ME].whole(Resource::Food);
    let seconds = |w: &mut World, s: u32| (0..s * HZ).for_each(|_| step(w));
    let before = food(&world);
    seconds(&mut world, 20);
    let plain = food(&world) - before;
    tech::complete(&mut world, ME, "mass_production");
    let before = food(&world);
    seconds(&mut world, 20);
    assert_eq!(
        (plain, food(&world) - before),
        (20, 25),
        "1 a second, then 1.25"
    );
}

#[test]
fn the_telegraph_network_wires_every_linked_region_with_no_tower() {
    let mut world = duel();
    let base = Scenario::test_duel().players[0].base;
    let home = world.get_resource::<Regions>().unwrap().at(base).unwrap();
    let rich: Vec<_> = world
        .get_resource::<Regions>()
        .unwrap()
        .list
        .iter()
        .filter(|r| r.id != home && matches!(r.kind, RegionKind::Normal | RegionKind::Rich))
        .map(|r| r.id)
        .take(2)
        .collect();
    {
        let mut regions = world.get_resource_mut::<Regions>().unwrap();
        for r in regions.list.iter_mut() {
            if r.id == home {
                (r.owner, r.home) = (Some(ME), true);
            } else if r.id == rich[0] {
                (r.owner, r.linked) = (Some(ME), true);
            } else if r.id == rich[1] {
                (r.owner, r.linked) = (Some(ME), false);
            }
        }
    }
    assert!(
        telegraph::wired(&world, ME).is_empty(),
        "no tower, no network"
    );
    tech::complete(&mut world, ME, "telegraph_network");
    let wired = telegraph::wired(&world, ME);
    assert!(
        wired.contains(&home) && wired.contains(&rich[0]),
        "the home and the linked region"
    );
    assert!(!wired.contains(&rich[1]), "held but cut off: not wired");
    assert!(
        telegraph::wired(&world, PlayerId(1))
            .iter()
            .all(|r| *r != rich[0]),
        "the rival's own"
    );
}

#[test]
fn steel_casting_puts_a_fifth_on_the_guns_and_nothing_else() {
    let mut world = duel();
    tech::complete(&mut world, ME, "steel_casting");
    for gun in ["cannon", "field_gun", "steam_frigate"] {
        assert!(
            (factor(&world, gun, Stat::Attack) - 1.2).abs() < 1e-6,
            "{gun}"
        );
    }
    for other in ["galleon", "rifleman", "janissary"]
        .into_iter()
        .filter(|u| {
            world
                .get_resource::<GameData>()
                .unwrap()
                .units
                .contains_key(*u)
        })
    {
        assert_eq!(factor(&world, other, Stat::Attack), 1.0, "{other}");
    }
}

/// The Firearm Reform: each line's fourth unit becomes a rifleman in the field and where it was
/// trained; a line not raised so far stays, and goes on to riflemen when it is raised.
#[test]
fn the_firearm_reform_turns_the_fourth_tiers_into_riflemen() {
    let mut world = duel();
    let data = world.get_resource::<GameData>().unwrap().clone();
    let spawn =
        |w: &mut World, kind: &str| unit::spawn(w, &data.units[kind], ME, Vec3::new(2.0, 0.0, 2.0));
    for line in [
        "long_swordsman_line",
        "guard_line",
        "crossbowman_line",
        "heavy_crossbowman_line",
    ] {
        tech::complete(&mut world, ME, line);
    }
    let soldiers: Vec<SimId> = ["guard", "heavy_crossbowman", "pikeman"]
        .iter()
        .map(|k| spawn(&mut world, k))
        .collect();
    tech::complete(&mut world, ME, "firearm_reform");
    let kind = |w: &World, id: SimId| {
        w.query::<&SimUnit>()
            .get(w.get_resource::<SimIndex>().unwrap().entity(id).unwrap())
            .unwrap()
            .kind
            .clone()
    };
    assert_eq!(
        soldiers
            .iter()
            .map(|s| kind(&world, *s))
            .collect::<Vec<_>>(),
        ["rifleman", "rifleman", "pikeman"]
    );
    let m = world.get_resource::<Modifiers>().unwrap().clone();
    assert_eq!(
        (
            m.converted(ME, "swordsman"),
            m.converted(ME, "archer"),
            m.converted(ME, "militia")
        ),
        ("rifleman".into(), "rifleman".into(), "militia".into())
    );
    // The spear line raised after the reform: its pikemen go on to riflemen.
    for line in ["spearman_line", "pikeman_line", "halberdier_line"] {
        tech::complete(&mut world, ME, line);
    }
    assert_eq!(kind(&world, soldiers[2]), "rifleman");
    let range = building_of(&mut world, "archery_range");
    assert_eq!(
        production::train(&mut world, ME, range, "rifleman"),
        Ok(()),
        "the archery range trains riflemen in its crossbowmen's place"
    );
}
