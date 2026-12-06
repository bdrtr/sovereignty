//! The computer opponent's rules (`data/ai/strategy.ron`, design document section 12, "Yapay zekâ
//! rakip"): how often it weighs its priorities, what it counts, how each of the six priorities is
//! scored from what it knows, and how a personality leans. `ai` reads them; the simulation never
//! does.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::Age;

/// The six things the strategy layer weighs once a second (section 12, "Strateji puanları"): the
/// one scored highest is what the player pursues until the next weighing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Priority {
    Economy,
    Army,
    Regions,
    Defence,
    Age,
    Wonder,
}

impl Priority {
    pub const ALL: [Priority; 6] = [Priority::Economy, Priority::Army, Priority::Regions, Priority::Defence, Priority::Age, Priority::Wonder];
}

/// What the player knows, each as a share from 0 to 1 (`ai::perception` says how each is
/// measured).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Input {
    /// How far its villagers are below the age's target: 1 with none, 0 at the target.
    VillagerShortfall,
    /// The share of its villagers standing idle.
    IdleVillagers,
    /// The share of food, wood and gold of which its base holds less than [`AiRules::low_stock`].
    Depleted,
    /// The rivals' army it has seen, against its own: 1 all theirs, 0 all its own, ½ even or none.
    EnemyArmy,
    /// Its own army against the rivals' it has seen: 1 − [`Input::EnemyArmy`].
    OwnArmy,
    /// The time since it last went to war, against [`AiRules::attack_rest`].
    SinceAttack,
    /// The share of the neutral regions no one holds or a rival holds.
    OpenRegions,
    /// How far its sovereignty points are behind the best rival's, against the match's target:
    /// ½ even, 1 a tenth of the target or more behind.
    PointsBehind,
    /// The rivals' soldiers it sees in its base, against its own army there and then.
    Threat,
    /// Its villagers and buildings lost within [`AiRules::loss_window`], against
    /// [`AiRules::loss_scale`].
    Losses,
    /// How much of the next age's price it holds (the least covered resource).
    AgeAffordable,
    /// 1 when the next age's buildings and technology are in place, else ½.
    AgeReady,
    /// 1 when a rival is in a later age, else 0.
    RivalAhead,
    /// How much of the wonder's price it holds (the least covered resource).
    WonderAffordable,
    /// 1 − [`Input::Threat`].
    BaseSafe,
}

/// How an input becomes a score, both 0 to 1 (`gizmo::ai`'s curves).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum Curve {
    /// `m x + b`, clamped.
    Linear { m: f32, b: f32 },
    /// An S rising through ½ at `c`, steeper with `k` (falling with a negative `k`).
    Logistic { k: f32, c: f32 },
}

/// One input of a priority's score: its curve, and how much it counts (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consideration {
    pub input: Input,
    pub curve: Curve,
    pub weight: f32,
}

/// The whole of `data/ai/strategy.ron`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiRules {
    /// How often the strategy layer weighs its priorities, seconds.
    pub think_every: f32,
    /// The unit tag that makes a villager.
    pub villager: String,
    /// The villagers wanted in each age (section 12: 20, 35, 50, 50).
    pub villagers: BTreeMap<Age, u32>,
    /// How far about a town center of its own the base reaches, metres.
    pub base_radius: f32,
    /// Below this much of a resource left in its base's nodes, whole units, the resource runs out.
    pub low_stock: u32,
    /// How long a rival's unit seen is remembered once out of sight, seconds.
    pub memory: f32,
    /// How far back its losses are counted, seconds; and how many count as the most.
    pub loss_window: f32,
    pub loss_scale: u32,
    /// How far behind the best rival's sovereignty points count as the most, a share of the
    /// match's target.
    pub points_span: f32,
    /// The time after going to war by which it is fully rested, seconds.
    pub attack_rest: f32,
    /// What the priority it already pursues gains in the weighing, so it does not flip between
    /// two scored nearly alike.
    pub sticky: f32,
    /// How each priority is scored: its considerations' scores multiplied (one at 0 rules it out).
    pub priorities: BTreeMap<Priority, Vec<Consideration>>,
    /// How each personality leans (section 12, "Kişilikler"), by id: what each priority's score is
    /// multiplied by, 0 to 1; one picked a match.
    pub personalities: BTreeMap<String, BTreeMap<Priority, f32>>,
}

impl AiRules {
    /// What is wrong with the rules, if anything.
    pub fn problem(&self) -> Option<String> {
        if self.think_every <= 0.0 || self.base_radius <= 0.0 || self.memory < 0.0 || self.loss_window <= 0.0 || self.attack_rest <= 0.0 {
            return Some("think_every, base_radius, loss_window and attack_rest are above zero, memory not below".into());
        }
        if self.loss_scale == 0 || !(0.0..1.0).contains(&self.sticky) || !(self.points_span > 0.0 && self.points_span <= 1.0) {
            return Some("loss_scale is above zero, sticky a share below 1, points_span a share above 0".into());
        }
        for age in [Age::Tribal, Age::Kingdom, Age::Empire, Age::Sovereignty] {
            if !self.villagers.get(&age).is_some_and(|n| *n > 0) {
                return Some(format!("villagers: the {age:?} age needs a target above zero"));
            }
        }
        for p in Priority::ALL {
            let Some(list) = self.priorities.get(&p) else { return Some(format!("priorities: {p:?} is not scored")) };
            if list.is_empty() || list.iter().any(|c| !(c.weight > 0.0 && c.weight <= 1.0)) {
                return Some(format!("priorities: {p:?} needs a consideration, each weighing above 0 and at most 1"));
            }
        }
        if self.personalities.is_empty() {
            return Some("personalities: at least one".into());
        }
        for (id, lean) in &self.personalities {
            if Priority::ALL.iter().any(|p| !lean.get(p).is_some_and(|w| *w > 0.0 && *w <= 1.0)) {
                return Some(format!("personality \"{id}\": every priority leans above 0 and at most 1"));
            }
        }
        None
    }

    /// The villagers wanted in `age`: its own target, or the last one given before it.
    pub fn villagers_in(&self, age: Age) -> u32 {
        self.villagers.range(..=age).next_back().map_or(0, |(_, n)| *n)
    }
}
