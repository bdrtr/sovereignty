//! The nations' Industrial Age bonuses (design document, section 6, "Sanayi Çağı bonusları"), each
//! from that age on and for its own players alone.

use gizmo::prelude::*;

use super::*;
use crate::data::{Age, Cost, Resource};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// A duel with `ME` playing `nation` and `THEM` another, both in the Sovereignty Age.
fn world(nation: &str) -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    // No region tax: what is counted is what the factories and carts bring.
    data.rules.regions.tax = 0.0;
    let rival = if nation == "england" {
        "ottoman"
    } else {
        "england"
    };
    let mut world = World::new();
    setup(
        &mut world,
        data,
        &Scenario::test_duel().with_nations(&[nation.into(), rival.into()]),
    )
    .expect("the duel sets up");
    for p in [ME, THEM] {
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            p,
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
            .insert(p, Age::Sovereignty);
    }
    world
}

fn industrial(world: &mut World) {
    for p in [ME, THEM] {
        age::reach(world, p, Age::Industrial);
    }
}

fn unit_def(world: &World, kind: &str) -> crate::data::UnitDef {
    world.get_resource::<GameData>().unwrap().units[kind].clone()
}

fn damage(world: &World, player: PlayerId, kind: &str) -> f32 {
    combat::attack_of(world, player, &unit_def(world, kind))
        .unwrap()
        .damage
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// A finished building of `ME`'s of `kind`, `distance` metres from its town center.
fn near_base(world: &mut World, kind: &str, distance: f32) -> (SimId, Entity) {
    let def = world.get_resource::<GameData>().unwrap().buildings[kind].clone();
    let base = Scenario::test_duel().players[0].base;
    (0..24)
        .find_map(|k| {
            let turn = k as f32 * std::f32::consts::TAU / 24.0;
            building::spawn(
                world,
                &def,
                ME,
                Vec3::new(
                    base.x + distance * turn.cos(),
                    0.0,
                    base.y + distance * turn.sin(),
                ),
            )
            .ok()
        })
        .unwrap_or_else(|| panic!("no open ground for a {kind}"))
}

#[test]
fn nizam_i_cedid_cheaper_riflemen_and_harder_field_guns() {
    let mut world = world("ottoman");
    let before = (
        modifiers::price(&world, ME, "rifleman"),
        damage(&world, ME, "field_gun"),
    );
    assert_eq!(
        before.0,
        Cost {
            food: 60,
            wood: 0,
            gold: 50
        },
        "not before the Industrial Age"
    );
    industrial(&mut world);
    assert_eq!(
        modifiers::price(&world, ME, "rifleman"),
        Cost {
            food: 51,
            wood: 0,
            gold: 43
        },
        "15% off"
    );
    assert!(close(damage(&world, ME, "field_gun"), before.1 * 1.15));
    assert_eq!(
        modifiers::price(&world, THEM, "rifleman"),
        Cost {
            food: 60,
            wood: 0,
            gold: 50
        },
        "the Ottomans' alone"
    );
}

/// Atlı Posta: dragoons 20% faster; an ox cart hauls 120 a trip, not 60.
#[test]
fn atli_posta_faster_dragoons_and_ox_carts_hauling_twice() {
    let mut world = world("mongol");
    let speed = |w: &World| modifiers::unit_speed(w, ME, "dragoon").unwrap();
    let before = speed(&world);
    industrial(&mut world);
    assert!(
        close(speed(&world), before * 1.2),
        "{} after {before}",
        speed(&world)
    );
    let (granary, entity) = near_base(&mut world, "granary", 45.0);
    for _ in 0..60 {
        assert!(depot::deliver(
            &mut world,
            ME,
            entity,
            Resource::Gold,
            10 * economy::MICRO
        ));
    }
    let at = world.query::<&Transform>().get(entity).unwrap().position;
    let ox_cart = unit_def(&world, "ox_cart");
    let cart = unit::spawn(&mut world, &ox_cart, ME, at + Vec3::new(0.0, 0.0, 5.0));
    let gold = |w: &World| w.get_resource::<Stocks>().unwrap().0[&ME].whole(Resource::Gold);
    let before = gold(&world);
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: ME,
            step: 0,
            kind: CommandKind::Haul {
                units: vec![cart],
                from: granary,
                to: None,
            },
        });
    for _ in 0..90 * HZ {
        step(&mut world);
    }
    let got = gold(&world) - before;
    assert!(
        got >= 120 && got % 120 == 0,
        "whole loads of 120 home: {got}"
    );
}

/// Saray Atölyeleri: a factory makes 20% more; a telegraph tower costs half.
#[test]
fn saray_atolyeleri_busier_factories_and_cheap_telegraph_towers() {
    let mut world = world("byzantine");
    assert_eq!(
        modifiers::price(&world, ME, "telegraph_tower"),
        Cost {
            food: 0,
            wood: 150,
            gold: 150
        }
    );
    industrial(&mut world);
    assert_eq!(
        modifiers::price(&world, ME, "telegraph_tower"),
        Cost {
            food: 0,
            wood: 75,
            gold: 75
        }
    );
    assert_eq!(
        modifiers::price(&world, THEM, "telegraph_tower"),
        Cost {
            food: 0,
            wood: 150,
            gold: 150
        }
    );
    near_base(&mut world, "factory", 16.0);
    let food = |w: &World| w.get_resource::<Stocks>().unwrap().0[&ME].whole(Resource::Food);
    let before = food(&world);
    for _ in 0..20 * HZ {
        step(&mut world);
    }
    assert_eq!(food(&world) - before, 24, "1.2 a second");
}

/// Erken Sanayi: the factory and the locomotive a quarter cheaper; the frigate a metre further.
#[test]
fn erken_sanayi_cheaper_factories_and_locomotives_and_a_longer_reaching_frigate() {
    let mut world = world("england");
    let range = |w: &World, p| {
        combat::attack_of(w, p, &unit_def(w, "steam_frigate"))
            .unwrap()
            .range
    };
    let before = range(&world, ME);
    industrial(&mut world);
    assert_eq!(
        modifiers::price(&world, ME, "factory"),
        Cost {
            food: 0,
            wood: 300,
            gold: 225
        }
    );
    assert_eq!(
        modifiers::price(&world, ME, "steam_locomotive"),
        Cost {
            food: 0,
            wood: 188,
            gold: 113
        }
    );
    // On top of England's warships' metre from the start.
    let own = unit_def(&world, "steam_frigate").attack.unwrap().range;
    assert!(
        close(before, own + 1.0) && close(range(&world, ME), own + 2.0),
        "{before}, then {}",
        range(&world, ME)
    );
    assert!(close(range(&world, THEM), own), "England's alone");
    assert_eq!(
        modifiers::price(&world, ME, "horse_wagon"),
        Cost {
            food: 0,
            wood: 80,
            gold: 60
        },
        "its rails' quarter off is the rails' alone"
    );
}
