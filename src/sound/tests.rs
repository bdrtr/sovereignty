use super::*;
use crate::data::GameData;
use crate::sim::{PlayerId, Scenario};

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    crate::sim::setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
    world
}

#[test]
fn a_shot_sounds_like_what_loosed_it() {
    let mut world = duel();
    let mut by =
        |kind: &str| crate::sim::spawn_for_test(&mut world, kind, PlayerId(0), Vec2::new(0.0, 0.0));
    let (archer, janissary, cannon, mangonel) =
        (by("archer"), by("janissary"), by("cannon"), by("mangonel"));
    let sounds: Vec<Cue> = [
        (archer, false),
        (janissary, false),
        (cannon, true),
        (mangonel, true),
    ]
    .iter()
    .map(|&(from, splash)| shot(&world, from, splash))
    .collect();
    assert_eq!(
        sounds,
        [Cue::Arrow, Cue::Musket, Cue::Cannon, Cue::Catapult]
    );
    // A tower is a bow; a shooter already gone is judged by its shot.
    let tower = world.get_resource::<GameData>().unwrap().buildings["watch_tower"].clone();
    let tower =
        crate::sim::spawn_building_for_tests(&mut world, &tower, PlayerId(0), Vec2::new(20.0, 0.0))
            .unwrap();
    let tower = world
        .query::<&crate::sim::SimBuilding>()
        .get(tower)
        .unwrap()
        .id;
    assert_eq!(shot(&world, tower, false), Cue::Arrow);
    assert_eq!(
        shot(&world, crate::sim::SimId(999_999), true),
        Cue::Catapult
    );
}

#[test]
fn every_burst_has_its_sound() {
    let world = duel();
    let heard: Vec<Option<Cue>> = [
        Burst::HitUnit,
        Burst::HitBuilding,
        Burst::Fell,
        Burst::Sank,
        Burst::Raised(6.0),
        Burst::Collapsed(6.0),
    ]
    .into_iter()
    .map(|b| heard(&world, b))
    .collect();
    assert_eq!(
        heard,
        [
            Some(Cue::Clash),
            Some(Cue::Thunk),
            Some(Cue::Fall),
            Some(Cue::Splash),
            Some(Cue::Built),
            Some(Cue::Collapse)
        ]
    );
    // A gun's flash is heard as its shot, a ball landing as what it hits.
    assert_eq!(
        super::heard(
            &world,
            Burst::Fired {
                cannon: true,
                toward: Vec3::X
            }
        ),
        None
    );
    assert_eq!(super::heard(&world, Burst::Landed { wet: false }), None);
}

#[test]
fn the_ears_hang_over_the_point_looked_at_left_to_the_west_and_higher_and_wider_as_the_camera_rises(
) {
    let mut world = World::new();
    let mut camera = crate::view::camera::RtsCamera::new(Vec2::new(10.0, -20.0), 200.0);
    world.insert_resource(camera.clone());
    let (left, right) = ears(&world);
    assert!(
        left[0] < 10.0 && right[0] > 10.0 && (left[0] + right[0]) / 2.0 == 10.0,
        "{left:?} {right:?}"
    );
    assert!(left[2] == -20.0 && right[2] == -20.0 && left[1] > 0.0);
    camera.height = crate::view::camera::MAX_HEIGHT;
    world.insert_resource(camera);
    let (high_left, high_right) = ears(&world);
    assert!(high_left[1] > left[1] && high_right[0] - high_left[0] > right[0] - left[0]);
}

/// With no strategy camera (a showcase's flown camera), the ears hang over the ground the primary
/// camera looks at, apart along its right: turned to look west, its left ear is to the south.
#[test]
fn without_the_strategy_camera_the_ears_follow_the_primary_camera_turned() {
    let mut world = World::new();
    let rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
        * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_4);
    world.spawn_bundle((
        Transform::new(Vec3::new(30.0, 20.0, 5.0)).with_rotation(rotation),
        gizmo::prelude::Camera::new(0.6, 0.1, 500.0, true),
    ));
    let (left, right) = ears(&world);
    let middle = Vec2::new((left[0] + right[0]) / 2.0, (left[2] + right[2]) / 2.0);
    assert!(
        middle.distance(Vec2::new(10.0, 5.0)) < 1e-3,
        "over the ground looked at, 20 m west: {middle}"
    );
    assert!(
        left[2] > right[2] && (left[0] - right[0]).abs() < 1e-3,
        "left to the south, looking west: {left:?} {right:?}"
    );
    assert!((left[1] - 20.0 * EAR_HEIGHT).abs() < 1e-3);
}

#[test]
fn a_take_is_one_of_the_cues_files_at_a_pitch_near_its_own() {
    let mut hearing = Hearing {
        dice: 0x9E37_79B9,
        ..Default::default()
    };
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..200 {
        let (name, pitch) = hearing.take(Cue::Clash);
        assert!(
            (1.0 - PITCH_SPREAD..=1.0 + PITCH_SPREAD).contains(&pitch),
            "{pitch}"
        );
        seen.insert(name);
    }
    let all: std::collections::BTreeSet<String> = (1..=4).map(|n| sound_name("clash", n)).collect();
    assert_eq!(seen, all, "every take, and no other");
}

#[test]
fn every_cue_has_its_files() {
    let dir = crate::data::root().join("assets/audio/sfx");
    for cue in CUES {
        let k = kind(cue);
        for n in 1..=k.takes {
            let path = dir.join(format!("{}_{n}.ogg", k.name));
            assert!(
                path.is_file(),
                "{} is missing: tools/audio/sfx.py makes it",
                path.display()
            );
        }
    }
}

#[test]
fn without_an_output_device_nothing_plays_and_the_bursts_are_let_go() {
    let mut world = duel();
    world
        .get_resource_mut_or_default::<Bursts>()
        .0
        .push((Vec3::ZERO, Burst::Fell));
    cue(&mut world, Cue::Horn);
    update(&mut world, 1.0 / 60.0);
    assert!(world.get_resource::<Bursts>().unwrap().0.is_empty());
    assert!(world.get_resource::<Asked>().unwrap().0.is_empty());
    assert!(
        world.get_resource::<Hearing>().is_none() && world.get_resource::<AudioManager>().is_none()
    );
}

#[test]
fn a_window_hears_from_its_first_match_not_its_settings_screen() {
    let mut world = World::new();
    want(&mut world);
    update(&mut world, 1.0 / 60.0);
    assert!(
        world.get_resource::<Wanted>().is_some(),
        "no match yet: the device waits"
    );
    assert!(
        world.get_resource::<Hearing>().is_none() && world.get_resource::<AudioManager>().is_none()
    );
}
