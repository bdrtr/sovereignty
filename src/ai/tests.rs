//! The strategy layer: what it pursues in the situations section 12 names, and what it knows in a
//! real match.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::own::Own;
use super::perception::{perceive, Memory, Perception};
use super::strategy::weigh;
use super::{think, AiPlayers};
use crate::data::ai::{Input, Priority};
use crate::data::{GameData, StrategyRules};
use crate::sim::{
    self, Command, CommandKind, CommandQueue, Health, PlayerId, Scenario, SimClock, SimIndex,
    SimUnit, HZ,
};

const HUMAN: PlayerId = PlayerId(0);
const COMPUTER: PlayerId = PlayerId(1);

fn data() -> GameData {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    data
}

fn rules() -> StrategyRules {
    data().ai.expect("data/ai/").strategy
}

/// A match's first minute: three villagers of twenty, nothing seen, nothing held, poor.
fn opening() -> Perception {
    Perception {
        inputs: BTreeMap::from([
            (Input::VillagerShortfall, 0.8),
            (Input::IdleVillagers, 0.0),
            (Input::Depleted, 0.0),
            (Input::EnemyArmy, 0.5),
            (Input::OwnArmy, 0.5),
            (Input::SinceAttack, 0.1),
            (Input::OpenRegions, 1.0),
            (Input::PointsBehind, 0.5),
            (Input::Threat, 0.0),
            (Input::BaseSafe, 1.0),
            (Input::Losses, 0.0),
            (Input::AgeAffordable, 0.3),
            (Input::AgeReady, 0.5),
            (Input::RivalAhead, 0.0),
            (Input::WonderAffordable, 0.0),
        ]),
        next_age: true,
        wonder_open: false,
        region_open: true,
        enemy_army: 0.0,
        enemy_units: BTreeMap::new(),
        intruders: Vec::new(),
    }
}

fn with(mut p: Perception, set: &[(Input, f32)]) -> Perception {
    for (input, value) in set {
        p.inputs.insert(*input, *value);
    }
    p
}

/// What every personality pursues on `p`, from scratch.
fn chosen(p: &Perception) -> Vec<(String, Priority)> {
    let rules = rules();
    rules
        .personalities
        .keys()
        .map(|id| (id.clone(), weigh(p, &rules, id, None).chosen))
        .collect()
}

fn all(p: &Perception, priority: Priority) {
    for (id, got) in chosen(p) {
        assert_eq!(
            got,
            priority,
            "the {id}: {:?}",
            weigh(p, &rules(), &id, None).scores
        );
    }
}

#[test]
fn at_the_start_everyone_minds_the_economy() {
    all(&opening(), Priority::Economy);
}

#[test]
fn rivals_in_the_base_turn_everyone_to_defence() {
    all(
        &with(
            opening(),
            &[
                (Input::Threat, 0.7),
                (Input::BaseSafe, 0.3),
                (Input::Losses, 0.4),
            ],
        ),
        Priority::Defence,
    );
}

#[test]
fn with_the_villagers_there_and_the_age_paid_for_everyone_advances() {
    let p = with(
        opening(),
        &[
            (Input::VillagerShortfall, 0.0),
            (Input::AgeAffordable, 1.0),
            (Input::AgeReady, 1.0),
            (Input::OpenRegions, 0.2),
        ],
    );
    all(&p, Priority::Age);
    // There is no age past the last: never pursued.
    let last = Perception {
        next_age: false,
        ..p
    };
    assert!(chosen(&last).iter().all(|(_, got)| *got != Priority::Age));
}

#[test]
fn in_the_wonders_age_with_its_price_and_a_safe_base_the_architect_raises_one_and_no_one_without_wonder_victory(
) {
    let p = Perception {
        wonder_open: true,
        next_age: false,
        ..with(
            opening(),
            &[
                (Input::VillagerShortfall, 0.0),
                (Input::WonderAffordable, 1.0),
                (Input::OpenRegions, 0.2),
            ],
        )
    };
    let rules = rules();
    assert_eq!(
        weigh(&p, &rules, "architect", None).chosen,
        Priority::Wonder
    );
    let closed = Perception {
        wonder_open: false,
        ..p
    };
    assert!(chosen(&closed)
        .iter()
        .all(|(_, got)| *got != Priority::Wonder));
}

#[test]
fn rested_with_the_economy_standing_and_a_stronger_rival_seen_the_conqueror_goes_to_war() {
    let p = with(
        opening(),
        &[
            (Input::VillagerShortfall, 0.0),
            (Input::SinceAttack, 1.0),
            (Input::EnemyArmy, 0.7),
            (Input::OwnArmy, 0.3),
            (Input::OpenRegions, 0.2),
        ],
    );
    assert_eq!(
        weigh(&p, &rules(), "conqueror", None).chosen,
        Priority::Army
    );
}

#[test]
fn behind_on_points_with_regions_to_take_and_an_army_to_take_them_the_guardian_takes_regions() {
    let p = with(
        opening(),
        &[
            (Input::VillagerShortfall, 0.0),
            (Input::SinceAttack, 0.0),
            (Input::PointsBehind, 1.0),
            (Input::OwnArmy, 0.8),
            (Input::EnemyArmy, 0.2),
        ],
    );
    assert_eq!(
        weigh(&p, &rules(), "guardian", None).chosen,
        Priority::Regions
    );
    // Every region held: never pursued.
    let held = Perception {
        region_open: false,
        ..p
    };
    assert!(chosen(&held)
        .iter()
        .all(|(_, got)| *got != Priority::Regions));
}

#[test]
fn what_is_pursued_holds_against_one_scored_a_little_higher() {
    let rules = rules();
    // A threat at which the defence and the economy score within the stickiness of each other.
    let close = (0..100)
        .map(|i| {
            let t = i as f32 / 100.0;
            with(opening(), &[(Input::Threat, t), (Input::BaseSafe, 1.0 - t)])
        })
        .find(|p| {
            let s = weigh(p, &rules, "guardian", None).scores;
            (s[&Priority::Defence] - s[&Priority::Economy]).abs() < rules.sticky / 2.0
        })
        .expect("the defence rises past the economy somewhere");
    for current in [Priority::Economy, Priority::Defence] {
        assert_eq!(
            weigh(&close, &rules, "guardian", Some(current)).chosen,
            current
        );
    }
}

/// The duel with the human's base 60 m from the computer's, both starting with militia.
fn duel() -> World {
    let mut data = data();
    data.rules
        .start_units
        .extend(std::iter::repeat_n("militia".to_string(), 6));
    let mut scenario = Scenario::test_duel();
    let theirs = scenario.players[1].base;
    scenario.players[0].base = theirs + (-theirs).normalize() * 60.0;
    let mut world = World::new();
    sim::setup(&mut world, data, &scenario).expect("the duel sets up");
    super::start(&mut world, &[COMPUTER], 7);
    world
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * HZ {
        think(world);
        sim::step(world);
    }
}

fn units_of(world: &World, owner: PlayerId, kind: &str) -> Vec<(sim::SimId, Entity)> {
    let units = world.query::<&SimUnit>();
    world
        .get_resource::<SimIndex>()
        .unwrap()
        .iter()
        .filter(|(_, e)| {
            units
                .get(*e)
                .is_some_and(|u| u.owner == owner && u.kind == kind)
        })
        .collect()
}

#[test]
fn a_computer_player_knows_only_what_it_sees_and_turns_to_defence_when_rivals_walk_into_its_base() {
    let mut world = duel();
    run(&mut world, 2);
    let ais = world.get_resource::<AiPlayers>().unwrap().clone();
    let me = &ais.0[&COMPUTER];
    assert_eq!(me.priority, Priority::Economy, "{:?}", me.scores);
    assert!(["conqueror", "architect", "raider", "guardian"].contains(&me.personality.as_str()));

    // Its own militia fall; the human's march on its town center.
    for (_, e) in units_of(&world, COMPUTER, "militia") {
        world.query_mut::<&mut Health>().get_mut(e).unwrap().hp = 0.0;
    }
    let rules = rules();
    let mut memory = Memory::default();
    let own = |w: &World| Own::of(w, COMPUTER, &rules.villager).unwrap();
    let before = perceive(&world, &own(&world), &rules, 1.0, &mut memory).unwrap();
    assert_eq!(before.get(Input::Threat), 0.0);
    assert_eq!(
        before.enemy_army, 0.0,
        "the human's militia 60 m off are out of its sight: it knows of none"
    );
    let theirs = Scenario::test_duel().players[1].base;
    let step = world.get_resource::<SimClock>().unwrap().step;
    let units = units_of(&world, HUMAN, "militia")
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: HUMAN,
            step,
            kind: CommandKind::Move {
                units,
                to: theirs + Vec2::new(0.0, 12.0),
            },
        });
    let mut defended = false;
    for _ in 0..90 {
        run(&mut world, 1);
        if world
            .get_resource::<AiPlayers>()
            .unwrap()
            .priority(COMPUTER)
            == Some(Priority::Defence)
        {
            defended = true;
            break;
        }
    }
    assert!(
        defended,
        "{:?}",
        world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER].scores
    );
    let now = perceive(&world, &own(&world), &rules, 1.0, &mut memory).unwrap();
    assert!(
        now.get(Input::Threat) >= 0.4 && !now.intruders.is_empty(),
        "{now:?}"
    );
    assert!(
        now.enemy_army >= 4.0 * 60.0,
        "it knows of the militia it sees: {}",
        now.enemy_army
    );
}

/// A computer player alone in the duel for fifteen minutes, minute by minute: a probe for tuning
/// (`cargo test --release --lib ai::tests::alone -- --ignored --nocapture`).
#[test]
#[ignore]
fn alone() {
    // SOVEREIGNTY_PROBE_NATION: the nation the computer plays (the duel's own by default).
    let nation = std::env::var("SOVEREIGNTY_PROBE_NATION").unwrap_or_else(|_| "ottoman".into());
    let mut world = World::new();
    sim::setup(
        &mut world,
        data(),
        &Scenario::test_duel().with_nations(&[nation.clone(), nation]),
    )
    .unwrap();
    super::start(&mut world, &[COMPUTER], 3);
    let mut last: Vec<super::own::Villager> = Vec::new();
    for minute in 1..=12 {
        for _ in 0..60 {
            run(&mut world, 1);
            let now = Own::of(&world, COMPUTER, "villager").unwrap().villagers;
            for v in last.iter().filter(|v| !now.iter().any(|n| n.id == v.id)) {
                let hp = world
                    .get_resource::<SimIndex>()
                    .unwrap()
                    .entity(v.id)
                    .and_then(|e| world.query::<&Health>().get(e).map(|h| h.hp));
                println!(
                    "        lost villager {} at {:?}, last {:?}, hp now {hp:?}",
                    v.id.0, v.at, v.task
                );
            }
            last = now;
        }
        let own = Own::of(&world, COMPUTER, "villager").unwrap();
        let ai = world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER].clone();
        let mut kinds: Vec<String> = own
            .buildings
            .iter()
            .map(|b| format!("{}{}", b.kind, if b.finished { "" } else { "*" }))
            .collect();
        kinds.sort();
        let idle = own
            .villagers
            .iter()
            .filter(|v| v.task == sim::Task::Idle)
            .count();
        println!(
            "{minute:2} min: {:?} {:?}, villagers {} ({idle} idle), soldiers {}, pop {}/{}, stock {}/{}/{}, plan {:?}\n        {}",
            own.age,
            ai.priority,
            own.villagers.len(),
            own.soldiers.len(),
            own.population.used,
            own.population.cap,
            own.stock.whole(crate::data::Resource::Food),
            own.stock.whole(crate::data::Resource::Wood),
            own.stock.whole(crate::data::Resource::Gold),
            ai.plan,
            kinds.join(" ")
        );
    }
}

/// The plan for `priority`'s goal for the computer player of `world` now.
fn plan_for(world: &World, priority: Priority) -> Vec<super::plan::Act> {
    let data = world.get_resource::<GameData>().unwrap().clone();
    let ai = data.ai.clone().unwrap();
    let own = Own::of(world, COMPUTER, &ai.strategy.villager).unwrap();
    let measures = super::plan::Measures {
        villagers: ai.strategy.villagers_in(own.age),
        army: ai.plan.army.least as f32,
        attacked: false,
        region: false,
        defended: true,
    };
    let state = super::plan::facts(world, &own, &measures);
    let actions = super::plan::actions(world, &own, &data, &ai.plan);
    super::plan::plan(
        world,
        &state,
        &ai.plan.goals[&priority],
        &own,
        &data,
        &actions,
    )
    .expect("a plan")
}

fn start() -> World {
    let mut world = World::new();
    sim::setup(&mut world, data(), &Scenario::test_duel()).unwrap();
    world
}

#[test]
fn at_the_start_the_economy_trains_villagers_and_raises_the_three_drop_offs_in_the_goals_order() {
    use super::plan::Act::*;
    assert_eq!(
        plan_for(&start(), Priority::Economy),
        [
            TrainVillagers,
            Build("lumber_camp".into()),
            Build("mill".into()),
            Build("mining_camp".into())
        ]
    );
}

#[test]
fn advancing_from_the_first_age_raises_two_of_its_kinds_first_and_an_army_needs_barracks_not_scouts(
) {
    use super::plan::Act::*;
    let world = start();
    let age = plan_for(&world, Priority::Age);
    assert_eq!(age.last(), Some(&Advance));
    let mut built = age[..age.len() - 1].to_vec();
    built.sort();
    assert_eq!(
        built,
        [Build("lumber_camp".into()), Build("mill".into())],
        "the first two of age_kinds"
    );
    assert_eq!(
        plan_for(&world, Priority::Army),
        [
            Build("barracks".into()),
            TrainArmy("barracks".into()),
            Attack
        ]
    );
}

/// From the fourth age, its plan to advance goes by a foundry, a station and Iron Rail, the
/// Industrial Age's requirements; with the age turned off in the match's settings, there is none.
#[test]
fn from_the_fourth_age_the_plan_to_advance_raises_a_foundry_and_a_station_and_researches_iron_rail()
{
    use super::plan::Act::*;
    let mut world = start();
    world
        .get_resource_mut::<sim::Ages>()
        .unwrap()
        .0
        .insert(COMPUTER, crate::data::Age::Sovereignty);
    let age = plan_for(&world, Priority::Age);
    assert_eq!(age.last(), Some(&Advance), "{age:?}");
    for step in [
        Build("foundry".into()),
        Build("station".into()),
        Research("iron_rail".into()),
    ] {
        assert!(age.contains(&step), "{step:?} in {age:?}");
    }
    let station = age
        .iter()
        .position(|a| *a == Build("station".into()))
        .unwrap();
    assert!(
        station
            < age
                .iter()
                .position(|a| *a == Research("iron_rail".into()))
                .unwrap(),
        "researched at the station: {age:?}"
    );
    let mut data = world.get_resource::<GameData>().unwrap().clone();
    data.ages.remove(&crate::data::Age::Industrial);
    sim::replace_data(&mut world, data);
    assert!(
        plan_for(&world, Priority::Age).is_empty(),
        "no fifth age to reach"
    );
}

#[test]
fn a_nation_with_its_own_kind_in_place_of_a_common_one_plans_its_own() {
    use super::plan::Act::*;
    let mut world = start();
    world
        .get_resource_mut::<sim::Ages>()
        .unwrap()
        .0
        .insert(COMPUTER, crate::data::Age::Empire);
    let mut data = world.get_resource::<GameData>().unwrap().clone();
    data.ai.as_mut().unwrap().plan.goals.insert(
        Priority::Wonder,
        vec![crate::data::ai::Fact::Has("temple".into())],
    );
    sim::replace_data(&mut world, data);
    // The duel's players are Ottomans: their külliye stands in for the temple.
    assert_eq!(
        plan_for(&world, Priority::Wonder),
        [Build("kulliye".into())]
    );
}

#[test]
fn a_computer_player_alone_reaches_the_kingdom_age_in_ten_minutes_losing_no_one_and_plays_the_same_twice(
) {
    let play = |minutes: u32| {
        let mut world = start();
        super::start(&mut world, &[COMPUTER], 3);
        run(&mut world, minutes * 60);
        world
    };
    let world = play(10);
    let own = Own::of(&world, COMPUTER, "villager").unwrap();
    assert!(own.age >= crate::data::Age::Kingdom, "{:?}", own.age);
    assert!(
        own.villagers.len() >= 10,
        "{} villagers",
        own.villagers.len()
    );
    for kind in ["lumber_camp", "mill", "mining_camp", "house", "barracks"] {
        assert!(own.has(kind), "no {kind}");
    }
    assert_eq!(
        sim::state_hash(&play(2)),
        sim::state_hash(&play(2)),
        "the same match twice"
    );
}

#[test]
fn every_nation_plays_its_opening_its_camps_up_and_ten_villagers_by_the_fifth_minute_the_mongols_a_barracks_and_sees_its_advance_through(
) {
    let data = data();
    assert_eq!(
        data.ai
            .as_ref()
            .unwrap()
            .openings
            .keys()
            .collect::<Vec<_>>(),
        data.nations.keys().collect::<Vec<_>>(),
        "an opening for every nation"
    );
    for nation in data.nations.keys() {
        let mut world = World::new();
        sim::setup(
            &mut world,
            data.clone(),
            &Scenario::test_duel().with_nations(&[nation.clone(), nation.clone()]),
        )
        .unwrap();
        super::start(&mut world, &[COMPUTER], 3);
        assert!(
            world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER]
                .opening
                .is_some(),
            "{nation}: it opens"
        );
        run(&mut world, 5 * 60);
        let own = Own::of(&world, COMPUTER, "villager").unwrap();
        assert!(
            own.villagers.len() >= 10,
            "{nation}: {} villagers",
            own.villagers.len()
        );
        for kind in ["house", "lumber_camp"] {
            assert!(own.has(kind), "{nation}: no {kind}");
        }
        let expected = if nation == "mongol" {
            "barracks"
        } else {
            "mill"
        };
        assert!(own.has(expected), "{nation}: no {expected}");
        // Its time up, it sees its advance through, then the plan layer takes over.
        let mut seconds = 0;
        while world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER]
            .opening
            .is_some()
            && seconds < 4 * 60
        {
            run(&mut world, 10);
            seconds += 10;
        }
        let own = Own::of(&world, COMPUTER, "villager").unwrap();
        assert!(
            world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER]
                .opening
                .is_none(),
            "{nation}: the plan layer has taken over"
        );
        assert!(
            own.age >= crate::data::Age::Kingdom || own.advancing(),
            "{nation}: its opening ended advancing, {} s past its time",
            seconds
        );
    }
}

#[test]
fn an_opening_naming_what_its_nation_may_not_have_or_putting_no_one_to_work_is_refused() {
    use crate::data::{Opening, OpeningStep};
    let data = data();
    let opening = |steps: Vec<OpeningStep>| Opening {
        nation: "ottoman".into(),
        until: 300.0,
        steps,
    };
    assert_eq!(
        opening(vec![OpeningStep::Build("house".into())]).problem(&data),
        None
    );
    for wrong in [
        OpeningStep::Build("castle_of_glass".into()),
        // Another nation's own, and the common one the Ottomans' külliye stands in for.
        OpeningStep::Build("motte".into()),
        OpeningStep::Build("temple".into()),
        OpeningStep::Train {
            unit: "longbowman".into(),
            count: 2,
        },
        OpeningStep::Work {
            food: 0,
            wood: 0,
            gold: 0,
        },
    ] {
        assert!(
            opening(vec![wrong.clone()]).problem(&data).is_some(),
            "{wrong:?}"
        );
    }
    assert!(Opening {
        nation: "atlantis".into(),
        until: 300.0,
        steps: vec![OpeningStep::Advance]
    }
    .problem(&data)
    .is_some());
}

/// The orders the computer gave `unit` alone, in order.
fn orders_to(world: &World, unit: sim::SimId) -> Vec<CommandKind> {
    let only = |units: &[sim::SimId]| units == [unit];
    world
        .get_resource::<CommandQueue>()
        .unwrap()
        .log
        .iter()
        .filter(|c| c.player == COMPUTER && matches!(&c.kind, CommandKind::Attack { units, .. } | CommandKind::Move { units, .. } if only(units)))
        .map(|c| c.kind.clone())
        .collect()
}

/// The test duel, a computer player its second player, and the units `(kind, owner, at)` set down
/// in the middle, far from both bases.
fn skirmish(units: &[(&str, PlayerId, Vec2)]) -> (World, Vec<sim::SimId>) {
    let mut world = start();
    super::start(&mut world, &[COMPUTER], 3);
    let ids = units
        .iter()
        .map(|(kind, owner, at)| sim::spawn_for_test(&mut world, kind, *owner, *at))
        .collect();
    (world, ids)
}

#[test]
fn the_unit_layers_tree_names_only_leaves_the_game_has() {
    let tree = gizmo::ai::BehaviorTree::new(data().ai.unwrap().units.tree);
    assert_eq!(
        tree.unresolved(&super::units::library()),
        Vec::<String>::new()
    );
}

#[test]
fn a_spearman_goes_for_the_rider_it_sees_over_a_nearer_villager() {
    let (mut world, ids) = skirmish(&[
        ("militia", COMPUTER, Vec2::new(0.0, 0.0)),
        ("villager", HUMAN, Vec2::new(3.0, 0.0)),
        ("light_cavalry", HUMAN, Vec2::new(0.0, 6.0)),
    ]);
    let (spear, rider) = (ids[0], ids[2]);
    run(&mut world, 1);
    let attacks: Vec<_> = orders_to(&world, spear)
        .into_iter()
        .filter_map(|k| {
            if let CommandKind::Attack { target, .. } = k {
                Some(target)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        attacks.first(),
        Some(&rider),
        "its bonus is against riders, and a rider strikes back"
    );
}

#[test]
fn a_soldier_low_on_hit_points_with_an_enemy_in_sight_falls_back_to_its_town_center() {
    let (mut world, ids) = skirmish(&[
        ("militia", COMPUTER, Vec2::new(0.0, 0.0)),
        ("militia", HUMAN, Vec2::new(5.0, 0.0)),
    ]);
    let mine = ids[0];
    let entity = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(mine)
        .unwrap();
    let max = world.query::<&Health>().get(entity).unwrap().max;
    world.query_mut::<&mut Health>().get_mut(entity).unwrap().hp = max * 0.2;
    run(&mut world, 1);
    let home = Own::of(&world, COMPUTER, "villager")
        .unwrap()
        .base()
        .unwrap();
    let falls_back = orders_to(&world, mine)
        .iter()
        .any(|k| matches!(k, CommandKind::Move { to, .. } if to.distance(home) < 1.0));
    assert!(falls_back, "{:?}", orders_to(&world, mine));
}

#[test]
fn an_archer_steps_back_from_a_blade_while_it_reloads_and_shoots_again() {
    let (mut world, ids) = skirmish(&[
        ("archer", COMPUTER, Vec2::new(0.0, 0.0)),
        ("militia", HUMAN, Vec2::new(2.0, 0.0)),
    ]);
    let (archer, blade) = (ids[0], ids[1]);
    // It shoots at once (on its own, as every unit does), steps back while it reloads (2 s), and
    // shoots again.
    run(&mut world, 4);
    let orders = orders_to(&world, archer);
    let back = orders
        .iter()
        .position(|k| matches!(k, CommandKind::Move { to, .. } if to.x < -2.0));
    assert!(
        back.is_some(),
        "away from the militia, westward: {orders:?}"
    );
    assert!(
        orders
            .iter()
            .any(|k| matches!(k, CommandKind::Attack { target, .. } if *target == blade)),
        "and shoots it: {orders:?}"
    );
}

/// Two computer players against each other, a line a minute (a look, not a check: the night
/// AI–AI script is the check).
#[test]
#[ignore]
fn two_computers() {
    let mut world = start();
    super::start(&mut world, &[HUMAN, COMPUTER], 11);
    for minute in 1..=20 {
        run(&mut world, 60);
        let line = |p: PlayerId| {
            let own = Own::of(&world, p, "villager");
            own.map_or("gone".to_string(), |o| {
                let ai = &world.get_resource::<AiPlayers>().unwrap().0[&p];
                let mut kinds = BTreeMap::<&str, u32>::new();
                for s in &o.soldiers {
                    *kinds.entry(s.kind.as_str()).or_default() += 1;
                }
                format!(
                    "{:?} {:?} v{} s{} b{} {kinds:?}",
                    o.age,
                    ai.priority,
                    o.villagers.len(),
                    o.soldiers.len(),
                    o.buildings.len()
                )
            })
        };
        let orders = world.get_resource::<CommandQueue>().unwrap().log.len();
        let outcome = world
            .get_resource::<sim::Outcome>()
            .map(|o| format!("{:?}", *o))
            .unwrap_or_default();
        println!(
            "{minute:2} min: [{}] [{}] orders {orders} {outcome}",
            line(HUMAN),
            line(COMPUTER)
        );
    }
}

/// A computer player's perception that has seen `seen`, counted by kind.
fn having_seen(seen: &[(&str, u32)]) -> Perception {
    Perception {
        enemy_units: seen.iter().map(|(k, n)| (k.to_string(), *n)).collect(),
        ..opening()
    }
}

#[test]
fn half_the_rivals_soldiers_riders_makes_two_fifths_of_the_army_spearmen_and_scouts_are_not_answered(
) {
    let data = data();
    let plan = data.ai.as_ref().unwrap().plan.clone();
    let wanted = super::army::wanted(
        &data,
        &plan,
        &having_seen(&[("light_cavalry", 5), ("militia", 5), ("scout", 4)]).enemy_units,
    );
    assert_eq!(wanted.len(), 2, "{wanted:?}");
    assert!(
        (wanted["spearman"] - 0.4).abs() < 1e-6,
        "riders answered by spearmen: {wanted:?}"
    );
    assert!(
        (wanted["archer"] - 0.4).abs() < 1e-6,
        "foot answered by archers: {wanted:?}"
    );
    assert!(
        super::army::wanted(&data, &plan, &having_seen(&[("scout", 3)]).enemy_units).is_empty(),
        "a scout is no army to answer"
    );
}

#[test]
fn a_computer_player_trains_the_counter_its_army_lacks_and_raises_the_building_for_one_it_cannot_train(
) {
    let mut world = start();
    let data = world.get_resource::<GameData>().unwrap().clone();
    let plan = data.ai.as_ref().unwrap().plan.clone();
    let villager = data.ai.as_ref().unwrap().strategy.villager.clone();
    // Toward the map's middle from its base, clear of its start and its nodes.
    let base = Scenario::test_duel().players[1].base;
    let inward = (-base).normalize();
    let across = Vec2::new(-inward.y, inward.x);
    sim::raise_for_test(
        &mut world,
        "barracks",
        COMPUTER,
        base + inward * 30.0 - across * 6.0,
    );
    sim::raise_for_test(
        &mut world,
        "archery_range",
        COMPUTER,
        base + inward * 30.0 + across * 6.0,
    );
    // Everything of the first ages open: the stable's riders and the range's archers.
    world
        .get_resource_mut::<sim::Ages>()
        .unwrap()
        .0
        .insert(COMPUTER, crate::data::Age::Kingdom);
    let own = Own::of(&world, COMPUTER, &villager).unwrap();

    let riders = having_seen(&[("light_cavalry", 6)]);
    assert_eq!(
        super::army::pick(&world, &data, &plan, &own, &riders, "barracks", true).as_deref(),
        Some("militia"),
        "spearmen against riders"
    );
    let foot = having_seen(&[("militia", 6)]);
    assert_eq!(
        super::army::pick(&world, &data, &plan, &own, &foot, "archery_range", true).as_deref(),
        Some("archer"),
        "archers against foot"
    );
    assert_eq!(
        super::army::missing(&world, &data, &plan, &own, &foot),
        None,
        "it has a range for its archers"
    );

    let archers = having_seen(&[("archer", 6)]);
    assert_eq!(
        super::army::missing(&world, &data, &plan, &own, &archers).as_deref(),
        Some("stable"),
        "riders against archers, and no stable yet"
    );
    assert_eq!(
        super::army::trained_at(&world, &data, &plan, &own),
        ["archery_range", "barracks"]
    );
    assert_eq!(
        super::army::missing(&world, &data, &plan, &own, &having_seen(&[])),
        None,
        "nothing seen, nothing to answer"
    );
}

#[test]
fn with_no_gold_left_in_its_base_a_computer_player_sets_up_a_granary_by_a_far_mine_and_carts_haul_from_it(
) {
    // A plateau with a mine in its base, one within its villagers' reach and one 92 m out.
    let data = data();
    let scenario = sim::MapChoice::Made {
        template: "plateau".into(),
        size: "1v1".into(),
        seed: 1,
    }
    .scenario(&data)
    .unwrap();
    let mut world = World::new();
    sim::setup(&mut world, data.clone(), &scenario).unwrap();
    let rules = data.ai.as_ref().unwrap().plan.clone();
    let base = scenario.players[1].base;
    // Its base's gold worked out; the rest of the map's still there.
    let near: Vec<Entity> = world
        .query::<(Entity, &sim::SimResource, &Transform)>()
        .iter()
        .filter(|(_, n, t)| {
            n.resource == crate::data::Resource::Gold
                && Vec2::new(t.position.x, t.position.z).distance(base) <= rules.reach
        })
        .map(|(e, ..)| e)
        .collect();
    for e in near {
        world
            .query_mut::<&mut sim::SimResource>()
            .get_mut(e)
            .unwrap()
            .remaining = 0;
    }
    world
        .get_resource_mut::<sim::Ages>()
        .unwrap()
        .0
        .insert(COMPUTER, crate::data::Age::Kingdom);
    world.get_resource_mut::<sim::Stocks>().unwrap().0.insert(
        COMPUTER,
        sim::Stock {
            food: 2000 * sim::economy::MICRO,
            wood: 2000 * sim::economy::MICRO,
            gold: 500 * sim::economy::MICRO,
        },
    );
    super::start(&mut world, &[COMPUTER], 5);
    world
        .get_resource_mut::<AiPlayers>()
        .unwrap()
        .0
        .get_mut(&COMPUTER)
        .unwrap()
        .opening = None;

    run(&mut world, 150);
    let own = Own::of(&world, COMPUTER, "villager").unwrap();
    let posts = super::logistics::outposts(&own, &data, &rules);
    assert_eq!(posts.len(), 1, "one outpost: {posts:?}");
    let post = posts[0];
    let d = post.at.distance(base);
    assert!(
        d > data.rules.main_radius && d <= rules.logistics.out_to + 8.0,
        "out by a far node, {d} m from its town center"
    );
    let gold_by = world
        .query::<(&sim::SimResource, &Transform)>()
        .iter()
        .any(|(n, t)| {
            n.resource == crate::data::Resource::Gold
                && Vec2::new(t.position.x, t.position.z).distance(post.at) <= rules.logistics.around
        });
    assert!(gold_by, "by gold");

    run(&mut world, 150);
    let hauling = world
        .query::<(&SimUnit, &sim::Hauler)>()
        .iter()
        .filter(|(u, h)| u.owner == COMPUTER && h.from == Some(post.id))
        .count();
    assert_eq!(
        hauling, rules.logistics.carriers as usize,
        "its carts haul from the outpost"
    );
    let own = Own::of(&world, COMPUTER, "villager").unwrap();
    let mining = own
        .villagers
        .iter()
        .filter(|v| {
            v.works == Some(crate::data::Resource::Gold)
                && v.node_at
                    .is_some_and(|n| n.distance(post.at) <= rules.logistics.around)
        })
        .count();
    assert!(mining > 0, "villagers mine by it");
}

#[test]
fn in_the_third_age_a_computer_player_joins_its_outpost_to_its_base_by_rail_and_runs_wagons_on_it()
{
    let data = data();
    let scenario = sim::MapChoice::Made {
        template: "plateau".into(),
        size: "1v1".into(),
        seed: 1,
    }
    .scenario(&data)
    .unwrap();
    let mut world = World::new();
    sim::setup(&mut world, data.clone(), &scenario).unwrap();
    let rules = data.ai.as_ref().unwrap().plan.clone();
    let lg = rules.logistics.clone();
    let base = scenario.players[1].base;
    let near: Vec<Entity> = world
        .query::<(Entity, &sim::SimResource, &Transform)>()
        .iter()
        .filter(|(_, n, t)| {
            n.resource == crate::data::Resource::Gold
                && Vec2::new(t.position.x, t.position.z).distance(base) <= rules.reach
        })
        .map(|(e, ..)| e)
        .collect();
    for e in near {
        world
            .query_mut::<&mut sim::SimResource>()
            .get_mut(e)
            .unwrap()
            .remaining = 0;
    }
    world
        .get_resource_mut::<sim::Ages>()
        .unwrap()
        .0
        .insert(COMPUTER, crate::data::Age::Empire);
    let plenty = 5000 * sim::economy::MICRO;
    world.get_resource_mut::<sim::Stocks>().unwrap().0.insert(
        COMPUTER,
        sim::Stock {
            food: plenty,
            wood: plenty,
            gold: plenty,
        },
    );
    super::start(&mut world, &[COMPUTER], 5);
    world
        .get_resource_mut::<AiPlayers>()
        .unwrap()
        .0
        .get_mut(&COMPUTER)
        .unwrap()
        .opening = None;

    let mut progress = String::new();
    for minute in 1..=10 {
        run(&mut world, 60);
        let own = Own::of(&world, COMPUTER, "villager").unwrap();
        let stations = own
            .buildings
            .iter()
            .filter(|b| b.kind == lg.station && b.finished)
            .count();
        let rails = own
            .buildings
            .iter()
            .filter(|b| b.kind == lg.rail && b.finished)
            .count();
        let line = world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER]
            .rails
            .clone();
        let wagons = world
            .query::<(&SimUnit, &sim::Hauler)>()
            .iter()
            .filter(|(u, h)| {
                u.owner == COMPUTER
                    && u.kind == lg.wagon
                    && line
                        .as_ref()
                        .is_some_and(|l| h.from == Some(l.far) && h.to == Some(l.home))
            })
            .count();
        progress += &format!(
            "\n{minute} min: {stations} stations, {rails}/{} rails, {wagons} wagons",
            line.as_ref().map_or(0, |l| l.cells.len())
        );
        if wagons == lg.wagons as usize {
            let l = line.unwrap();
            assert!(l.cells.len() >= 10, "a line of some length: {progress}");
            let net = world
                .get_resource::<sim::Rails>()
                .unwrap()
                .of(COMPUTER)
                .unwrap()
                .route(l.cells[0], *l.cells.last().unwrap())
                .is_some();
            assert!(net, "end to end on its network");
            return;
        }
    }
    panic!("no line with its wagons running in ten minutes: {progress}");
}

#[test]
fn a_computer_player_that_sees_a_rivals_cart_sends_a_few_riders_to_raid_it_and_the_rest_stay_out_of_it(
) {
    // The cart seen by its scout alone; its riders well out of their own sight of it.
    let (mut world, ids) = skirmish(&[
        ("ox_cart", HUMAN, Vec2::new(0.0, 0.0)),
        ("scout", COMPUTER, Vec2::new(5.0, 0.0)),
        ("light_cavalry", COMPUTER, Vec2::new(-34.0, 10.0)),
        ("light_cavalry", COMPUTER, Vec2::new(-35.0, 12.0)),
        ("light_cavalry", COMPUTER, Vec2::new(-36.0, 14.0)),
    ]);
    let (cart, riders) = (ids[0], &ids[2..]);
    run(&mut world, 3);
    let raid = world
        .get_resource::<CommandQueue>()
        .unwrap()
        .log
        .iter()
        .find_map(|c| match &c.kind {
            CommandKind::Attack { units, target } if c.player == COMPUTER && *target == cart => {
                Some(units.clone())
            }
            _ => None,
        });
    let raid = raid.expect("a raid on the cart");
    assert!(
        raid.len() >= 2 && raid.iter().all(|u| riders.contains(u)),
        "its riders, not its scout: {raid:?}"
    );
    let target = world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER]
        .campaign
        .raid_target;
    assert_eq!(target, Some(cart));
    run(&mut world, 40);
    assert!(
        world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(cart)
            .is_none(),
        "the cart is gone"
    );
}

#[test]
fn on_the_coast_a_computer_player_fishes_from_a_harbour_and_from_the_second_age_takes_a_sea_region_with_warships(
) {
    let data = data();
    let mut world = World::new();
    sim::setup(&mut world, data.clone(), &Scenario::coast_duel()).unwrap();
    let rules = data.ai.as_ref().unwrap().plan.clone();
    let plenty = 5000 * sim::economy::MICRO;
    world.get_resource_mut::<sim::Stocks>().unwrap().0.insert(
        COMPUTER,
        sim::Stock {
            food: plenty,
            wood: plenty,
            gold: plenty,
        },
    );
    super::start(&mut world, &[COMPUTER], 5);
    let boats = |w: &World| {
        w.query::<(&SimUnit, &sim::Worker)>()
            .iter()
            .filter(|(u, wk)| {
                u.owner == COMPUTER
                    && u.kind == rules.naval.boat
                    && matches!(wk.task, sim::Task::Gathering(_) | sim::Task::ToNode(_))
            })
            .count()
    };
    let mut progress = String::new();
    for minute in 1..=4 {
        run(&mut world, 60);
        progress += &format!("\n{minute} min: {} boats fishing", boats(&world));
    }
    assert!(
        boats(&world) >= 3,
        "boats fishing from a harbour: {progress}"
    );
    let own = Own::of(&world, COMPUTER, "villager").unwrap();
    assert!(own.has(&rules.naval.harbour), "a harbour");
    assert!(
        own.villagers.iter().all(|v| v.node_at.is_none_or(|n| world
            .query::<(&sim::SimResource, &Transform)>()
            .iter()
            .all(
                |(r, t)| Vec2::new(t.position.x, t.position.z) != n || !r.kind.starts_with("fish")
            ))),
        "no villager sent to fish"
    );

    world
        .get_resource_mut::<sim::Ages>()
        .unwrap()
        .0
        .insert(COMPUTER, crate::data::Age::Kingdom);
    for minute in 5..=12 {
        run(&mut world, 60);
        let own = Own::of(&world, COMPUTER, "villager").unwrap();
        let control = super::naval::sea_control(&world, &own).unwrap();
        let ships = own
            .soldiers
            .iter()
            .filter(|s| data.unit(&s.kind).is_some_and(|u| u.water.is_some()))
            .count();
        progress += &format!("\n{minute} min: {ships} warships, sea control {control}");
        if control > 0.0 {
            return;
        }
    }
    panic!("no sea region taken: {progress}");
}

#[test]
fn a_computer_player_weighs_once_every_reaction_time_of_its_difficulty() {
    let (mut world, _) = skirmish(&[("militia", COMPUTER, Vec2::new(0.0, 0.0))]);
    let reaction = world
        .get_resource::<GameData>()
        .unwrap()
        .difficulty
        .level(None)
        .unwrap()
        .reaction;
    let next = |w: &World| w.get_resource::<AiPlayers>().unwrap().0[&COMPUTER].next;
    let mut weighed = Vec::new();
    for _ in 0..200 {
        let before = next(&world);
        think(&mut world);
        sim::step(&mut world);
        if next(&world) != before {
            weighed.push(before);
        }
    }
    let gaps: Vec<u64> = weighed.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(
        gaps.len() >= 4
            && gaps
                .iter()
                .all(|g| *g == (reaction * sim::HZ as f32).round() as u64),
        "weighed {gaps:?} steps apart"
    );
}

/// In the Industrial Age, short of gold: factories go up by its town center, one at a time, each
/// set to make gold; Mass Production comes first of the age's technologies.
#[test]
fn in_the_industrial_age_a_computer_player_raises_factories_making_what_it_lacks_and_researches_the_ages_technologies(
) {
    let data = data();
    let ind = data.ai.as_ref().unwrap().plan.industry.clone();
    let mut world = start();
    world
        .get_resource_mut::<sim::Ages>()
        .unwrap()
        .0
        .insert(COMPUTER, crate::data::Age::Industrial);
    let m = sim::economy::MICRO;
    world.get_resource_mut::<sim::Stocks>().unwrap().0.insert(
        COMPUTER,
        sim::Stock {
            food: 8000 * m,
            wood: 8000 * m,
            gold: 1500 * m,
        },
    );
    super::start(&mut world, &[COMPUTER], 5);
    world
        .get_resource_mut::<AiPlayers>()
        .unwrap()
        .0
        .get_mut(&COMPUTER)
        .unwrap()
        .opening = None;
    let mut progress = String::new();
    for minute in 1..=6 {
        run(&mut world, 60);
        let own = Own::of(&world, COMPUTER, "villager").unwrap();
        let factories: Vec<&super::own::Building> = own
            .buildings
            .iter()
            .filter(|b| b.kind == ind.factory)
            .collect();
        let finished = factories.iter().filter(|b| b.finished).count();
        assert!(
            factories.iter().filter(|b| !b.finished).count() <= 1,
            "one at a time"
        );
        let index = world.get_resource::<SimIndex>().unwrap();
        let making: Vec<_> = factories
            .iter()
            .filter(|b| b.finished)
            .map(|b| sim::factory::output(&world, index.entity(b.id).unwrap()))
            .collect();
        let researched = world
            .get_resource::<sim::Researched>()
            .unwrap()
            .has(COMPUTER, &ind.techs[0]);
        progress += &format!("\n{minute} min: {finished}/{} factories making {making:?}, {} researched: {researched}", factories.len(), ind.techs[0]);
        if finished >= 2 && researched {
            let base = own.base().unwrap();
            assert!(
                factories
                    .iter()
                    .all(|b| base.distance(b.at) <= data.rules.main_radius),
                "by its town center: {progress}"
            );
            assert!(
                making
                    .iter()
                    .all(|r| *r == Some(crate::data::Resource::Gold)),
                "making gold, what it lacks: {progress}"
            );
            return;
        }
    }
    panic!("no two factories and Mass Production in six minutes: {progress}");
}

/// A rival's soldier out of its sight in a region its telegraph tower wires is known to it, as its
/// minimap shows it; one out of sight elsewhere is not.
#[test]
fn a_computer_player_knows_the_rivals_its_telegraph_reports() {
    let mut world = start();
    let data = world.get_resource::<GameData>().unwrap().clone();
    let rules = data.ai.as_ref().unwrap().strategy.clone();
    let base = Scenario::test_duel().players[1].base;
    // (sight as the document's table gives it, so its home region has ground out of sight)
    world
        .get_resource_mut::<GameData>()
        .unwrap()
        .rules
        .sight
        .scale = 1.0;
    sim::spawn_building_for_tests(
        &mut world,
        &data.buildings["telegraph_tower"],
        COMPUTER,
        base + Vec2::new(8.0, 8.0),
    )
    .expect("open ground for a tower");
    sim::step(&mut world);
    let regions = world
        .get_resource::<sim::region::Regions>()
        .unwrap()
        .clone();
    let home = regions.at(base).unwrap();
    assert!(
        regions.get(home).home && regions.get(home).owner == Some(COMPUTER),
        "its own start region"
    );
    let sight = world.get_resource::<sim::sight::Sight>().unwrap();
    use gizmo::rts::SightState;
    // Out of its sight, in its home region and out of it.
    let unseen = |inside: bool| {
        (0..400)
            .map(|k| base + Vec2::from_angle(k as f32 * 0.7) * (10.0 + (k / 9) as f32 * 2.0))
            .find(|p| {
                regions.at(*p).is_some_and(|r| (r == home) == inside)
                    && sight.state(COMPUTER, *p) != SightState::Visible
            })
            .expect("such a spot")
    };
    let (wired, elsewhere) = (unseen(true), unseen(false));
    drop(sight);
    let militia = data.units["militia"].clone();
    for at in [wired, elsewhere] {
        sim::spawn_unit_for_tests(&mut world, &militia, HUMAN, at);
    }
    let own = Own::of(&world, COMPUTER, &rules.villager).unwrap();
    let known = perceive(&world, &own, &rules, 1.0, &mut Memory::default()).unwrap();
    assert_eq!(
        known.enemy_units.get("militia"),
        Some(&1),
        "the one in its wired region, not the other: {wired} {elsewhere}"
    );
}

/// On an archipelago (section 12: "Takımada'da çıkarma planlar") every neutral region is across the
/// water: a computer player trains a transport, carries soldiers over and takes one.
#[test]
fn on_an_archipelago_a_computer_player_lands_its_soldiers_on_an_islet_and_takes_its_region() {
    let data = data();
    let scenario = sim::mapgen::generate(&data, "archipelago", "1v1", 1).unwrap();
    let mut world = World::new();
    sim::setup(&mut world, data.clone(), &scenario).unwrap();
    let plenty = 5000 * sim::economy::MICRO;
    world.get_resource_mut::<sim::Stocks>().unwrap().0.insert(
        COMPUTER,
        sim::Stock {
            food: plenty,
            wood: plenty,
            gold: plenty,
        },
    );
    super::start(&mut world, &[COMPUTER], 5);
    let naval = data.ai.as_ref().unwrap().plan.naval.clone();
    let held = |w: &World| {
        w.get_resource::<sim::region::Regions>()
            .unwrap()
            .list
            .iter()
            .filter(|r| {
                matches!(
                    r.kind,
                    sim::region::RegionKind::Normal | sim::region::RegionKind::Rich
                ) && r.owner == Some(COMPUTER)
            })
            .count()
    };
    let mut progress = String::new();
    for minute in 1..=16 {
        run(&mut world, 60);
        let own = Own::of(&world, COMPUTER, "villager").unwrap();
        let ai = &world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER];
        progress +=
            &format!(
            "\n{minute} min: {:?}, {} soldiers, {} transports, harbour {}, voyage {:?}, regions {}",
            ai.priority,
            own.soldiers.len(),
            own.units.get(&naval.transport).copied().unwrap_or(0),
            own.has(&naval.harbour),
            ai.campaign.voyage.as_ref().map(|v| (v.units.len(), v.sailed)),
            held(&world)
        );
        if held(&world) > 0 {
            return;
        }
    }
    panic!("no region across the water taken: {progress}");
}

/// The land's pieces: one on a map of one landmass; on an archipelago one for each region's
/// island, a point on the water near a shore read as that shore's.
#[test]
fn the_lands_pieces_are_one_on_the_plateau_and_an_island_for_each_land_region_on_an_archipelago() {
    use super::landing::Parts;
    use sim::region::{RegionKind, Regions};
    let data = data();
    let world = |template: &str| {
        let mut world = World::new();
        sim::setup(
            &mut world,
            data.clone(),
            &sim::mapgen::generate(&data, template, "1v1", 3).unwrap(),
        )
        .unwrap();
        world
    };
    let plateau = world("plateau");
    assert_eq!(
        Parts::of(&plateau.get_resource::<gizmo::ai::NavGrid>().unwrap()).count(),
        1
    );

    let archipelago = world("archipelago");
    let nav = archipelago.get_resource::<gizmo::ai::NavGrid>().unwrap();
    let parts = Parts::of(&nav);
    let land: Vec<Vec2> = archipelago
        .get_resource::<Regions>()
        .unwrap()
        .list
        .iter()
        .filter(|r| !matches!(r.kind, RegionKind::Sea))
        .map(|r| r.centre)
        .collect();
    let mut on: Vec<u16> = land.iter().map(|c| parts.at(&nav, *c)).collect();
    assert!(
        on.iter().all(|p| *p != 0),
        "every land region's centre is on land: {on:?}"
    );
    on.sort_unstable();
    on.dedup();
    assert_eq!(
        (on.len(), usize::from(parts.count())),
        (land.len(), land.len()),
        "an island for each land region"
    );
    // A step off a shore, on the water, is that shore's.
    let shore = (0..nav.width)
        .flat_map(|x| (0..nav.height).map(move |z| gizmo::ai::pathfinding::GridPos::new(x, 0, z)))
        .find(|c| {
            nav.surface_at(*c) == gizmo::ai::Surface::Shallow
                && nav.surface_at(gizmo::ai::pathfinding::GridPos::new(c.x - 1, 0, c.z))
                    == gizmo::ai::Surface::Land
        })
        .expect("a shore with the water east of it");
    let at = |c: gizmo::ai::pathfinding::GridPos| {
        let p = nav.grid_to_world(c);
        Vec2::new(p.x, p.z)
    };
    assert_eq!(
        parts.at(&nav, at(shore)),
        parts.at(
            &nav,
            at(gizmo::ai::pathfinding::GridPos::new(
                shore.x - 1,
                0,
                shore.z
            ))
        )
    );
}

#[test]
fn the_difficulty_levels_are_the_documents_four_easiest_first_each_with_its_behaviour() {
    let data = data();
    let levels: Vec<String> = data
        .difficulty
        .in_order()
        .into_iter()
        .map(|(_, l)| {
            format!(
                "{} {}s ×{} holds off {}s, counters {}, raids {}, hunts {}, fronts {}",
                l.name, l.reaction, l.gather, l.holds_off, l.counters, l.raids, l.hunts, l.fronts
            )
        })
        .collect();
    assert_eq!(
        levels,
        [
            "Easy 3s ×0.8 holds off 600s, counters false, raids false, hunts false, fronts 1",
            "Medium 1.5s ×1 holds off 0s, counters true, raids true, hunts false, fronts 1",
            "Hard 0.5s ×1 holds off 0s, counters true, raids true, hunts true, fronts 2",
            "Sultan 0.25s ×1.2 holds off 0s, counters true, raids true, hunts true, fronts 2",
        ]
    );
}

/// A computer player at `level` in a skirmish of `units`.
fn skirmish_at(level: &str, units: &[(&str, PlayerId, Vec2)]) -> (World, Vec<sim::SimId>) {
    skirmish_as(level, "conqueror", units)
}

/// [`skirmish_at`], the computer player of `personality`.
fn skirmish_as(
    level: &str,
    personality: &str,
    units: &[(&str, PlayerId, Vec2)],
) -> (World, Vec<sim::SimId>) {
    let mut world = start();
    world
        .get_resource_mut::<sim::settings::MatchSettings>()
        .unwrap()
        .difficulty = Some(level.into());
    super::start(&mut world, &[COMPUTER], 3);
    world
        .get_resource_mut::<AiPlayers>()
        .unwrap()
        .0
        .get_mut(&COMPUTER)
        .unwrap()
        .personality = personality.into();
    let ids = units
        .iter()
        .map(|(kind, owner, at)| sim::spawn_for_test(&mut world, kind, *owner, *at))
        .collect();
    (world, ids)
}

/// What the computer player's raid went for, if it raided, and whether its riders were sent at it.
fn raided(world: &World, targets: &[sim::SimId]) -> Option<sim::SimId> {
    let campaign = &world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER].campaign;
    let target = campaign.raid_target.filter(|t| targets.contains(t))?;
    let sent = world.get_resource::<CommandQueue>().unwrap().log.iter().any(|c| matches!(&c.kind, CommandKind::Attack { units, target: t } if c.player == COMPUTER && *t == target && *units == campaign.raiders));
    sent.then_some(target)
}

#[test]
fn easy_makes_no_raid_medium_raids_a_cart_and_hard_hunts_a_villager_seen_away_from_its_town_center()
{
    // A cart and a villager in the open, far from the human's town center, seen by a scout; three
    // riders out of their sight.
    let units = [
        ("ox_cart", HUMAN, Vec2::new(0.0, 0.0)),
        ("villager", HUMAN, Vec2::new(4.0, -6.0)),
        ("scout", COMPUTER, Vec2::new(5.0, 0.0)),
        ("light_cavalry", COMPUTER, Vec2::new(-34.0, 10.0)),
        ("light_cavalry", COMPUTER, Vec2::new(-35.0, 12.0)),
        ("light_cavalry", COMPUTER, Vec2::new(-36.0, 14.0)),
    ];
    let (mut easy, ids) = skirmish_at("easy", &units);
    run(&mut easy, 3);
    assert_eq!(
        raided(&easy, &ids[..2]),
        None,
        "easy holds off and raids no one"
    );

    let (mut medium, ids) = skirmish_at("medium", &units);
    run(&mut medium, 3);
    assert_eq!(
        raided(&medium, &ids[..2]),
        Some(ids[0]),
        "medium raids the cart"
    );
    let memory = &medium.get_resource::<AiPlayers>().unwrap().0[&COMPUTER].memory;
    assert!(
        memory.prey.contains_key(&ids[1]),
        "and remembers the villager, away from any town center it knows"
    );

    // Hard: with no cart, the villager.
    let (mut hard, ids) = skirmish_at("hard", &units[1..]);
    run(&mut hard, 3);
    assert_eq!(
        raided(&hard, &ids[..1]),
        Some(ids[0]),
        "hard hunts the villager"
    );
    let (mut medium, ids) = skirmish_at("medium", &units[1..]);
    run(&mut medium, 3);
    assert_eq!(raided(&medium, &ids[..1]), None, "medium does not");
}

#[test]
fn easy_trains_a_mixed_army_and_answers_no_one() {
    let mut world = start();
    let data = world.get_resource::<GameData>().unwrap().clone();
    let plan = data.ai.as_ref().unwrap().plan.clone();
    let base = Scenario::test_duel().players[1].base;
    let inward = (-base).normalize();
    sim::raise_for_test(&mut world, "barracks", COMPUTER, base + inward * 30.0);
    world
        .get_resource_mut::<sim::Ages>()
        .unwrap()
        .0
        .insert(COMPUTER, crate::data::Age::Kingdom);
    let riders = having_seen(&[("light_cavalry", 6)]);
    let own = Own::of(&world, COMPUTER, "villager").unwrap();
    let counter = super::army::pick(&world, &data, &plan, &own, &riders, "barracks", true);
    assert_eq!(
        counter.as_deref(),
        Some("militia"),
        "answering riders: spearmen (the militia line's)"
    );
    let mixed = super::army::pick(&world, &data, &plan, &own, &riders, "barracks", false)
        .expect("a soldier");
    // With one of that soldier in the army, the next is another.
    sim::spawn_for_test(&mut world, &mixed, COMPUTER, base + inward * 20.0);
    let own = Own::of(&world, COMPUTER, "villager").unwrap();
    let next = super::army::pick(&world, &data, &plan, &own, &riders, "barracks", false)
        .expect("a soldier");
    assert_ne!(next, mixed, "a mix: the one it has fewest of");
}

#[test]
fn hard_goes_to_war_on_two_fronts_far_enough_apart_with_soldiers_enough_for_each() {
    let data = data();
    let world = start();
    let own = Own::of(&world, COMPUTER, "villager").unwrap();
    let plan = data.ai.as_ref().unwrap().plan.clone();
    let parts = super::landing::Parts::default();
    let known = opening();
    let hard = data.difficulty.level(Some("hard")).unwrap().clone();
    let medium = data.difficulty.level(Some("medium")).unwrap().clone();
    let personality = data.ai.as_ref().unwrap().strategy.personalities["conqueror"].clone();
    let ctx = |level| super::act::Ctx {
        world: &world,
        data: &data,
        own: &own,
        known: &known,
        rules: &plan,
        villagers: 20,
        villager: "villager",
        step: 0,
        parts: &parts,
        level,
        personality: &personality,
    };
    let base = Vec2::new(48.0, -48.0);
    // The nearest rival building and the next, 11 m from it; a third 58 m from the first.
    let mut memory = Memory::from(0);
    for (id, at) in [
        (900, Vec2::new(-48.0, 48.0)),
        (901, Vec2::new(20.0, 54.0)),
        (902, Vec2::new(10.0, 50.0)),
    ] {
        memory.buildings.insert(sim::SimId(id), at);
    }
    let soldiers = |n: u32| {
        (0..n)
            .map(|i| (sim::SimId(500 + i), base + Vec2::new(i as f32, 0.0)))
            .collect::<Vec<_>>()
    };

    let fronts = super::act::fronts(&ctx(&hard), &memory, base, soldiers(8));
    let targets: Vec<Option<sim::SimId>> = fronts.iter().map(|f| f.0).collect();
    assert_eq!(
        targets,
        [Some(sim::SimId(902)), Some(sim::SimId(900))],
        "the nearest, then the nearest 40 m from it"
    );
    assert_eq!(
        fronts.iter().map(|f| f.2.len()).collect::<Vec<_>>(),
        [4, 4],
        "four to a front"
    );
    assert_eq!(
        super::act::fronts(&ctx(&hard), &memory, base, soldiers(7)).len(),
        1,
        "too few for two fronts"
    );
    assert_eq!(
        super::act::fronts(&ctx(&medium), &memory, base, soldiers(8)).len(),
        1,
        "medium has one front"
    );
    let blind = super::act::fronts(&ctx(&hard), &Memory::from(0), base, soldiers(8));
    assert_eq!(
        (blind.len(), blind[0].0, blind[0].1),
        (1, None, -base),
        "nothing known: where a rival's base would stand"
    );
    let easy = data.difficulty.level(Some("easy")).unwrap().clone();
    assert!(
        ctx(&easy).holding_off() && !ctx(&medium).holding_off(),
        "easy holds off at the start"
    );
}

#[test]
fn the_personalities_are_the_documents_four_each_with_its_behaviour() {
    // Section 12, "Kişilikler", whatever the night report tunes the numbers to: the conqueror leans
    // to the army and goes to war soonest, the architect to the economy and the wonder and goes
    // latest, the raider alone trains riders first and hunts villagers, the guardian leans to
    // regions and defence and alone keeps guards on them.
    let data = data();
    let ai = data.ai.expect("data/ai/");
    let p = &ai.strategy.personalities;
    let ids: Vec<&str> = p.keys().map(String::as_str).collect();
    assert_eq!(ids, ["architect", "conqueror", "guardian", "raider"]);
    let leans_most = |id: &str, to: &[Priority]| {
        let lean = &p[id].lean;
        let top = lean.values().copied().fold(0.0, f32::max);
        to.iter().all(|k| lean.get(k) == Some(&top))
    };
    assert!(
        leans_most("conqueror", &[Priority::Army]),
        "{:?}",
        p["conqueror"].lean
    );
    assert!(
        leans_most("architect", &[Priority::Economy, Priority::Wonder]),
        "{:?}",
        p["architect"].lean
    );
    assert!(
        leans_most("guardian", &[Priority::Regions, Priority::Defence]),
        "{:?}",
        p["guardian"].lean
    );
    let rests: Vec<(f32, &str)> = p.iter().map(|(id, q)| (q.rest, id.as_str())).collect();
    let soonest = rests
        .iter()
        .copied()
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap();
    let latest = rests
        .iter()
        .copied()
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap();
    assert_eq!(
        (soonest.1, latest.1),
        ("conqueror", "architect"),
        "{rests:?}"
    );
    let alone = |what: &dyn Fn(&crate::data::ai::Personality) -> bool| {
        p.iter()
            .filter(|(_, q)| what(q))
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(alone(&|q| q.hunts), ["raider"]);
    assert_eq!(alone(&|q| q.riders > 0), ["raider"]);
    assert!(
        p["raider"].riders >= ai.plan.raid.least,
        "enough riders for a raid"
    );
    assert_eq!(alone(&|q| q.guards > 0), ["guardian"]);
}

#[test]
fn a_conqueror_is_rested_for_war_sooner_than_an_architect() {
    let mut world = duel();
    run(&mut world, 1);
    let rules = rules();
    let own = Own::of(&world, COMPUTER, &rules.villager).unwrap();
    // Its last war a minute ago.
    let step = world.get_resource::<SimClock>().unwrap().step;
    let rested = |rest: f32| {
        let mut memory = Memory::from(0);
        memory.last_war = step.saturating_sub(60 * u64::from(HZ));
        perceive(&world, &own, &rules, rest, &mut memory)
            .unwrap()
            .get(Input::SinceAttack)
    };
    let (conqueror, architect) = (
        rested(rules.personalities["conqueror"].rest),
        rested(rules.personalities["architect"].rest),
    );
    assert!(conqueror > architect, "{conqueror} against {architect}");
}

#[test]
fn a_raider_hunts_a_villager_at_medium_where_a_conqueror_does_not() {
    let units = [
        ("villager", HUMAN, Vec2::new(4.0, -6.0)),
        ("scout", COMPUTER, Vec2::new(5.0, 0.0)),
        ("light_cavalry", COMPUTER, Vec2::new(-34.0, 10.0)),
        ("light_cavalry", COMPUTER, Vec2::new(-35.0, 12.0)),
        ("light_cavalry", COMPUTER, Vec2::new(-36.0, 14.0)),
    ];
    let (mut raider, ids) = skirmish_as("medium", "raider", &units);
    run(&mut raider, 3);
    assert_eq!(
        raided(&raider, &ids[..1]),
        Some(ids[0]),
        "the raider hunts villagers"
    );
    let (mut easy, ids) = skirmish_as("easy", "raider", &units);
    run(&mut easy, 3);
    assert_eq!(
        raided(&easy, &ids[..1]),
        None,
        "but not at a difficulty that makes no raids"
    );
}

#[test]
fn a_raider_trains_its_raiding_party_first_at_its_stable() {
    let mut world = start();
    let data = world.get_resource::<GameData>().unwrap().clone();
    let ai = data.ai.as_ref().unwrap();
    let base = Scenario::test_duel().players[1].base;
    let inward = (-base).normalize();
    sim::raise_for_test(&mut world, "stable", COMPUTER, base + inward * 30.0);
    world
        .get_resource_mut::<sim::Ages>()
        .unwrap()
        .0
        .insert(COMPUTER, crate::data::Age::Kingdom);
    let parts = super::landing::Parts::default();
    let known = having_seen(&[("militia", 6)]);
    let medium = data.difficulty.level(Some("medium")).unwrap().clone();
    let first = |world: &World, personality: &str| {
        let own = Own::of(world, COMPUTER, "villager").unwrap();
        let personality = &ai.strategy.personalities[personality];
        let ctx = super::act::Ctx {
            world,
            data: &data,
            own: &own,
            known: &known,
            rules: &ai.plan,
            villagers: 20,
            villager: "villager",
            step: 0,
            parts: &parts,
            level: &medium,
            personality,
        };
        super::army::riders_first(&ctx, "stable")
    };
    assert_eq!(
        first(&world, "raider").as_deref(),
        Some("light_cavalry"),
        "a raider's first soldiers are its party's riders"
    );
    assert_eq!(
        first(&world, "conqueror"),
        None,
        "another trains as its army wants"
    );
    for i in 0..ai.strategy.personalities["raider"].riders {
        sim::spawn_for_test(
            &mut world,
            "light_cavalry",
            COMPUTER,
            base + inward * 20.0 + Vec2::new(i as f32, 0.0),
        );
    }
    assert_eq!(
        first(&world, "raider"),
        None,
        "with its party, as its army wants"
    );
}

#[test]
fn a_guardian_keeps_its_soldiers_on_each_region_it_holds_and_lets_them_go_when_it_is_lost() {
    let (mut world, soldiers) = skirmish_as("medium", "guardian", &[]);
    let base = Scenario::test_duel().players[1].base;
    let soldiers: Vec<sim::SimId> = soldiers
        .into_iter()
        .chain((0..5).map(|i| {
            sim::spawn_for_test(
                &mut world,
                "militia",
                COMPUTER,
                base * 0.7 + Vec2::new(i as f32 * 1.5, 0.0),
            )
        }))
        .collect();
    // A neutral region it holds.
    let (region, centre) = {
        let mut regions = world.get_resource_mut::<sim::region::Regions>().unwrap();
        let r = regions
            .list
            .iter_mut()
            .find(|r| r.kind == sim::region::RegionKind::Normal)
            .expect("a neutral region on the duel");
        r.owner = Some(COMPUTER);
        (r.id, r.centre)
    };
    run(&mut world, 2);
    let wanted = rules().personalities["guardian"].guards as usize;
    let guards = world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER]
        .campaign
        .guards
        .get(&region)
        .cloned()
        .unwrap_or_default();
    assert_eq!(guards.len(), wanted, "its guards");
    assert!(guards.iter().all(|g| soldiers.contains(g)));
    let sent = world.get_resource::<CommandQueue>().unwrap().log.iter().any(|c| matches!(&c.kind, CommandKind::Move { units, to } if c.player == COMPUTER && *units == guards && *to == centre));
    assert!(sent, "sent to its flag point");
    run(&mut world, 5);
    assert_eq!(
        world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER]
            .campaign
            .guards
            .get(&region),
        Some(&guards),
        "the same, kept"
    );
    world
        .get_resource_mut::<sim::region::Regions>()
        .unwrap()
        .list
        .iter_mut()
        .find(|r| r.id == region)
        .unwrap()
        .owner = None;
    run(&mut world, 2);
    assert!(
        world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER]
            .campaign
            .guards
            .is_empty(),
        "lost: they go back to the army"
    );
}

/// Beside whatever it pursues, a computer player with its villagers at the plan rules' share
/// raises the next age's buildings, the preferred ones first, and with them standing advances;
/// short of villagers it does neither; without `age_up` never.
#[test]
fn with_its_villagers_there_the_next_age_is_pursued_beside_any_priority() {
    use super::plan::Act::*;
    let mut world = start();
    let data = world.get_resource::<GameData>().unwrap().clone();
    let mut rules = data.ai.clone().unwrap().plan;
    let own = |w: &World| Own::of(w, COMPUTER, "villager").unwrap();
    rules.age_up = Some(crate::data::ai::AgeUp { villagers: 0.8 });
    let target = 20;
    assert_eq!(
        super::age_up(&world, &data, &rules, &own(&world), target),
        [],
        "four villagers of twenty: not yet"
    );
    // Sixteen villagers: the two kinds the Kingdom age asks for, the plan's first two.
    for i in 0..12 {
        sim::spawn_for_test(
            &mut world,
            "villager",
            COMPUTER,
            Vec2::new(30.0 + i as f32, -30.0),
        );
    }
    assert_eq!(
        super::age_up(&world, &data, &rules, &own(&world), target),
        [Build("lumber_camp".into()), Build("mill".into())]
    );
    // Both standing: the advance.
    for (kind, at) in [
        ("lumber_camp", Vec2::new(20.0, -10.0)),
        ("mill", Vec2::new(10.0, -20.0)),
    ] {
        sim::raise_for_test(&mut world, kind, COMPUTER, at);
    }
    assert_eq!(
        super::age_up(&world, &data, &rules, &own(&world), target),
        [Advance]
    );
    rules.age_up = None;
    assert_eq!(
        super::age_up(&world, &data, &rules, &own(&world), target),
        [],
        "only with the rules' share"
    );
}

/// From the start, a computer player's scout rides to the nearest open region and takes it, then
/// goes on to the next; a region the rival holds is left to the army.
#[test]
fn the_scout_claims_the_open_regions_from_the_start() {
    let mut world = World::new();
    sim::setup(&mut world, data(), &Scenario::test_duel()).unwrap();
    super::start(&mut world, &[COMPUTER], 7);
    let held = |w: &World| {
        w.get_resource::<crate::sim::region::Regions>()
            .unwrap()
            .list
            .iter()
            .filter(|r| {
                r.owner == Some(COMPUTER)
                    && matches!(
                        r.kind,
                        crate::sim::region::RegionKind::Normal
                            | crate::sim::region::RegionKind::Rich
                    )
            })
            .count()
    };
    assert_eq!(held(&world), 0);
    run(&mut world, 150);
    let first = held(&world);
    assert!(
        first >= 1,
        "in two and a half minutes its scout took a region"
    );
    run(&mut world, 150);
    assert!(held(&world) > first, "and went on to another");
}
