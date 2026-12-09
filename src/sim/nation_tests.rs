//! A nation's bonuses at work (design document, section 6): a test nation, played by the first
//! player of the test duel, with one bonus of every kind; the second player plays the repository's
//! nation and has none of them.

use gizmo::prelude::*;

use super::*;
use crate::data::{Age, AgeBonus, Cost, Effect, NationDef, Stat};

const MINE: PlayerId = PlayerId(0);
const THEIRS: PlayerId = PlayerId(1);

/// A nation with a bonus of every kind, on existing things: more food and a second scout at the
/// start; faster cavalry, cheaper farms, stronger watch towers; the ox cart in the Tribal Age; archers reaching a metre further from the Kingdom Age; the blacksmith its own,
/// standing in for the mill.
fn testland() -> NationDef {
    NationDef {
        id: "testland".into(),
        name: "Testland".into(),
        description: None,
        starting_bonus: Cost {
            food: 100,
            wood: 0,
            gold: 0,
        },
        starting_units: vec!["scout".into()],
        bonuses: vec![
            Effect::Multiply {
                tag: "cavalry".into(),
                stat: Stat::Speed,
                by: 1.15,
            },
            Effect::Multiply {
                tag: "farm".into(),
                stat: Stat::Cost,
                by: 0.75,
            },
            Effect::Multiply {
                tag: "watch_tower".into(),
                stat: Stat::Hp,
                by: 1.3,
            },
            Effect::Unlock {
                id: "ox_cart".into(),
                age: Age::Tribal,
            },
        ],
        age_bonuses: vec![AgeBonus {
            age: Age::Kingdom,
            effects: vec![Effect::Add {
                tag: "archer".into(),
                stat: Stat::Range,
                amount: 1.0,
            }],
        }],
        unique_unit: None,
        super_unit: None,
        unique_building: Some("blacksmith".into()),
        replaces: [("mill".to_string(), "blacksmith".to_string())].into(),
        techs: Vec::new(),
        packs: None,
    }
}

/// The test duel, the first player playing [`testland`]; no raids.
fn world() -> World {
    let mut data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    data.rules.waves.clear();
    data.nations.insert("testland".into(), testland());
    let mut scenario = Scenario::test_duel();
    scenario.players[0].nation = "testland".into();
    let mut world = World::new();
    setup(&mut world, data, &scenario).expect("the test duel sets up");
    world
}

fn data(world: &World) -> GameData {
    world.get_resource::<GameData>().unwrap().clone()
}

fn stock(world: &World, player: PlayerId) -> Stock {
    world.get_resource::<Stocks>().unwrap().0[&player]
}

fn count(world: &World, player: PlayerId, kind: &str) -> usize {
    world
        .query::<&SimUnit>()
        .iter()
        .filter(|u| u.owner == player && u.kind == kind)
        .count()
}

/// Somewhere open beside `player`'s town center.
fn beside_base(_: &World, player: PlayerId, metres: f32) -> Vec2 {
    let base = Scenario::test_duel().players[player.0 as usize].base;
    base + Scenario::facing(base) * metres
}

#[test]
fn a_nation_starts_with_its_stock_and_its_units() {
    let world = world();
    let start = data(&world).rules.starting_stock;
    assert_eq!(
        stock(&world, MINE).whole(crate::data::Resource::Food),
        u64::from(start.food) + 100
    );
    assert_eq!(
        stock(&world, THEIRS).whole(crate::data::Resource::Food),
        u64::from(start.food)
    );
    assert_eq!(
        count(&world, MINE, "scout"),
        count(&world, THEIRS, "scout") + 1,
        "a second scout"
    );
}

#[test]
fn a_nations_bonuses_hold_from_the_start() {
    let mut world = world();
    let d = data(&world);
    // Its cavalry walk faster, the scouts it started with among them.
    let speeds: Vec<(PlayerId, f32)> = world
        .query::<(&SimUnit, &gizmo::ai::NavAgent)>()
        .iter()
        .filter(|(u, _)| u.kind == "scout")
        .map(|(u, a)| (u.owner, a.max_speed))
        .collect();
    for (owner, speed) in speeds {
        let want = if owner == MINE {
            d.units["scout"].speed * 1.15
        } else {
            d.units["scout"].speed
        };
        assert!(
            (speed - want).abs() < 1e-4,
            "player {}'s scout walks {speed}, not {want}",
            owner.0
        );
    }
    // Its farms cost three quarters, rounded.
    let farm = d.buildings["farm"].cost;
    assert_eq!(
        modifiers::price(&world, MINE, "farm").wood,
        (f64::from(farm.wood) * 0.75).round() as u32
    );
    assert_eq!(modifiers::price(&world, THEIRS, "farm"), farm);
    let before = stock(&world, MINE).whole(crate::data::Resource::Wood);
    let at = beside_base(&world, MINE, 16.0);
    construction::place(&mut world, MINE, "farm", at).expect("a farm can stand there");
    assert_eq!(
        before - stock(&world, MINE).whole(crate::data::Resource::Wood),
        u64::from(modifiers::price(&world, MINE, "farm").wood),
        "paid the nation's price"
    );
    // Its watch towers stand stronger: a finished one has the factor's hit points.
    let tower = d.buildings["watch_tower"].clone();
    let at = beside_base(&world, MINE, -16.0);
    let (_, e) =
        building::spawn(&mut world, &tower, MINE, Vec3::new(at.x, 0.0, at.y)).expect("open ground");
    let max = world.query::<&Health>().get(e).unwrap().max;
    assert!((max - tower.hp * 1.3).abs() < 1e-3, "{max}");
    assert_eq!(
        modifiers::max_hp(&world, THEIRS, "watch_tower"),
        Some(tower.hp)
    );
}

#[test]
fn a_nation_opens_things_before_their_age() {
    let mut world = world();
    let d = data(&world);
    assert!(
        nation::open_now(&world, MINE, "ox_cart"),
        "in the Tribal Age"
    );
    assert!(
        !nation::open_now(&world, THEIRS, "ox_cart"),
        "the others wait for its own age"
    );
    assert_eq!(
        nation::opens(&world, THEIRS, "ox_cart"),
        Some(d.units["ox_cart"].age)
    );
    let mut stocks = world.get_resource_mut::<Stocks>().unwrap();
    for p in [MINE, THEIRS] {
        stocks.0.insert(
            p,
            Stock::from_cost(Cost {
                food: 500,
                wood: 500,
                gold: 500,
            }),
        );
    }
    drop(stocks);
    for (p, may) in [(MINE, true), (THEIRS, false)] {
        let at = beside_base(&world, p, 18.0);
        let (granary, _) = building::spawn(
            &mut world,
            &d.buildings["granary"],
            p,
            Vec3::new(at.x, 0.0, at.y),
        )
        .expect("open ground");
        let trained = production::train(&mut world, p, granary, "ox_cart");
        assert_eq!(trained.is_ok(), may, "player {}: {trained:?}", p.0);
        if !may {
            assert!(matches!(trained, Err(production::Refused::TooEarly)));
        }
    }
}

#[test]
fn a_nations_age_bonus_waits_for_its_age() {
    let mut world = world();
    let archer = data(&world).units["archer"].clone();
    let range = |w: &World, p| combat::attack_of(w, p, &archer).unwrap().range;
    let base = archer.attack.as_ref().unwrap().range;
    assert_eq!(range(&world, MINE), base, "not in the Tribal Age");
    world
        .get_resource_mut::<Ages>()
        .unwrap()
        .0
        .insert(MINE, Age::Kingdom);
    age::reach(&mut world, MINE, Age::Kingdom);
    age::reach(&mut world, THEIRS, Age::Kingdom);
    assert_eq!(range(&world, MINE), base + 1.0);
    assert_eq!(
        range(&world, THEIRS),
        base,
        "the other nation's archers do not"
    );
}

#[test]
fn a_nations_own_building_is_its_alone_and_stands_in_for_the_one_it_replaces() {
    let mut world = world();
    for p in [MINE, THEIRS] {
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(p, Age::Kingdom);
    }
    assert!(nation::open_now(&world, MINE, "blacksmith"));
    assert_eq!(
        nation::opens(&world, THEIRS, "blacksmith"),
        None,
        "another nation's own"
    );
    assert_eq!(
        nation::opens(&world, MINE, "mill"),
        None,
        "replaced by its own"
    );
    assert!(nation::open_now(&world, THEIRS, "mill"));
    let at = beside_base(&world, THEIRS, 18.0);
    assert!(matches!(
        construction::place(&mut world, THEIRS, "blacksmith", at),
        Err(construction::Refused::Unknown)
    ));
    let at = beside_base(&world, MINE, 18.0);
    assert!(matches!(
        construction::place(&mut world, MINE, "mill", at),
        Err(construction::Refused::Unknown)
    ));
    assert!(construction::place(&mut world, MINE, "blacksmith", at).is_ok());
}

/// A nation's bonus is in the state hash: two matches differing only in it differ.
#[test]
fn a_nations_bonuses_are_part_of_the_state() {
    let mut plain = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    plain.rules.waves.clear();
    let mut w = World::new();
    setup(&mut w, plain, &Scenario::test_duel()).unwrap();
    assert_ne!(state_hash(&w), state_hash(&world()));
}

/// Every nation of the repository's data starts a match against the next and plays its first
/// minute, the same twice.
#[test]
fn every_nation_starts_and_plays_a_match() {
    let data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    let nations: Vec<String> = data.nations.keys().cloned().collect();
    assert_eq!(nations.len(), 4, "the design document's four");
    for (i, nation) in nations.iter().enumerate() {
        let pair = [nation.clone(), nations[(i + 1) % nations.len()].clone()];
        let play = || {
            let mut world = World::new();
            setup(
                &mut world,
                data.clone(),
                &Scenario::test_duel().with_nations(&pair),
            )
            .unwrap_or_else(|e| panic!("{pair:?}: {e}"));
            for _ in 0..60 * HZ {
                step(&mut world);
            }
            state_hash(&world)
        };
        assert_eq!(play(), play(), "{pair:?} plays the same twice");
    }
}

/// The castle trains its owner's nation's own soldier and no other nation's: an Ottoman castle
/// the janissary, a Mongol one the mangudai.
#[test]
fn a_castle_trains_its_nations_own_soldier_alone() {
    let data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    let mut world = World::new();
    let nations = ["ottoman".to_string(), "mongol".to_string()];
    setup(
        &mut world,
        data.clone(),
        &Scenario::test_duel().with_nations(&nations),
    )
    .unwrap();
    for (p, own, other) in [
        (MINE, "janissary", "mangudai"),
        (THEIRS, "mangudai", "janissary"),
    ] {
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(p, Age::Empire);
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            p,
            Stock::from_cost(Cost {
                food: 2000,
                wood: 2000,
                gold: 2000,
            }),
        );
        let base = Scenario::test_duel().players[p.0 as usize].base;
        let castle = (0..36)
            .find_map(|k| {
                let turn = k as f32 * std::f32::consts::TAU / 12.0;
                let at = base + Vec2::new(turn.cos(), turn.sin()) * (18.0 + 4.0 * (k / 12) as f32);
                building::spawn(
                    &mut world,
                    &data.buildings["castle"],
                    p,
                    Vec3::new(at.x, 0.0, at.y),
                )
                .ok()
            })
            .expect("open ground for a castle")
            .0;
        assert!(
            production::train(&mut world, p, castle, own).is_ok(),
            "player {} trains the {own}",
            p.0
        );
        assert!(
            production::train(&mut world, p, castle, other).is_err(),
            "player {} may not train the {other}",
            p.0
        );
    }
}

/// The Ottomans build the foundry an age early and the külliye in the temple's place; the Mongols
/// wait for the Sovereignty Age and build the temple.
#[test]
fn the_ottomans_build_the_foundry_early_and_the_kulliye_for_a_temple() {
    let data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    let mut world = World::new();
    let nations = ["ottoman".to_string(), "mongol".to_string()];
    setup(
        &mut world,
        data,
        &Scenario::test_duel().with_nations(&nations),
    )
    .unwrap();
    for p in [MINE, THEIRS] {
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(p, Age::Empire);
        world.get_resource_mut::<Stocks>().unwrap().0.insert(
            p,
            Stock::from_cost(Cost {
                food: 5000,
                wood: 5000,
                gold: 5000,
            }),
        );
    }
    let place = |world: &mut World, p: PlayerId, kind: &str, metres: f32| {
        construction::place(world, p, kind, beside_base(world, p, metres))
    };
    assert!(
        place(&mut world, MINE, "foundry", 18.0).is_ok(),
        "the Ottomans' foundry in the Empire Age"
    );
    assert!(
        matches!(
            place(&mut world, THEIRS, "foundry", 18.0),
            Err(construction::Refused::TooEarly)
        ),
        "the Mongols wait"
    );
    assert!(place(&mut world, MINE, "kulliye", 30.0).is_ok());
    assert!(matches!(
        place(&mut world, MINE, "temple", 30.0),
        Err(construction::Refused::Unknown)
    ));
    assert!(place(&mut world, THEIRS, "temple", 30.0).is_ok());
    assert!(matches!(
        place(&mut world, THEIRS, "kulliye", 42.0),
        Err(construction::Refused::Unknown)
    ));
}
