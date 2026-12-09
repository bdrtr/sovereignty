//! The night run's pairings and its matches' records.

use std::collections::BTreeMap;

use super::*;

fn data() -> GameData {
    GameData::load(&crate::data::default_dir()).expect("repository data loads")
}

#[test]
fn every_ordered_pair_of_different_nations_plays_once_a_round_on_each_template_in_turn() {
    let data = data();
    let n = data.nations.len() as u32;
    let round = n * (n - 1);
    let rounds = data.maps.templates.len() as u32;
    let mut pairs = BTreeMap::new();
    let mut templates = BTreeMap::<String, u32>::new();
    for i in 0..round * rounds {
        let (template, [a, b]) = pairing(&data, i).unwrap();
        assert_ne!(a, b, "match {i}: no mirror match");
        *pairs.entry((a, b)).or_insert(0) += 1;
        *templates.entry(template).or_default() += 1;
    }
    assert_eq!(pairs.len() as u32, round);
    assert!(
        pairs.values().all(|c| *c == rounds),
        "each pair from both seats, as often: {pairs:?}"
    );
    assert_eq!(templates.len(), data.maps.templates.len());
    assert!(
        templates.values().all(|c| *c == round),
        "each template as often: {templates:?}"
    );
    // A pair meets on a different template each round.
    let first = |i: u32| pairing(&data, i).unwrap().0;
    assert_ne!(
        first(0),
        first(round),
        "the first pair's next match is on another map"
    );
}

#[test]
fn a_night_match_records_its_players_and_plays_the_same_twice() {
    let data = data();
    let (record, replay) = play(&data, 0, 2, None).unwrap();
    let (template, nations) = pairing(&data, 0).unwrap();
    assert_eq!(
        (record.template.as_str(), record.index, record.seed),
        (template.as_str(), 0, 1)
    );
    assert_eq!(
        record
            .players
            .iter()
            .map(|p| p.nation.clone())
            .collect::<Vec<_>>(),
        nations.to_vec()
    );
    assert!(
        record.players.iter().all(|p| !p.personality.is_empty()),
        "both computer players"
    );
    assert_eq!(
        (record.winner, record.minutes),
        (None, 2.0),
        "no one wins in two minutes"
    );
    assert_eq!(
        play(&data, 0, 2, None).unwrap(),
        (record, replay),
        "the same match twice"
    );
}

#[test]
fn a_night_match_watched_again_without_its_computer_players_plays_the_same() {
    let data = data();
    let (_, replay) = play(&data, 3, 2, None).unwrap();
    assert!(
        replay
            .commands
            .iter()
            .any(|c| c.command.player == sim::PlayerId(1)),
        "the second computer player's orders are kept too"
    );
    let mut world = World::new();
    sim::replay::watch(&mut world, data, replay).unwrap();
    while sim::replay::steps_left(&world).is_some_and(|left| left > 0) {
        sim::step(&mut world);
    }
    assert_eq!(
        world
            .get_resource::<sim::replay::Watching>()
            .unwrap()
            .diverged(),
        None
    );
}

fn record(
    index: u32,
    template: &str,
    nations: [&str; 2],
    winner: Option<u8>,
    minutes: f32,
    kingdom: [Option<f32>; 2],
) -> MatchRecord {
    MatchRecord {
        index,
        template: template.into(),
        seed: u64::from(index) + 1,
        players: (0..2)
            .map(|i| PlayerRecord {
                seat: i as u8,
                nation: nations[i].into(),
                personality: "raider".into(),
                ages: kingdom[i]
                    .map(|m| vec![(Age::Kingdom, m)])
                    .unwrap_or_default(),
                points: 0.0,
                held: Vec::new(),
                points_at: Vec::new(),
            })
            .collect(),
        winner,
        how: winner.map(|_| "Sovereignty".into()),
        minutes,
    }
}

#[test]
fn the_report_counts_wins_by_nation_seat_and_map_a_draw_half_to_each_and_the_mean_age_minutes() {
    let records = [
        record(
            0,
            "plateau",
            ["mongol", "england"],
            Some(0),
            30.0,
            [Some(7.0), Some(9.0)],
        ),
        record(
            1,
            "coast",
            ["england", "mongol"],
            Some(1),
            20.0,
            [Some(8.0), Some(6.0)],
        ),
        record(
            2,
            "plateau",
            ["mongol", "england"],
            None,
            45.0,
            [None, Some(10.0)],
        ),
    ];
    let s = report::Summary::of(&records);
    assert_eq!((s.matches, s.undecided, s.how["Sovereignty"]), (3, 1, 2));
    assert!((s.mean_minutes - 95.0 / 3.0).abs() < 1e-4 && (s.mean_decided - 25.0).abs() < 1e-4);
    assert_eq!(
        (s.nations["mongol"].played, s.nations["mongol"].wins),
        (3, 2.5),
        "two wins and half a draw"
    );
    assert!((s.nations["england"].rate() - 0.5 / 3.0).abs() < 1e-6);
    assert_eq!((s.seats[&0].wins, s.seats[&1].wins), (1.5, 1.5));
    assert_eq!(s.templates["plateau"]["mongol"].wins, 1.5);
    assert_eq!(
        s.ages["mongol"][&Age::Kingdom],
        (2, 6.5),
        "two of its three players, at 7 and 6"
    );
    assert_eq!(s.ages["england"][&Age::Kingdom], (3, 9.0));
    assert_eq!(s.outside_gate(), ["england", "mongol"]);
    let md = s.markdown(45);
    assert!(
        md.contains("| mongol | 3 | 2.5 | 83% | outside the gate |"),
        "{md}"
    );
    assert!(md.contains("| england | 9.0 (3/3) |"), "{md}");
}
