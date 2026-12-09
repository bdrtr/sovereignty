//! A nation's opening (section 12, "Açılışlar"): the first minutes played by the build order in
//! `data/ai/openings/<nation>.ron` rather than planned. Its steps are taken one after another:
//! the one in hand becomes the plan layer's steps ([`Act`]), and the next comes once it is done — a villager count reached, a split set, a building
//! going up, units trained, a technology or the next age under way. While an opening runs, the
//! villagers are split as its last `Work` step says.
//!
//! It ends when its steps are done or its time is up, and the plan layer takes over; while the
//! strategy layer chooses defence, the plan layer plays and the opening waits.

use std::collections::BTreeMap;

use super::own::Own;
use super::plan::Act;
use crate::data::ai::Shares;
use crate::data::{Age, Opening, OpeningStep};
use crate::sim::{Job, HZ};

/// An opening being played.
#[derive(Clone, Debug)]
pub struct Run {
    steps: Vec<OpeningStep>,
    /// The step it ends at, at the latest.
    until: u64,
    /// The step in hand.
    at: usize,
    /// How many buildings of each kind it had when the opening began.
    had: BTreeMap<String, usize>,
    /// The age it began in.
    began_in: Age,
}

/// How far into the ages `age` is.
fn ages_in(age: Age) -> usize {
    [
        Age::Tribal,
        Age::Kingdom,
        Age::Empire,
        Age::Sovereignty,
        Age::Industrial,
    ]
    .iter()
    .position(|a| *a == age)
    .unwrap_or(0)
}

impl Run {
    /// `opening` begun now, at `step`, from what `own`'s player has.
    pub fn new(opening: &Opening, own: &Own, step: u64) -> Self {
        let mut had = BTreeMap::new();
        for b in &own.buildings {
            *had.entry(b.kind.clone()).or_default() += 1;
        }
        Self {
            steps: opening.steps.clone(),
            until: step + (opening.until * HZ as f32).round() as u64,
            at: 0,
            had,
            began_in: own.age,
        }
    }

    /// How many of the steps up to the one in hand are `this`: the count a building or an age is
    /// wanted up to.
    fn so_far(&self, this: &OpeningStep) -> usize {
        self.steps[..=self.at].iter().filter(|s| *s == this).count()
    }

    /// Whether the step in hand is done.
    fn done(&self, own: &Own, researched: &dyn Fn(&str) -> bool) -> bool {
        let step = &self.steps[self.at];
        match step {
            OpeningStep::Villagers(n) => own.villagers.len() >= *n as usize,
            OpeningStep::Work { .. } => true,
            OpeningStep::Build(kind) => {
                own.buildings.iter().filter(|b| &b.kind == kind).count()
                    >= self.had.get(kind).copied().unwrap_or(0) + self.so_far(step)
            }
            OpeningStep::Train { unit, count } => {
                own.units.get(unit).copied().unwrap_or(0) + own.queued(&Job::Unit(unit.clone()))
                    >= *count as usize
            }
            OpeningStep::Research(tech) => {
                researched(tech) || own.queued(&Job::Tech(tech.clone())) > 0
            }
            OpeningStep::Advance => {
                ages_in(own.age) - ages_in(self.began_in) + usize::from(own.advancing())
                    >= self.so_far(step)
            }
        }
    }

    /// Moves past the steps done; `true` once the opening is over, its steps done or its time up —
    /// but for an advance in hand, which it sees through (every opening reaches for the next age).
    pub fn go_on(&mut self, own: &Own, researched: &dyn Fn(&str) -> bool, step: u64) -> bool {
        while self.at < self.steps.len() && self.done(own, researched) {
            tracing::debug!(step, player = own.player.0, done = ?self.steps[self.at], "computer player's opening step done");
            self.at += 1;
        }
        let advancing = matches!(self.steps.get(self.at), Some(OpeningStep::Advance));
        self.at >= self.steps.len() || (step >= self.until && !advancing)
    }

    /// What the step in hand asks for now, if anything (a villager count or a split asks nothing:
    /// villagers are trained all along).
    pub fn acts(&self) -> Vec<Act> {
        let now = match self.steps.get(self.at) {
            Some(OpeningStep::Build(kind)) => Some(Act::Build(kind.clone())),
            Some(OpeningStep::Train { unit, count }) => Some(Act::Train {
                unit: unit.clone(),
                count: *count,
            }),
            Some(OpeningStep::Research(tech)) => Some(Act::Research(tech.clone())),
            Some(OpeningStep::Advance) => Some(Act::Advance),
            _ => None,
        };
        now.into_iter().collect()
    }

    /// The split its last `Work` step so far sets, as shares; `None` before the first.
    pub fn work(&self) -> Option<Shares> {
        self.steps[..self.at.min(self.steps.len())]
            .iter()
            .rev()
            .find_map(|s| match *s {
                OpeningStep::Work { food, wood, gold } => {
                    let all = (food + wood + gold).max(1) as f32;
                    Some(Shares {
                        food: food as f32 / all,
                        wood: wood as f32 / all,
                        gold: gold as f32 / all,
                    })
                }
                _ => None,
            })
    }

    /// The step in hand, if any is left.
    pub fn in_hand(&self) -> Option<&OpeningStep> {
        self.steps.get(self.at)
    }
}
