use super::*;

fn kept() -> KeptReplay {
    KeptReplay {
        path: PathBuf::from("/r/2026-12-08-1430-plateau.ron"),
        when: "2026-12-08 14:30 UTC".into(),
        map: Some("plateau".into()),
        nations: vec!["ottoman".into(), "england".into()],
        steps: u64::from(HZ) * (31 * 60 + 20),
    }
}

#[test]
fn a_kept_replay_reads_as_when_where_who_and_how_long_in_both_languages() {
    let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    for language in lang::LANGUAGES {
        let mut world = World::new();
        world.insert_resource(lang::locale(language));
        let line = describe(&world, &data, &kept());
        assert!(line.starts_with("2026-12-08 14:30 UTC  ·  "), "{line}");
        assert!(line.ends_with("  ·  31:20"), "{line}");
        let ottoman = lang::name(
            &world,
            Kind::Nation,
            "ottoman",
            &data.nations["ottoman"].name,
        );
        assert!(line.contains(&ottoman), "{line}");
        let test_map = KeptReplay {
            map: None,
            ..kept()
        };
        assert!(describe(&world, &data, &test_map).contains(&lang::text(&world, "menu.test_map")));
        for item in [
            Item::Play,
            Item::Tutorial,
            Item::Replays,
            Item::Settings,
            Item::Quit,
        ] {
            lang::text(&world, item.key());
        }
        for key in [
            "menu.title",
            "menu.back",
            "menu.main_menu",
            "menu.no_replays",
        ] {
            lang::text(&world, key);
        }
        lang::text_with(&world, "menu.replay_refused", &[("why", "x")]);
        assert_eq!(lang::missing(&world), Vec::<String>::new(), "in {language}");
    }
}

#[test]
fn the_title_is_the_games_name_alone_in_every_language() {
    for language in lang::LANGUAGES {
        let mut world = World::new();
        world.insert_resource(lang::locale(language));
        assert_eq!(lang::text(&world, "menu.title"), "Sovereignty");
    }
}

#[test]
fn the_menu_has_a_motif_for_each_nation_and_replays_only_where_they_are_kept() {
    let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    let mut world = World::new();
    spawn(&mut world, Fonts::NONE, &data, None);
    {
        let menu = world.get_resource::<MainMenu>().expect("spawned");
        assert_eq!(menu.motifs.len(), data.nations.len());
        assert!(menu.button(Item::Play).is_some() && menu.button(Item::Settings).is_some());
        assert!(
            menu.button(Item::Replays).is_none(),
            "no folder, no replays"
        );
    }
    close(&mut world);
    assert!(world.get_resource::<MainMenu>().is_none());
    spawn(
        &mut world,
        Fonts::NONE,
        &data,
        Some(vec![kept(); MOST_REPLAYS + 3]),
    );
    let menu = world.get_resource::<MainMenu>().expect("spawned");
    assert!(menu.button(Item::Replays).is_some());
    assert_eq!(
        menu.replay_buttons().0.len(),
        MOST_REPLAYS,
        "the newest, at most {MOST_REPLAYS}"
    );
}
