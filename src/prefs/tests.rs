use super::*;
use gizmo::app::save::SaveData;

#[test]
fn the_defaults_are_the_game_as_it_was_before_there_were_settings() {
    let prefs = Prefs::default();
    assert_eq!(prefs.graphics, Graphics::High, "everything drawn");
    assert_eq!(
        (prefs.language, prefs.camera_speed, prefs.edge_pan),
        (None, 1.0, true)
    );
    let v = prefs.volume;
    assert!(
        v.music < v.effects && v.interface < v.effects && v.master == 1.0,
        "the music under the battle: {v:?}"
    );
}

#[test]
fn settings_kept_are_read_back_and_anything_out_of_range_is_brought_into_it() {
    let dir = std::env::temp_dir().join(format!("sovereignty-prefs-{}", std::process::id()));
    let path = dir.join("save.json");
    let mut chosen = Prefs {
        graphics: Graphics::Low,
        language: Some("tr".into()),
        camera_speed: 1.5,
        edge_pan: false,
        ..Prefs::default()
    };
    chosen.volume.music = 0.2;
    chosen.write(&mut SaveData::at(&path)).expect("written");
    assert_eq!(Prefs::read(&SaveData::at(&path)), chosen);

    let mut wild = chosen.clone();
    wild.volume.master = 3.0;
    wild.volume.voices = -0.5;
    wild.camera_speed = 40.0;
    wild.write(&mut SaveData::at(&path)).expect("written");
    let read = Prefs::read(&SaveData::at(&path));
    assert_eq!(
        (read.volume.master, read.volume.voices, read.camera_speed),
        (1.0, 0.0, CAMERA_SPEEDS.1)
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn settings_kept_by_an_older_game_keep_what_they_had_and_take_the_defaults_for_the_rest() {
    let mut save = SaveData::in_memory();
    save.set(
        KEY,
        &serde_json::json!({ "edge_pan": false, "volume": { "music": 0.1 } }),
    )
    .unwrap();
    let read = Prefs::read(&save);
    assert!(!read.edge_pan && read.volume.music == 0.1);
    assert_eq!(
        (read.graphics, read.volume.effects),
        (Graphics::High, Volume::default().effects)
    );
    assert_eq!(
        Prefs::read(&SaveData::in_memory()),
        Prefs::default(),
        "nothing kept: the defaults"
    );
}

#[test]
fn the_quality_goes_round_from_low_to_high_and_back() {
    let mut g = Graphics::Low;
    let seen: Vec<Graphics> = (0..4)
        .map(|_| {
            g = g.next();
            g
        })
        .collect();
    assert_eq!(
        seen,
        [
            Graphics::Medium,
            Graphics::High,
            Graphics::Low,
            Graphics::Medium
        ]
    );
}

#[test]
fn a_world_without_a_window_keeps_nothing() {
    let mut world = World::new();
    change(&mut world, |p| p.edge_pan = false);
    keep(&world);
    assert!(!get(&world).edge_pan, "changed for this run");
    assert!(world.get_resource::<Kept>().is_none());
}
