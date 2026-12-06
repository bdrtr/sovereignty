//! The match's settings (design document, section 8, "Maç ayarları"): the sovereignty target or
//! none, whether a standing wonder wins, the age every player starts in and the population cap.
//! Chosen before the match, part of its [`Scenario`](super::Scenario), and fixed from then on: a
//! resource the simulation reads, hashed into the state.
//!
//! The target and the cap are written over the data's rules at the start, and again over every
//! data file reloaded while the match runs, so the rest of the simulation reads them where it
//! always has. Whether sovereignty and a wonder win, `sim::victory` asks here.

use crate::data::{Age, GameData};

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
}

/// Why a match cannot be played with these settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsError {
    /// A target or a cap of 0.
    Zero,
    /// An age the data has no definition of (beyond the first).
    NoSuchAge(Age),
}

impl std::fmt::Display for SettingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SettingsError::Zero => write!(f, "a match's sovereignty target and population cap must be above 0"),
            SettingsError::NoSuchAge(age) => write!(f, "a match cannot start in the {age:?} age: ages.ron has no such age"),
        }
    }
}

impl MatchSettings {
    /// The rules' own: their target, a wonder wins, the first age, their cap.
    pub fn of(data: &GameData) -> Self {
        Self { target: Some(data.rules.sovereignty.target), wonder_victory: true, start_age: Age::Tribal, pop_cap: data.rules.pop_cap }
    }

    /// Whether `data` can play a match with these settings.
    pub fn check(&self, data: &GameData) -> Result<(), SettingsError> {
        if self.target == Some(0) || self.pop_cap == 0 {
            return Err(SettingsError::Zero);
        }
        if self.start_age != Age::Tribal && !data.ages.values().any(|a| a.age == self.start_age) {
            return Err(SettingsError::NoSuchAge(self.start_age));
        }
        Ok(())
    }

    /// Writes the target (when there is one) and the cap over `data`'s rules.
    pub fn apply(&self, data: &mut GameData) {
        if let Some(target) = self.target {
            data.rules.sovereignty.target = target;
        }
        data.rules.pop_cap = self.pop_cap;
    }

    /// The ages a match can start in with `data`: the first, then each in `ages.ron`.
    pub fn ages(data: &GameData) -> Vec<Age> {
        std::iter::once(Age::Tribal).chain(data.ages.values().map(|a| a.age)).collect()
    }
}
