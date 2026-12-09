use super::*;

#[test]
fn the_language_goes_from_the_systems_through_each_the_game_speaks_and_back() {
    let mut prefs = Prefs::default();
    let mut seen = Vec::new();
    for _ in 0..3 {
        Setting::Language.next(&mut prefs);
        seen.push(prefs.language.clone());
    }
    assert_eq!(seen, [Some("en".to_string()), Some("tr".to_string()), None]);
}

#[test]
fn a_slider_stands_where_its_setting_is_and_sets_it_back() {
    let mut prefs = Prefs::default();
    for setting in COLUMNS.iter().flatten().copied() {
        let Some(level) = setting.level(&prefs) else {
            continue;
        };
        assert!((0.0..=1.0).contains(&level), "{setting:?} at {level}");
        let before = prefs.clone();
        setting.set_level(&mut prefs, level);
        assert_eq!(
            prefs, before,
            "{setting:?} set where it stands changes nothing"
        );
    }
    Setting::CameraSpeed.set_level(&mut prefs, 0.0);
    assert_eq!(prefs.camera_speed, CAMERA_SPEEDS.0);
    Setting::CameraSpeed.set_level(&mut prefs, 1.0);
    assert_eq!(prefs.camera_speed, CAMERA_SPEEDS.1);
    Setting::Music.set_level(&mut prefs, 0.3);
    assert_eq!(prefs.volume.music, 0.3);
}

#[test]
fn every_setting_and_every_value_has_its_words_in_both_languages() {
    for language in lang::LANGUAGES {
        let mut world = World::new();
        world.insert_resource(lang::locale(language));
        let mut prefs = Prefs::default();
        for setting in COLUMNS.iter().flatten().copied() {
            if let Some(key) = setting.name() {
                lang::text(&world, key);
            }
            // Every value the setting goes through.
            for _ in 0..4 {
                assert!(!setting.shown(&world, &prefs).is_empty(), "{setting:?}");
                setting.next(&mut prefs);
            }
        }
        assert_eq!(lang::missing(&world), Vec::<String>::new(), "in {language}");
    }
}

#[test]
fn the_menu_fits_a_phone_held_sideways_with_rows_a_finger_can_press() {
    let phone = Vec2::new(1164.0, 524.0);
    let (at, size, (row, _)) = panel_box(phone, true);
    assert!(at.y >= 0.0 && at.y + size.y <= phone.y, "{at} {size}");
    assert!(at.x >= 0.0 && at.x + size.x <= phone.x);
    assert!(row >= 64.0, "48 dp at the touch screen's least scale");
    let desktop = Vec2::new(1024.0, 600.0);
    let (at, size, _) = panel_box(desktop, false);
    assert!(at.y + size.y <= desktop.y && at.x + size.x <= desktop.x);
}

#[test]
fn a_spawned_menu_is_shut_and_shows_only_its_cog_and_one_slider_for_each_level() {
    let mut world = World::new();
    spawn(&mut world, Fonts::NONE);
    spawn(&mut world, Fonts::NONE);
    assert!(!is_open(&world));
    let (_, controls) = controls(&world).expect("spawned");
    assert_eq!(controls.len(), 9, "nine settings with names, spawned once");
    let sliders = controls
        .iter()
        .filter(|(_, b)| world.query::<&Slider>().get(*b).is_some())
        .count();
    assert_eq!(sliders, 6, "five volumes and the camera's speed");
}
