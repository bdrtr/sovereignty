//! The strategy layer: what it pursues in the situations section 12 names, and what it knows in a
//! real match.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::perception::{perceive, Memory, Perception};
use super::strategy::weigh;
use super::{think, AiPlayers};
use crate::data::ai::{Input, Priority};
use crate::data::{AiRules, GameData};
use crate::sim::{self, Command, CommandKind, CommandQueue, Health, PlayerId, Scenario, SimClock, SimIndex, SimUnit, HZ};

const HUMAN: PlayerId = PlayerId(0);
const COMPUTER: PlayerId = PlayerId(1);

fn data() -> GameData {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    data
}

fn rules() -> AiRules {
    data().ai.expect("data/ai/strategy.ron")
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
    rules.personalities.keys().map(|id| (id.clone(), weigh(p, &rules, id, None).chosen)).collect()
}

fn all(p: &Perception, priority: Priority) {
    for (id, got) in chosen(p) {
        assert_eq!(got, priority, "the {id}: {:?}", weigh(p, &rules(), &id, None).scores);
    }
}

#[test]
fn at_the_start_everyone_minds_the_economy() {
    all(&opening(), Priority::Economy);
}

#[test]
fn rivals_in_the_base_turn_everyone_to_defence() {
    all(&with(opening(), &[(Input::Threat, 0.7), (Input::BaseSafe, 0.3), (Input::Losses, 0.4)]), Priority::Defence);
}

#[test]
fn with_the_villagers_there_and_the_age_paid_for_everyone_advances() {
    let p = with(opening(), &[(Input::VillagerShortfall, 0.0), (Input::AgeAffordable, 1.0), (Input::AgeReady, 1.0), (Input::OpenRegions, 0.2)]);
    all(&p, Priority::Age);
    // There is no age past the last: never pursued.
    let last = Perception { next_age: false, ..p };
    assert!(chosen(&last).iter().all(|(_, got)| *got != Priority::Age));
}

#[test]
fn in_the_wonders_age_with_its_price_and_a_safe_base_the_architect_raises_one_and_no_one_without_wonder_victory() {
    let p = Perception {
        wonder_open: true,
        next_age: false,
        ..with(opening(), &[(Input::VillagerShortfall, 0.0), (Input::WonderAffordable, 1.0), (Input::OpenRegions, 0.2)])
    };
    let rules = rules();
    assert_eq!(weigh(&p, &rules, "architect", None).chosen, Priority::Wonder);
    let closed = Perception { wonder_open: false, ..p };
    assert!(chosen(&closed).iter().all(|(_, got)| *got != Priority::Wonder));
}

#[test]
fn rested_with_the_economy_standing_and_a_stronger_rival_seen_the_conqueror_goes_to_war() {
    let p = with(opening(), &[(Input::VillagerShortfall, 0.0), (Input::SinceAttack, 1.0), (Input::EnemyArmy, 0.7), (Input::OwnArmy, 0.3), (Input::OpenRegions, 0.2)]);
    assert_eq!(weigh(&p, &rules(), "conqueror", None).chosen, Priority::Army);
}

#[test]
fn behind_on_points_with_regions_to_take_and_an_army_to_take_them_the_guardian_takes_regions() {
    let p = with(opening(), &[(Input::VillagerShortfall, 0.0), (Input::SinceAttack, 0.0), (Input::PointsBehind, 1.0), (Input::OwnArmy, 0.8), (Input::EnemyArmy, 0.2)]);
    assert_eq!(weigh(&p, &rules(), "guardian", None).chosen, Priority::Regions);
    // Every region held: never pursued.
    let held = Perception { region_open: false, ..p };
    assert!(chosen(&held).iter().all(|(_, got)| *got != Priority::Regions));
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
        assert_eq!(weigh(&close, &rules, "guardian", Some(current)).chosen, current);
    }
}

/// The duel with the human's base 60 m from the computer's, both starting with militia.
fn duel() -> World {
    let mut data = data();
    data.rules.start_units.extend(std::iter::repeat_n("militia".to_string(), 6));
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
    world.get_resource::<SimIndex>().unwrap().iter().filter(|(_, e)| units.get(*e).is_some_and(|u| u.owner == owner && u.kind == kind)).collect()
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
    let before = perceive(&world, COMPUTER, &rules, &mut memory).unwrap();
    assert_eq!(before.get(Input::Threat), 0.0);
    assert_eq!(before.get(Input::EnemyArmy), 0.0, "the human's militia 60 m off are out of its sight: it knows of none");
    let theirs = Scenario::test_duel().players[1].base;
    let step = world.get_resource::<SimClock>().unwrap().step;
    let units = units_of(&world, HUMAN, "militia").into_iter().map(|(id, _)| id).collect();
    world.get_resource_mut::<CommandQueue>().unwrap().push(Command { player: HUMAN, step, kind: CommandKind::Move { units, to: theirs + Vec2::new(0.0, 12.0) } });
    let mut defended = false;
    for _ in 0..90 {
        run(&mut world, 1);
        if world.get_resource::<AiPlayers>().unwrap().priority(COMPUTER) == Some(Priority::Defence) {
            defended = true;
            break;
        }
    }
    assert!(defended, "{:?}", world.get_resource::<AiPlayers>().unwrap().0[&COMPUTER].scores);
    let now = perceive(&world, COMPUTER, &rules, &mut memory).unwrap();
    assert!(now.get(Input::Threat) > 0.5, "{now:?}");
    assert_eq!(now.get(Input::EnemyArmy), 1.0, "all the army it knows of is theirs");
}
