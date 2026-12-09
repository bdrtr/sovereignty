//! The match's settings (design document, section 8, "Maç ayarları").

use gizmo::prelude::*;

use super::settings::{MatchSettings, SettingsError};
use super::sovereignty::Sovereignty;
use super::*;
use crate::data::Age;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn data() -> GameData {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    data
}

fn duel(settings: MatchSettings) -> World {
    let mut world = World::new();
    setup(
        &mut world,
        data(),
        &Scenario::test_duel().with_settings(settings),
    )
    .expect("the duel sets up");
    world
}

fn outcome(world: &World) -> Outcome {
    world.get_resource::<Outcome>().unwrap().clone()
}

#[test]
fn without_settings_a_match_plays_by_the_rules_as_they_are() {
    let data = data();
    let mut world = World::new();
    setup(&mut world, data.clone(), &Scenario::test_duel()).unwrap();
    assert_eq!(
        world.get_resource::<MatchSettings>().as_deref(),
        Some(&MatchSettings::of(&data))
    );
    assert_eq!(MatchSettings::of(&data).start_age, Age::Tribal);
}

#[test]
fn the_target_and_the_cap_are_the_settings_and_stay_so_over_a_reloaded_file() {
    let defaults = MatchSettings::of(&data());
    let mut world = duel(MatchSettings {
        target: Some(3000),
        pop_cap: 75,
        ..defaults
    });
    let rules = |w: &World| {
        let d = w.get_resource::<GameData>().unwrap();
        (d.rules.sovereignty.target, d.rules.pop_cap)
    };
    assert_eq!(rules(&world), (3000, 75));
    assert!(economy::population(&world, ME).cap <= 75, "the cap holds");
    replace_data(&mut world, data());
    assert_eq!(
        rules(&world),
        (3000, 75),
        "a reloaded match.ron does not undo the settings"
    );
    // 3,000 points win.
    world
        .get_resource_mut::<Sovereignty>()
        .unwrap()
        .0
        .insert(THEM, 3000.0);
    step(&mut world);
    assert_eq!(
        (outcome(&world).winner, outcome(&world).how),
        (Some(THEM), Some(Victory::Sovereignty))
    );
}

#[test]
fn with_no_target_no_one_wins_on_points_or_is_warned() {
    let defaults = MatchSettings::of(&data());
    let mut world = duel(MatchSettings {
        target: None,
        ..defaults
    });
    world
        .get_resource_mut::<Sovereignty>()
        .unwrap()
        .0
        .insert(THEM, 50_000.0);
    step(&mut world);
    let o = outcome(&world);
    assert_eq!(o.winner, None);
    assert!(o.revealed.is_empty(), "no one warned");
}

#[test]
fn with_no_wonder_victory_a_wonder_is_not_timed() {
    let defaults = MatchSettings::of(&data());
    let mut world = duel(MatchSettings {
        wonder_victory: false,
        ..defaults
    });
    let def = world.get_resource::<GameData>().unwrap().buildings["wonder"].clone();
    building::spawn(&mut world, &def, ME, Vec3::new(0.0, 0.0, 20.0)).expect("open ground");
    let hold = world
        .get_resource::<GameData>()
        .unwrap()
        .rules
        .victory
        .wonder_hold;
    for _ in 0..=(hold as u32) * HZ {
        step(&mut world);
    }
    let o = outcome(&world);
    assert!(o.wonders.is_empty());
    assert_eq!(o.winner, None);
}

#[test]
fn a_match_started_in_a_later_age_has_every_player_in_it_with_their_nations_age_bonuses() {
    let data = data();
    // The Ottomans' age bonus in the empire age opens the foundry (their own thing).
    let defaults = MatchSettings::of(&data);
    let mut later = World::new();
    setup(
        &mut later,
        data.clone(),
        &Scenario::test_duel().with_settings(MatchSettings {
            start_age: Age::Empire,
            ..defaults.clone()
        }),
    )
    .unwrap();
    assert_eq!(
        (age::of(&later, ME), age::of(&later, THEM)),
        (Age::Empire, Age::Empire)
    );
    let mut first = World::new();
    setup(&mut first, data.clone(), &Scenario::test_duel()).unwrap();
    assert_eq!(age::of(&first, ME), Age::Tribal);
    // Reaching the empire age applied what it gives: the modifiers differ from a first-age start.
    let hash = |w: &World| {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        w.get_resource::<modifiers::Modifiers>()
            .unwrap()
            .hash_into(&mut h);
        std::hash::Hasher::finish(&h)
    };
    let gives = data
        .nations
        .values()
        .find(|n| n.id == Scenario::NATION)
        .is_some_and(|n| n.age_bonuses.iter().any(|b| b.age <= Age::Empire));
    assert!(
        !gives || hash(&later) != hash(&first),
        "the nation's age bonuses up to the empire age applied"
    );
    assert_ne!(state_hash(&later), state_hash(&first));
}

#[test]
fn settings_the_data_cannot_play_are_refused() {
    let data = data();
    let defaults = MatchSettings::of(&data);
    let refused = |s: MatchSettings| Scenario::test_duel().with_settings(s).validate(&data);
    assert_eq!(
        refused(MatchSettings {
            pop_cap: 0,
            ..defaults.clone()
        }),
        Err(SetupError::Settings(SettingsError::Zero))
    );
    assert_eq!(
        refused(MatchSettings {
            target: Some(0),
            ..defaults.clone()
        }),
        Err(SetupError::Settings(SettingsError::Zero))
    );
    assert_eq!(
        refused(MatchSettings {
            start_age: Age::Industrial,
            industrial: false,
            ..defaults.clone()
        }),
        Err(SetupError::Settings(SettingsError::IndustrialOff))
    );
    assert_eq!(
        refused(MatchSettings {
            start_age: Age::Industrial,
            industrial: true,
            ..defaults.clone()
        }),
        Ok(())
    );
    assert_eq!(
        MatchSettings::ages(&data),
        [
            Age::Tribal,
            Age::Kingdom,
            Age::Empire,
            Age::Sovereignty,
            Age::Industrial
        ]
    );
    let mut without = data.clone();
    without.ages.remove(&Age::Sovereignty);
    let refused = Scenario::test_duel()
        .with_settings(MatchSettings {
            start_age: Age::Sovereignty,
            ..defaults
        })
        .validate(&without);
    assert_eq!(
        refused,
        Err(SetupError::Settings(SettingsError::NoSuchAge(
            Age::Sovereignty
        )))
    );
}

#[test]
fn the_industrial_age_is_on_with_its_own_target_and_off_ends_the_ages_in_the_fourth() {
    let data = data();
    let defaults = MatchSettings::of(&data);
    assert!(defaults.industrial, "on unless turned off (section 3)");
    assert_eq!(
        defaults.target,
        Some(8000),
        "its default target (section 8)"
    );
    let off = duel(MatchSettings {
        industrial: false,
        target: Some(MatchSettings::default_target(&data, false)),
        ..defaults.clone()
    });
    let on = duel(defaults);
    let last = |w: &World| {
        w.get_resource::<GameData>()
            .unwrap()
            .ages
            .keys()
            .last()
            .copied()
    };
    assert_eq!(
        (last(&on), last(&off)),
        (Some(Age::Industrial), Some(Age::Sovereignty))
    );
    assert_eq!(
        off.get_resource::<GameData>()
            .unwrap()
            .rules
            .sovereignty
            .target,
        6000
    );
    // Reloading the files keeps it out.
    let mut off = off;
    replace_data(&mut off, data);
    assert_eq!(
        last(&off),
        Some(Age::Sovereignty),
        "a reloaded ages.ron does not bring it back"
    );
}

#[test]
fn a_made_map_sets_up_with_its_settings() {
    let data = data();
    let defaults = MatchSettings::of(&data);
    let map = MapChoice::Made {
        template: "plateau".into(),
        size: "2v2".into(),
        seed: 5,
    };
    let scenario = map.scenario(&data).unwrap().with_settings(MatchSettings {
        start_age: Age::Kingdom,
        pop_cap: 100,
        ..defaults
    });
    assert_eq!(
        MapChoice::Test("nowhere".into()).scenario(&data).err(),
        Some(mapgen::MapError::UnknownTemplate("nowhere".into()))
    );
    let mut world = World::new();
    setup(&mut world, data, &scenario).unwrap();
    assert_eq!(world.get_resource::<Nations>().unwrap().0.len(), 4);
    assert!(scenario
        .players
        .iter()
        .all(|p| age::of(&world, p.player) == Age::Kingdom));
    assert_eq!(world.get_resource::<GameData>().unwrap().rules.pop_cap, 100);
}

#[test]
fn with_the_raids_off_no_wave_comes_even_after_a_reload() {
    let data = data_with_waves();
    assert!(!data.rules.waves.is_empty(), "the rules have raids");
    let mut world = World::new();
    setup(
        &mut world,
        data.clone(),
        &Scenario::test_duel().with_settings(MatchSettings {
            raids: false,
            ..MatchSettings::of(&data)
        }),
    )
    .unwrap();
    assert!(world
        .get_resource::<GameData>()
        .unwrap()
        .rules
        .waves
        .is_empty());
    replace_data(&mut world, data);
    assert!(
        world
            .get_resource::<GameData>()
            .unwrap()
            .rules
            .waves
            .is_empty(),
        "a reloaded match.ron does not bring them back"
    );
}

fn data_with_waves() -> GameData {
    GameData::load(&crate::data::default_dir()).expect("repository data loads")
}

#[test]
fn computer_players_gather_at_their_difficultys_rate_and_a_level_the_data_lacks_is_refused() {
    let mut data = data();
    let medium = MatchSettings::of(&data)
        .level(&data)
        .cloned()
        .expect("a default level");
    assert_eq!(
        (medium.reaction, medium.gather),
        (1.5, 1.0),
        "medium: 1.5 s reaction, ×1.0 gathering (section 12's table)"
    );
    let villager = modifiers::unit_tags(data.unit("villager").unwrap());
    let rate = |w: &World, p: PlayerId| {
        w.get_resource::<modifiers::Modifiers>().unwrap().factor(
            p,
            &villager,
            crate::data::Stat::GatherRate,
        )
    };

    // Medium: no advantage.
    let world = duel(MatchSettings {
        computers: vec![THEM],
        ..MatchSettings::of(&data)
    });
    assert_eq!((rate(&world, ME), rate(&world, THEM)), (1.0, 1.0));

    // Sultan's: its computer players alone have it.
    let sultan = data
        .difficulty
        .level(Some("sultan"))
        .cloned()
        .expect("sultan");
    assert_eq!(
        (sultan.reaction, sultan.gather),
        (0.25, 1.2),
        "sultan: 0.25 s reaction, ×1.2 gathering"
    );
    let mut world = World::new();
    let sultan = MatchSettings {
        computers: vec![THEM],
        difficulty: Some("sultan".into()),
        ..MatchSettings::of(&data)
    };
    setup(
        &mut world,
        data.clone(),
        &Scenario::test_duel().with_settings(sultan),
    )
    .unwrap();
    assert_eq!(rate(&world, ME), 1.0, "not the player's");
    assert!(
        (rate(&world, THEM) - 1.2).abs() < 1e-6,
        "the computer player's: {}",
        rate(&world, THEM)
    );

    let refused = Scenario::test_duel()
        .with_settings(MatchSettings {
            computers: vec![THEM],
            difficulty: Some("godlike".into()),
            ..MatchSettings::of(&data)
        })
        .validate(&data);
    assert_eq!(
        refused,
        Err(SetupError::Settings(SettingsError::NoSuchDifficulty(
            "godlike".into()
        )))
    );
    data.difficulty.default = "godlike".into();
    assert!(
        data.difficulty.problem().is_some(),
        "a default that is no level is refused with difficulty.ron"
    );
}
