//! The match's settings (design document, section 8, "Maç ayarları"): the sovereignty target or
//! none, whether a standing wonder wins, the age every player starts in, the population cap, and
//! which players the computer plays and at what difficulty.
//! Chosen before the match, part of its [`Scenario`](super::Scenario), and fixed from then on: a
//! resource the simulation reads, hashed into the state.
//!
//! The target and the cap are written over the data's rules at the start, and again over every
//! data file reloaded while the match runs, so the rest of the simulation reads them where it
//! always has; so are the scripted raids, taken out when they are off. Whether sovereignty and a
//! wonder win, `sim::victory` asks here. A difficulty's gathering factor is given its computer
//! players at the start, as a technology's would be (`sim::setup`); its reaction, `ai` reads.

use super::PlayerId;
use crate::data::{Age, Difficulty, GameData};

/// One match's settings (a resource).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MatchSettings {
    /// The sovereignty points that win; `None`: reaching none wins (and no one is warned near it).
    pub target: Option<u32>,
    /// Whether a finished wonder standing the rules' time wins.
    pub wonder_victory: bool,
    /// The age every player starts in, with what reaching it gives their nation.
    pub start_age: Age,
    /// The population no player may pass.
    pub pop_cap: u32,
    /// Whether phase 1's scripted raids (the rules' waves) come: not where computer players play
    /// the opponents.
    pub raids: bool,
    /// The players the computer plays (`ai`), at `difficulty` (an id in `data/difficulty.ron`;
    /// `None`: its default).
    pub computers: Vec<PlayerId>,
    pub difficulty: Option<String>,
}

/// Why a match cannot be played with these settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsError {
    /// A target or a cap of 0.
    Zero,
    /// An age the data has no definition of (beyond the first).
    NoSuchAge(Age),
    /// Computer players at a difficulty the data has no level of.
    NoSuchDifficulty(String),
}

impl std::fmt::Display for SettingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SettingsError::Zero => write!(f, "a match's sovereignty target and population cap must be above 0"),
            SettingsError::NoSuchAge(age) => write!(f, "a match cannot start in the {age:?} age: ages.ron has no such age"),
            SettingsError::NoSuchDifficulty(id) => write!(f, "computer players cannot play at \"{id}\": difficulty.ron has no such level"),
        }
    }
}

impl MatchSettings {
    /// The rules' own: their target, a wonder wins, the first age, their cap, their raids; no
    /// computer players.
    pub fn of(data: &GameData) -> Self {
        Self { target: Some(data.rules.sovereignty.target), wonder_victory: true, start_age: Age::Tribal, pop_cap: data.rules.pop_cap, raids: true, computers: Vec::new(), difficulty: None }
    }

    /// The level the computer players play at, in `data`.
    pub fn level<'a>(&self, data: &'a GameData) -> Option<&'a Difficulty> {
        data.difficulty.level(self.difficulty.as_deref())
    }

    /// Whether `data` can play a match with these settings.
    pub fn check(&self, data: &GameData) -> Result<(), SettingsError> {
        if self.target == Some(0) || self.pop_cap == 0 {
            return Err(SettingsError::Zero);
        }
        if self.start_age != Age::Tribal && !data.ages.values().any(|a| a.age == self.start_age) {
            return Err(SettingsError::NoSuchAge(self.start_age));
        }
        if !self.computers.is_empty() && self.level(data).is_none() {
            return Err(SettingsError::NoSuchDifficulty(self.difficulty.clone().unwrap_or_else(|| data.difficulty.default.clone())));
        }
        Ok(())
    }

    /// Writes the target (when there is one) and the cap over `data`'s rules, and takes the raids
    /// out when they are off.
    pub fn apply(&self, data: &mut GameData) {
        if let Some(target) = self.target {
            data.rules.sovereignty.target = target;
        }
        data.rules.pop_cap = self.pop_cap;
        if !self.raids {
            data.rules.waves.clear();
        }
    }

    /// The ages a match can start in with `data`: the first, then each in `ages.ron`.
    pub fn ages(data: &GameData) -> Vec<Age> {
        std::iter::once(Age::Tribal).chain(data.ages.values().map(|a| a.age)).collect()
    }
}
