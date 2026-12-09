//! The strategy layer (design document, section 12, "Strateji puanları"): the six priorities scored
//! from what the player knows, with `gizmo::ai`'s utility actions — each priority an action whose
//! considerations are the rules' curves over the [`Perception`]'s inputs, its base score the
//! personality's lean — and the highest pursued.
//!
//! What cannot be pursued is ruled out before the scoring: an age when there is none to go to, a
//! wonder outside the wonder's age, with one already raised or without wonder victory, regions
//! when every neutral one is already held. The priority already pursued gains the rules' `sticky`,
//! so two scored nearly alike do not take turns; between equal scores the earlier in
//! [`Priority::ALL`] wins, so one perception gives one choice.

use std::collections::BTreeMap;
use std::sync::Arc;

use gizmo::ai::{LinearCurve, LogisticCurve, UtilityAction, UtilityConsideration, UtilityCurve};

use super::perception::Perception;
use crate::data::ai::{Curve, Priority};
use crate::data::StrategyRules;

/// One weighing: what is pursued, and what each priority scored (before the stickiness).
#[derive(Clone, Debug, PartialEq)]
pub struct Weighing {
    pub chosen: Priority,
    pub scores: BTreeMap<Priority, f32>,
}

fn curve(c: Curve) -> Box<dyn UtilityCurve> {
    match c {
        Curve::Linear { m, b } => Box::new(LinearCurve::new(m, b)),
        Curve::Logistic { k, c } => Box::new(LogisticCurve::new(k, c)),
    }
}

/// `priority` as a utility action under `personality`'s lean, from the rules.
fn action(
    rules: &StrategyRules,
    personality: &str,
    priority: Priority,
) -> UtilityAction<Perception> {
    let lean = rules
        .personalities
        .get(personality)
        .and_then(|p| p.lean.get(&priority))
        .copied()
        .unwrap_or(1.0);
    rules.priorities.get(&priority).into_iter().flatten().fold(
        UtilityAction::new(&format!("{priority:?}"), lean),
        |action, c| {
            let input = c.input;
            action.add_consideration(UtilityConsideration::new(
                Arc::new(move |p: &Perception| p.get(input)),
                curve(c.curve),
                c.weight,
            ))
        },
    )
}

/// Whether `priority` can be pursued at all on what is known.
fn possible(priority: Priority, perception: &Perception) -> bool {
    match priority {
        Priority::Age => perception.next_age,
        Priority::Wonder => perception.wonder_open,
        Priority::Regions => perception.region_open,
        Priority::Economy | Priority::Army | Priority::Defence => true,
    }
}

/// Scores the six priorities on `perception` under `personality`, and picks one; `current` is the
/// one pursued until now. With every score 0 it keeps `current` (the economy, at first).
pub fn weigh(
    perception: &Perception,
    rules: &StrategyRules,
    personality: &str,
    current: Option<Priority>,
) -> Weighing {
    let scores: BTreeMap<Priority, f32> = Priority::ALL
        .iter()
        .map(|&p| {
            (
                p,
                if possible(p, perception) {
                    action(rules, personality, p).evaluate(perception)
                } else {
                    0.0
                },
            )
        })
        .collect();
    let mut chosen = None;
    let mut best = 0.0;
    for p in Priority::ALL {
        let score = scores[&p]
            + if Some(p) == current && scores[&p] > 0.0 {
                rules.sticky
            } else {
                0.0
            };
        if score > best {
            best = score;
            chosen = Some(p);
        }
    }
    Weighing {
        chosen: chosen.or(current).unwrap_or(Priority::Economy),
        scores,
    }
}
