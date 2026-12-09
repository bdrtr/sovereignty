//! A match kept as its commands, and played again (design document, section 13: "Komut kaydı ve
//! tekrar (replay) API'si — hata ayıklama, izleme, denge analizi").
//!
//! The simulation changes only through commands at fixed steps, so a match is its start and its
//! commands: a [`MatchReplay`] (`gizmo::core::replay`) is the [`Header`] — the scenario with its
//! settings, who watched it, the game's version and the balance data's [`fingerprint`] — every
//! command ([`Order`]) with the step it was applied at, and [`state_hash`](super::state_hash) every
//! [`CHECK_EVERY`] steps.
//!
//! - **Recording** ([`record`], a [`Recording`] resource): each step's applied commands and its
//!   checkpoints, taken by [`step`](super::step) itself, so every match recorded is recorded the
//!   same way, whoever plays it. A data file reloaded mid-match changes the simulation outside
//!   the commands: the recording is given up ([`abandon`]).
//! - **Watching** ([`watch`], a [`Watching`] resource): the match set up from the header; before
//!   each step the replay's commands for it go into the queue, which takes no other while it
//!   plays; after it, the checkpoint is compared. A replay that plays differently (another
//!   version, other balance values) stops where it does, and says so — it would be another match.
//!
//! How fast a replay is watched is the app's clock, not the simulation's.

use gizmo::core::replay::{Divergence, Playback, Recorder, Replay, ReplayError};
use gizmo::prelude::*;
use serde::{Deserialize, Serialize};

use super::command::{Command, CommandKind, CommandQueue};
use super::scenario::{Scenario, SetupError};
use super::{PlayerId, SimClock, HZ};
use crate::data::GameData;

/// A checkpoint every five seconds of match.
pub const CHECK_EVERY: u64 = 5 * HZ as u64;

/// What a replay starts from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Header {
    /// The game's version that recorded it.
    pub game: String,
    /// The balance data's [`fingerprint`], the match's settings applied.
    pub data: u64,
    /// The map, the players and the settings.
    pub scenario: Scenario,
    /// Whose match it was: the replay is watched as they saw it.
    pub viewer: PlayerId,
}

/// A command as a replay keeps it: who gave it and what it does (its step is the replay's).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Order {
    pub player: PlayerId,
    pub kind: CommandKind,
}

/// A recorded match.
pub type MatchReplay = Replay<Header, Order>;

/// The match being recorded (a resource).
pub struct Recording(Recorder<Header, Order>);

/// The replay being watched (a resource).
pub struct Watching {
    playback: Playback<Header, Order>,
    diverged: Option<Divergence>,
}

impl Watching {
    /// The step the recorded match ended at.
    pub fn last_step(&self) -> u64 {
        self.playback.replay().last_step
    }

    /// Where it played differently from the recording, if it did: it stopped there.
    pub fn diverged(&self) -> Option<Divergence> {
        self.diverged
    }

    /// Whose match it was.
    pub fn viewer(&self) -> PlayerId {
        self.playback.header().viewer
    }
}

/// A fingerprint of the balance values: FNV-1a over their every field, in order.
pub fn fingerprint(data: &GameData) -> u64 {
    use std::hash::Hasher;
    let mut h = super::Fnv1a::default();
    h.write(format!("{data:?}").as_bytes());
    h.finish()
}

/// Starts recording the match just set up in `world` from `scenario`, watched by `viewer`.
pub fn record(world: &mut World, scenario: &Scenario, viewer: PlayerId) {
    let data = world
        .get_resource::<GameData>()
        .map_or(0, |d| fingerprint(&d));
    let header = Header {
        game: env!("CARGO_PKG_VERSION").to_string(),
        data,
        scenario: scenario.clone(),
        viewer,
    };
    world.insert_resource(Recording(Recorder::new(header, CHECK_EVERY)));
}

/// Gives the recording up: the simulation was changed outside its commands (`why`).
pub fn abandon(world: &mut World, why: &str) {
    if world.remove_resource::<Recording>().is_some() {
        let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
        tracing::warn!(step, why, "this match's replay is not kept");
    }
}

/// The recording so far, the recording itself left to go on.
pub fn recorded(world: &World) -> Option<MatchReplay> {
    world
        .get_resource::<Recording>()
        .map(|r| r.0.replay().clone())
}

/// The recording, ended.
pub fn finish(world: &mut World) -> Option<MatchReplay> {
    world.remove_resource::<Recording>().map(|r| r.0.finish())
}

/// Why a replay cannot be watched.
#[derive(Debug)]
pub enum WatchError {
    /// Its scenario does not fit this data.
    Setup(SetupError),
}

impl std::fmt::Display for WatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WatchError::Setup(e) => write!(f, "the replay's match cannot be set up: {e}"),
        }
    }
}

impl std::error::Error for WatchError {}

/// Sets up `replay`'s match in `world` on `data`, to be watched: the queue takes only the
/// replay's commands from now on. Another version or other balance values are said, and played:
/// the checkpoints tell whether it is still the same match.
pub fn watch(world: &mut World, data: GameData, replay: MatchReplay) -> Result<(), WatchError> {
    super::setup(world, data, &replay.header.scenario).map_err(WatchError::Setup)?;
    let game = env!("CARGO_PKG_VERSION");
    if replay.header.game != game {
        tracing::warn!(recorded = %replay.header.game, playing = game, "the replay was recorded by another version: it may play differently");
    }
    let data = world
        .get_resource::<GameData>()
        .map_or(0, |d| fingerprint(&d));
    if replay.header.data != data {
        tracing::warn!(
            recorded = replay.header.data,
            playing = data,
            "the replay was recorded on other balance values: it may play differently"
        );
    }
    tracing::info!(
        steps = replay.last_step,
        commands = replay.commands.len(),
        checkpoints = replay.checkpoints.len(),
        "replay set up"
    );
    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        queue.replaying = true;
    }
    world.insert_resource(Watching {
        playback: gizmo::core::replay::Playback::new(replay),
        diverged: None,
    });
    Ok(())
}

/// How many steps the replay being watched has left to play: `None` when none is watched, 0 when
/// it is over or went another way.
pub fn steps_left(world: &World) -> Option<u64> {
    let watching = world.get_resource::<Watching>()?;
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    Some(if watching.diverged.is_some() {
        0
    } else {
        watching.last_step().saturating_sub(step)
    })
}

/// Before step `step`: the replay's commands for it into the queue.
pub(super) fn before_step(world: &mut World, step: u64) {
    let Some(mut watching) = world.remove_resource::<Watching>() else {
        return;
    };
    if watching.diverged.is_none() {
        if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
            for c in watching.playback.due(step) {
                queue.push_replayed(Command {
                    player: c.command.player,
                    step: c.step,
                    kind: c.command.kind.clone(),
                });
            }
        }
    }
    world.insert_resource(watching);
}

/// After a step that applied `applied`: recorded, or compared with the recording.
pub(super) fn after_step(world: &mut World, applied: &[Command]) {
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    if let Some(mut recording) = world.remove_resource::<Recording>() {
        let mut kept = applied.iter().try_for_each(|c| {
            recording.0.record(
                c.step,
                Order {
                    player: c.player,
                    kind: c.kind.clone(),
                },
            )
        });
        if kept.is_ok() {
            kept = recording.0.stepped(step, || super::state_hash(world));
        }
        match kept {
            Ok(()) => world.insert_resource(recording),
            // Steps that go back: never, as the clock only counts up; said if so.
            Err(e) => tracing::error!(step, %e, "the match's recording was refused a step"),
        }
    }
    if let Some(mut watching) = world.remove_resource::<Watching>() {
        if watching.diverged.is_none() {
            if let Err(wrong) = watching.playback.check(step, || super::state_hash(world)) {
                tracing::warn!(
                    step = wrong.step,
                    recorded = wrong.recorded,
                    found = wrong.found,
                    "the replay plays differently from here on: it stops"
                );
                watching.diverged = Some(wrong);
            }
        }
        world.insert_resource(watching);
    }
}

/// `replay` as text.
pub fn to_text(replay: &MatchReplay) -> Result<String, ReplayError> {
    replay.to_ron()
}

/// A replay read from text.
pub fn from_text(text: &str) -> Result<MatchReplay, ReplayError> {
    Replay::from_ron(text)
}
