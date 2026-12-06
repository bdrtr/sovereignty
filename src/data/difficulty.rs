//! The computer opponents' difficulty levels (`data/difficulty.ron`, design document section 12,
//! "Zorluk seviyeleri"): how soon a computer player answers what it sees and how fast its workers
//! gather. Both layers read it — `ai` its reaction, `sim` its gathering (a factor the player is
//! told of) — so it lies beside the match rules, not under `ai/`.

use std::collections::BTreeMap;

use serde::Deserialize;

/// Every difficulty level (`data/difficulty.ron`).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Difficulties {
    /// The level a match's computer players play at unless another is chosen.
    pub default: String,
    /// By id (`medium`).
    pub levels: BTreeMap<String, Difficulty>,
}

/// One difficulty level (a row of section 12's table).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Difficulty {
    pub name: String,
    /// Its reaction time, seconds: how often it weighs what it knows and gives its orders, so a
    /// change is answered no later than this.
    pub reaction: f32,
    /// What its workers' gathering is multiplied by; above 1 an advantage the player is told of.
    pub gather: f32,
}

impl Difficulties {
    /// What is wrong with the levels, if anything.
    pub fn problem(&self) -> Option<String> {
        if !self.levels.contains_key(&self.default) {
            return Some(format!("the default level \"{}\" is not among the levels", self.default));
        }
        if let Some((id, _)) = self.levels.iter().find(|(_, l)| l.reaction <= 0.0 || l.gather <= 0.0) {
            return Some(format!("level \"{id}\": reaction and gather are above zero"));
        }
        None
    }

    /// The level `id`, or the default.
    pub fn level(&self, id: Option<&str>) -> Option<&Difficulty> {
        self.levels.get(id.unwrap_or(&self.default))
    }
}
