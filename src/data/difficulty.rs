//! The computer opponents' difficulty levels (`data/difficulty.ron`, design document section 12,
//! "Zorluk seviyeleri"): how soon a computer player answers what it sees, how fast its workers
//! gather, and how it makes war. Both layers read it — `ai` its reaction and behaviour, `sim` its
//! gathering (a factor the player is told of) — so it lies beside the match rules, not under `ai/`.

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
    /// Seconds from the start it holds off: no war, no raid, no region a rival holds.
    pub holds_off: f32,
    /// Whether it answers the rivals' soldiers with their counters; else its army is a mix, the
    /// soldier it has fewest of trained next.
    pub counters: bool,
    /// Whether it raids the rivals' logistics.
    pub raids: bool,
    /// Whether its raiders hunt the rivals' villagers too, those seen away from a town center.
    pub hunts: bool,
    /// On how many fronts at most it goes to war at once.
    pub fronts: u32,
}

impl Difficulties {
    /// What is wrong with the levels, if anything.
    pub fn problem(&self) -> Option<String> {
        if !self.levels.contains_key(&self.default) {
            return Some(format!(
                "the default level \"{}\" is not among the levels",
                self.default
            ));
        }
        if let Some((id, _)) = self.levels.iter().find(|(_, l)| {
            l.reaction <= 0.0 || l.gather <= 0.0 || l.holds_off < 0.0 || l.fronts == 0
        }) {
            return Some(format!("level \"{id}\": reaction and gather above zero, holds_off not below, a front at least"));
        }
        None
    }

    /// The level `id`, or the default.
    pub fn level(&self, id: Option<&str>) -> Option<&Difficulty> {
        self.levels.get(id.unwrap_or(&self.default))
    }

    /// The levels by id, the slowest to react first: easiest to hardest.
    pub fn in_order(&self) -> Vec<(&String, &Difficulty)> {
        let mut levels: Vec<_> = self.levels.iter().collect();
        levels.sort_by(|a, b| b.1.reaction.total_cmp(&a.1.reaction).then(a.0.cmp(b.0)));
        levels
    }
}
