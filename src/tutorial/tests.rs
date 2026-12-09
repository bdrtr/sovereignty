use super::*;
use crate::data::Resource;
use crate::lang;
use crate::sim::region::RegionKind;

fn data() -> GameData {
    GameData::load(&crate::data::default_dir()).expect("repository data loads")
}

/// The tutorial's match set up, seen by its learner, the mission at its first step.
fn begun() -> World {
    let data = data();
    let scenario = scenario(&data).expect("the tutorial's scenario");
    let mut world = World::new();
    sim::setup(&mut world, data, &scenario).expect("the tutorial sets up");
    world.insert_resource(Viewer {
        player: PlayerId(0),
    });
    start(&mut world);
    world
}

/// The mission moved to the step `chapter`.`step`.
fn at(world: &mut World, chapter: &str, step: &str) {
    let def = def(world).expect("the data has a tutorial");
    let index = def
        .steps()
        .position(|(c, s)| c.id == chapter && s.id == step)
        .expect("the step is the tutorial's");
    world.insert_resource(Mission {
        step: index,
        went_on: false,
        done: false,
    });
}

#[test]
fn the_six_chapters_are_the_documents_and_every_step_has_its_words_in_both_languages() {
    let data = data();
    let def = data.tutorial.as_ref().expect("data/tutorial.ron");
    let chapters: Vec<&str> = def.chapters.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(
        chapters,
        [
            "gathering",
            "building",
            "army",
            "ages",
            "regions",
            "logistics"
        ],
        "toplama, inşa, ordu, çağ atlama, bölge alma, lojistik"
    );
    for language in lang::LANGUAGES {
        let mut world = World::new();
        world.insert_resource(lang::locale(language));
        for chapter in &def.chapters {
            assert!(
                !lang::text(&world, &format!("tutorial.chapters.{}.title", chapter.id)).is_empty()
            );
            for step in &chapter.steps {
                assert!(!lang::text(
                    &world,
                    &format!("tutorial.chapters.{}.{}", chapter.id, step.id)
                )
                .is_empty());
            }
        }
        for key in [
            "tutorial.end.title",
            "tutorial.end.words",
            "tutorial.next",
            "tutorial.stay",
            "menu.tutorial",
        ] {
            lang::text(&world, key);
        }
        lang::text_with(&world, "tutorial.chapter", &[("n", "1"), ("of", "6")]);
        lang::text_with(&world, "tutorial.progress", &[("have", "1"), ("need", "2")]);
        assert_eq!(lang::missing(&world), Vec::<String>::new(), "in {language}");
    }
}

#[test]
fn the_match_is_the_duel_with_a_band_and_a_far_mine_and_no_way_to_win_it_on_points() {
    let data = data();
    let scenario = scenario(&data).expect("the tutorial's scenario");
    scenario.validate(&data).expect("it fits the data");
    let settings = scenario.settings.as_ref().expect("its own settings");
    assert!(
        settings.target.is_none()
            && !settings.wonder_victory
            && !settings.raids
            && settings.computers.is_empty(),
        "nothing ends the lesson, no one plays the other side"
    );
    let base = scenario.players[0].base;
    let def = data.tutorial.as_ref().unwrap();
    assert!(
        !scenario.units.is_empty() && scenario.units.iter().all(|u| u.player == PlayerId(1)),
        "the band is the other side's"
    );
    for unit in &scenario.units {
        assert!(
            unit.at.distance(base) > data.rules.main_radius,
            "the band keeps out of the villagers' way"
        );
        let flags: Vec<Vec2> = scenario
            .map
            .regions
            .iter()
            .map(|r| Vec2::new(r.at.0, r.at.1))
            .collect();
        assert!(
            flags
                .iter()
                .all(|f| f.distance(unit.at) > data.rules.regions.flag_radius * 2.0),
            "and off every flag: it would take the region"
        );
    }
    let kills = def
        .steps()
        .find_map(|(_, s)| {
            if let Goal::Kill(n) = s.goal {
                Some(n)
            } else {
                None
            }
        })
        .expect("a step to drive it off");
    assert_eq!(
        kills as usize,
        scenario.units.len(),
        "the fight is the whole band"
    );
    let mine = scenario
        .nodes
        .iter()
        .find(|n| n.kind == "gold_mine")
        .expect("the far mine");
    assert!(
        mine.at.distance(base) > data.rules.main_radius + 4.0,
        "a camp by it keeps what it is brought: beyond the main stock's reach"
    );
    // The bushes it adds all stand (none on a cell the base's own took), within the villagers' walk.
    let mut world = World::new();
    sim::setup(&mut world, data.clone(), &scenario).expect("the tutorial sets up");
    let added = scenario
        .nodes
        .iter()
        .filter(|n| n.kind == "berry_bush")
        .count();
    let own = data
        .rules
        .start_nodes
        .iter()
        .find(|n| n.kind == "berry_bush")
        .map_or(0, |n| n.count as usize);
    let near = world
        .query::<(&SimResource, &Transform)>()
        .iter()
        .filter(|(n, t)| {
            n.kind == "berry_bush" && Vec2::new(t.position.x, t.position.z).distance(base) < 20.0
        })
        .count();
    assert_eq!(
        near,
        own + added,
        "the base's {own} bushes and the tutorial's {added}"
    );
}

#[test]
fn a_step_that_is_read_waits_and_a_goal_already_met_passes_at_once() {
    let mut world = begun();
    let first = shown(&world).expect("a tutorial is played");
    assert_eq!(first.chapter, (1, 6));
    assert!(first.waits && !first.done);
    assert_eq!(first.words, "tutorial.chapters.gathering.welcome");
    update(&mut world);
    let steps = def(&world).unwrap().steps().count();
    assert_eq!(
        passed(&world),
        Some((0, steps)),
        "nothing passes a step that is read but going on"
    );
    go_on(&mut world);
    update(&mut world);
    assert_eq!(passed(&world).map(|p| p.0), Some(1));
    assert_eq!(goal(&world), Some(Goal::Select("villager".into())));

    // The stock already holds what a step asks for: it is passed as soon as it is reached.
    at(&mut world, "ages", "food");
    world
        .get_resource_mut::<sim::Stocks>()
        .unwrap()
        .0
        .get_mut(&PlayerId(0))
        .unwrap()
        .add(Resource::Food, 600 * MICRO);
    let before = passed(&world).unwrap().0;
    update(&mut world);
    assert_eq!(
        passed(&world).unwrap().0,
        before + 1,
        "500 food in the stock"
    );
    assert_eq!(
        shown(&world).unwrap().words,
        "tutorial.chapters.ages.advance"
    );
}

#[test]
fn what_a_step_counts_is_read_from_the_match() {
    let mut world = begun();
    at(&mut world, "gathering", "villagers");
    assert_eq!(
        shown(&world).unwrap().progress,
        Some((4, 6)),
        "the four villagers the match starts with, of six"
    );
    at(&mut world, "regions", "take");
    assert_eq!(
        shown(&world).unwrap().progress,
        Some((1, 2)),
        "the start region, of two"
    );
    at(&mut world, "army", "fight");
    assert_eq!(shown(&world).unwrap().progress, Some((0, 2)));
    world
        .get_resource_mut::<Records>()
        .unwrap()
        .0
        .get_mut(&PlayerId(0))
        .unwrap()
        .killed = 2;
    update(&mut world);
    assert_eq!(
        shown(&world).unwrap().title,
        "tutorial.chapters.ages.title",
        "the band driven off: the next chapter"
    );
    at(&mut world, "logistics", "haul");
    world
        .get_resource_mut::<Records>()
        .unwrap()
        .0
        .get_mut(&PlayerId(0))
        .unwrap()
        .hauled = 20 * MICRO;
    update(&mut world);
    let end = shown(&world).unwrap();
    assert!(end.done && end.targets.is_empty());
    assert_eq!(
        (end.title.as_str(), end.words.as_str()),
        ("tutorial.end.title", "tutorial.end.words")
    );
    update(&mut world);
    let steps = def(&world).unwrap().steps().count();
    assert_eq!(passed(&world), Some((steps, steps)), "done stays done");
}

#[test]
fn what_is_pointed_at_is_where_it_is_in_the_match() {
    let mut world = begun();
    // (the town center stands on its cells, a metre off the scenario's base)
    let Some(Target::Ground(base)) = target(&world, &Point::Own("town_center".into())) else {
        panic!("the learner's town center")
    };
    assert!(base.distance(Vec2::new(-48.0, 48.0)) < 2.0, "{base}");
    let Some(Target::Ground(bush)) = target(&world, &Point::Node("berry_bush".into())) else {
        panic!("the base has berry bushes")
    };
    assert!(
        bush.distance(base) < 14.0,
        "the nearest bush is the base's own, {bush}"
    );
    let Some(Target::Ground(raider)) = target(&world, &Point::Enemy) else {
        panic!("the band")
    };
    let band = data()
        .tutorial
        .as_ref()
        .map(|t| t.units[0].at)
        .map(|(x, z)| Vec2::new(x, z))
        .expect("the tutorial's band");
    assert!(
        raider.distance(band) < 4.0,
        "the nearest of the other side's is the band, not their town: {raider}"
    );
    assert_eq!(
        target(&world, &Point::Region),
        Some(Target::Ground(Vec2::new(0.0, 56.0))),
        "the nearest region no one holds"
    );
    assert_eq!(
        target(&world, &Point::Own("barracks".into())),
        None,
        "nothing to point at before one is built"
    );
    assert_eq!(
        target(&world, &Point::Button(Button::Advance)),
        Some(Target::Button(Button::Advance)),
        "a button is the HUD's to find"
    );
    // A step's targets keep its order: the button first, then what to select.
    at(&mut world, "gathering", "villagers");
    let targets = shown(&world).unwrap().targets;
    assert_eq!(
        targets,
        vec![
            Target::Button(Button::Train("villager".into())),
            Target::Ground(base)
        ]
    );
    // Every neutral region taken: the nearest of another's.
    let regions: Vec<Vec2> = {
        let mut r = world.get_resource_mut::<Regions>().unwrap();
        for region in r
            .list
            .iter_mut()
            .filter(|g| g.kind != RegionKind::Start(PlayerId(1)))
        {
            region.owner = Some(PlayerId(0));
        }
        r.list
            .iter()
            .filter(|g| g.owner != Some(PlayerId(0)))
            .map(|g| g.centre)
            .collect()
    };
    assert_eq!(
        target(&world, &Point::Region),
        regions.first().copied().map(Target::Ground)
    );
}
