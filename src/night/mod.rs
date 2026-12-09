//! `sovereignty --night [matches]`: the nightly AI–AI run (design document, section 12,
//! "Otomatik denge testi": "her gece yapay zekâya karşı yapay zekâ 100 maç oynatılır"). Headless,
//! straight through the simulation and the computer players (nothing drawn: the balance is the
//! simulation's), it plays `matches` 1v1 matches between two computer players of different nations
//! — every ordered pair in turn, so each nation plays each other from both seats — on maps made
//! from the templates in turn (`data/maps.ron`), each its own seed, until a player wins or the time
//! runs out. Each match's record ([`MatchRecord`]: who played what, who won and how, when, and the
//! minute each player reached each age) is written to `matches.ron` in the output folder, and the
//! report on them ([`report`]) to `report.md` beside it — and with `--replays`, each match's replay
//! (`sim::replay`) to `replays/` there, to be watched with `sovereignty --replay`. The matches run on
//! several threads; each is the same whenever it is played.

use std::path::{Path, PathBuf};
use std::time::Instant;

use gizmo::prelude::*;
use serde::Serialize;

use crate::data::{Age, GameData};
use crate::sim::settings::MatchSettings;
use crate::sim::{self, MapChoice, Outcome, PlayerId, SimClock, HZ};

pub mod report;

/// The longest a match plays, minutes, unless `--minutes` says otherwise: past the design
/// document's 20–25 minute match, so a win by sovereignty or a wonder has time to come.
pub const MINUTES: u32 = 45;
/// The match size played.
const SIZE: &str = "1v1";

/// What the run is asked to play.
#[derive(Clone, Debug)]
pub struct Night {
    pub matches: u32,
    pub minutes: u32,
    pub out: PathBuf,
    /// Threads the matches are shared over.
    pub threads: usize,
    /// The computer players' difficulty, by id; the data's default if none.
    pub difficulty: Option<String>,
    /// Whether each match's replay is written beside the records.
    pub replays: bool,
}

/// One match as it went (a line of the report's sources).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MatchRecord {
    pub index: u32,
    pub template: String,
    pub seed: u64,
    pub players: Vec<PlayerRecord>,
    /// The winner's seat, and how they won; none when the time ran out.
    pub winner: Option<u8>,
    pub how: Option<String>,
    /// How long it played, minutes.
    pub minutes: f32,
}

/// One player of a match.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlayerRecord {
    pub seat: u8,
    pub nation: String,
    pub personality: String,
    /// The minute it reached each age past the first.
    pub ages: Vec<(Age, f32)>,
    /// Its sovereignty points at the end.
    pub points: f64,
    /// At the end of every [`SAMPLE_MINUTES`] minutes: the regions it held, and its points.
    pub held: Vec<u8>,
    pub points_at: Vec<u32>,
}

/// How often a player's regions and points are noted, minutes.
pub const SAMPLE_MINUTES: u64 = 5;

/// The `index`th match of a run: its nations (an ordered pair of different nations, in turn) and
/// its map (a template in turn, the index its seed).
pub fn pairing(data: &GameData, index: u32) -> Option<(String, [String; 2])> {
    let nations: Vec<&String> = data.nations.keys().collect();
    let pairs: Vec<[String; 2]> = nations
        .iter()
        .flat_map(|a| {
            nations
                .iter()
                .filter(move |b| *b != a)
                .map(move |b| [(*a).clone(), (*b).clone()])
        })
        .collect();
    let templates: Vec<&String> = data.maps.templates.keys().collect();
    if pairs.is_empty() || templates.is_empty() {
        return None;
    }
    let pair = pairs[index as usize % pairs.len()].clone();
    let template =
        templates[(index as usize / pairs.len() + index as usize) % templates.len()].clone();
    Some((template, pair))
}

/// Plays the `index`th match to its end or `minutes`, its computer players at `difficulty` (the
/// default if none), and records it: what happened, and its replay (watched from the first seat).
pub fn play(
    data: &GameData,
    index: u32,
    minutes: u32,
    difficulty: Option<&str>,
) -> Result<(MatchRecord, sim::replay::MatchReplay), String> {
    let (template, nations) =
        pairing(data, index).ok_or("the data has fewer than two nations or no map template")?;
    let seed = u64::from(index) + 1;
    let map = MapChoice::Made {
        template: template.clone(),
        size: SIZE.into(),
        seed,
    };
    let scenario = map
        .scenario(data)
        .map_err(|e| e.to_string())?
        .with_nations(&nations);
    let seats: Vec<PlayerId> = scenario.players.iter().map(|p| p.player).collect();
    let settings = MatchSettings {
        raids: false,
        computers: seats.clone(),
        difficulty: difficulty.map(str::to_string),
        ..MatchSettings::of(data)
    };
    let scenario = scenario.with_settings(settings);
    let mut world = World::new();
    sim::setup(&mut world, data.clone(), &scenario).map_err(|e| e.to_string())?;
    let hash = sim::state_hash(&world);
    crate::ai::start(&mut world, &seats, hash);
    sim::replay::record(&mut world, &scenario, seats[0]);

    let mut ages: Vec<Vec<(Age, f32)>> = vec![Vec::new(); seats.len()];
    let mut held: Vec<Vec<u8>> = vec![Vec::new(); seats.len()];
    let mut points_at: Vec<Vec<u32>> = vec![Vec::new(); seats.len()];
    let last = u64::from(minutes) * 60 * u64::from(HZ);
    let mut step = 0;
    while step < last
        && world
            .get_resource::<Outcome>()
            .is_none_or(|o| o.winner.is_none())
    {
        crate::ai::think(&mut world);
        sim::step(&mut world);
        step = world
            .get_resource::<SimClock>()
            .map_or(step + 1, |c| c.step);
        if step.is_multiple_of(u64::from(HZ)) {
            let minute = step as f32 / (60 * HZ) as f32;
            for (i, &p) in seats.iter().enumerate() {
                let now = sim::age::of(&world, p);
                if ages[i].last().map_or(Age::Tribal, |a| a.0) < now {
                    ages[i].push((now, minute));
                }
            }
            if step.is_multiple_of(SAMPLE_MINUTES * 60 * u64::from(HZ)) {
                let regions = world.get_resource::<sim::region::Regions>();
                let sovereignty = world.get_resource::<sim::sovereignty::Sovereignty>();
                for (i, &p) in seats.iter().enumerate() {
                    held[i].push(regions.as_ref().map_or(0, |r| {
                        r.list.iter().filter(|g| g.owner == Some(p)).count() as u8
                    }));
                    points_at[i].push(sovereignty.as_ref().map_or(0, |s| s.of(p).max(0.0) as u32));
                }
            }
        }
    }
    let outcome = world
        .get_resource::<Outcome>()
        .map(|o| o.clone())
        .unwrap_or_default();
    let points = world.get_resource::<sim::sovereignty::Sovereignty>();
    let personalities = world.get_resource::<crate::ai::AiPlayers>();
    let players = seats
        .iter()
        .enumerate()
        .map(|(i, &p)| PlayerRecord {
            seat: p.0,
            nation: nations[i].clone(),
            personality: personalities
                .as_ref()
                .and_then(|a| a.0.get(&p))
                .map_or_else(String::new, |a| a.personality.clone()),
            ages: ages[i].clone(),
            points: points.as_ref().map_or(0.0, |s| s.of(p)),
            held: held[i].clone(),
            points_at: points_at[i].clone(),
        })
        .collect();
    let record = MatchRecord {
        index,
        template,
        seed,
        players,
        winner: outcome.winner.map(|w| w.0),
        how: outcome.how.map(|h| format!("{h:?}")),
        minutes: step as f32 / (60 * HZ) as f32,
    };
    drop((points, personalities));
    let replay = sim::replay::finish(&mut world).ok_or("the match was not recorded")?;
    Ok((record, replay))
}

/// Plays the night's matches over its threads, writes their records, and says whether every match
/// played.
pub fn run(night: &Night) -> bool {
    let data = match GameData::load(&crate::data::default_dir()) {
        Ok(d) => d,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    if data.ai.is_none() {
        tracing::error!("no computer player can play: data/ai/ is missing");
        return false;
    }
    let began = Instant::now();
    let next = std::sync::atomic::AtomicU32::new(0);
    let records = std::sync::Mutex::new(Vec::new());
    let failed = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        for _ in 0..night.threads.max(1) {
            s.spawn(|| loop {
                let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if index >= night.matches {
                    break;
                }
                match play(&data, index, night.minutes, night.difficulty.as_deref()) {
                    Ok((r, replay)) => {
                        if night.replays {
                            keep(&night.out, &r, &replay, &failed);
                        }
                        tracing::info!(index, template = %r.template, winner = ?r.winner, how = ?r.how, minutes = r.minutes, "night match played");
                        println!("{}", line(&r));
                        records.lock().expect("a match thread panicked").push(r);
                    }
                    Err(e) => {
                        tracing::error!(index, error = %e, "night match could not be set up");
                        failed.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                }
            });
        }
    });
    let mut records = records.into_inner().expect("a match thread panicked");
    records.sort_by_key(|r| r.index);
    tracing::info!(
        matches = records.len(),
        seconds = began.elapsed().as_secs(),
        "night run over"
    );
    let summary = report::Summary::of(&records);
    match write(&night.out, &records, &summary.markdown(night.minutes)) {
        Ok(file) => {
            println!("\n{}", summary.markdown(night.minutes));
            println!(
                "sovereignty --night: {} matches in {} s → {}",
                records.len(),
                began.elapsed().as_secs(),
                file.display()
            );
            let outside = summary.outside_gate();
            if !outside.is_empty() {
                tracing::warn!(?outside, "nations outside the gate's 40–60% win rate");
            }
        }
        Err(e) => {
            tracing::error!(out = %night.out.display(), error = %e, "night records could not be written");
            return false;
        }
    }
    !failed.into_inner()
}

/// Writes `replay`, match `r`'s, to `replays/` in `out`; a replay that cannot be written fails the run.
fn keep(
    out: &Path,
    r: &MatchRecord,
    replay: &sim::replay::MatchReplay,
    failed: &std::sync::atomic::AtomicBool,
) {
    let dir = out.join("replays");
    let path = dir.join(format!("{:03}-{}.ron", r.index, r.template));
    let written = sim::replay::to_text(replay)
        .map_err(|e| e.to_string())
        .and_then(|text| {
            std::fs::create_dir_all(&dir)
                .and_then(|()| std::fs::write(&path, text))
                .map_err(|e| e.to_string())
        });
    if let Err(error) = written {
        tracing::error!(path = %path.display(), %error, "the night match's replay could not be written");
        failed.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// One match, as a line on the console.
fn line(r: &MatchRecord) -> String {
    let who = |p: &PlayerRecord| {
        format!(
            "{} ({}, {})",
            p.nation,
            p.personality,
            p.ages
                .last()
                .map_or("Tribal".into(), |a| format!("{:?}", a.0))
        )
    };
    let players: Vec<String> = r.players.iter().map(who).collect();
    let end = match (r.winner, &r.how) {
        (Some(w), Some(how)) => format!("seat {w} by {how}"),
        _ => "no winner".into(),
    };
    format!(
        "match {:3} {:8} seed {:3}: {} — {end} at {:.1} min",
        r.index,
        r.template,
        r.seed,
        players.join(" vs "),
        r.minutes
    )
}

/// Writes `records` to `matches.ron` in `out`, and `report` to `report.md`; says the report's file.
fn write(out: &Path, records: &[MatchRecord], report: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(out)?;
    let text = ron::ser::to_string_pretty(records, ron::ser::PrettyConfig::default())
        .map_err(std::io::Error::other)?;
    std::fs::write(out.join("matches.ron"), text)?;
    let file = out.join("report.md");
    std::fs::write(&file, report)?;
    Ok(file)
}

#[cfg(test)]
mod tests;
