//! The tutorial mission (`data/tutorial.ron`; design document, section 12: "Yeni başlayanlar için 6
//! bölümlük eğitim görevi (toplama, inşa, ordu, çağ atlama, bölge alma, lojistik)"): the match it is
//! played in, and its chapters, each a row of steps. A step is what the learner is told (its words,
//! `tutorial.chapters.<chapter>.<step>` in the language tables), what they must bring about to go
//! on, and what the HUD points at meanwhile. `crate::tutorial` follows it.
//!
//! A goal is a state of the match, not an event: one the learner has already reached is passed at
//! once, so they may go ahead of the tutorial and it follows.

use serde::Deserialize;

use super::schema::{Age, BuildMenu, Resource};
use super::GameData;

/// The tutorial (`data/tutorial.ron`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TutorialDef {
    /// The test map it is played on (a name `sim::Scenario::MAPS` knows).
    pub map: String,
    /// The learner's nation (the first player's), and the other side's: a second player no one
    /// plays.
    pub nation: String,
    pub enemy: String,
    /// Units on the map from the start, beyond the bases': the band the army chapter drives off.
    #[serde(default)]
    pub units: Vec<PlacedUnit>,
    /// Resource nodes beyond the bases': the far mine the logistics chapter hauls from.
    #[serde(default)]
    pub nodes: Vec<PlacedNode>,
    pub chapters: Vec<Chapter>,
}

/// A unit put on the map: whose (the scenario's player number), what, where (world `(x, z)`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedUnit {
    pub player: u8,
    pub kind: String,
    pub at: (f32, f32),
}

/// A resource node put on the map: its kind (an id in `resources.ron`) and where.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedNode {
    pub kind: String,
    pub at: (f32, f32),
}

/// One chapter: its id (its title is `tutorial.chapters.<id>.title`) and its steps, in order.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chapter {
    pub id: String,
    pub steps: Vec<Step>,
}

/// One step: its id, what passes it, and what is pointed at while it is shown — the first of
/// `point` that the match has (a button shows only for the right selection, so a step can point at
/// the button and, failing it, at what to select).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: String,
    pub goal: Goal,
    #[serde(default)]
    pub point: Vec<Point>,
}

/// What passes a step.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Goal {
    /// Nothing but reading: the learner goes on when they choose.
    Read,
    /// One of the learner's units of this kind selected.
    Select(String),
    /// This much of a resource gathered over the match (its record), whole units.
    Gather(Resource, u32),
    /// This much of a resource in the learner's main stock, whole units.
    Stock(Resource, u32),
    /// This many of the learner's units, or finished buildings, of a kind.
    Have(String, u32),
    /// This many of the other side's units struck dead by the learner's.
    Kill(u32),
    /// The learner advancing into an age, or in it already.
    Advance(Age),
    /// The learner in an age.
    Reach(Age),
    /// This many regions held, the learner's start region with them.
    Hold(u32),
    /// This much in the learner's stores beyond the main stock's reach, whole units.
    Store(u32),
    /// A carrier of the learner's given a haul line.
    Line,
    /// This much carried into the main stock by the learner's carriers (the match's record), whole
    /// units.
    Haul(u32),
}

/// What the HUD points at.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Point {
    /// A button of the command grid, while it shows.
    Button(Button),
    /// The learner's unit or building of a kind nearest their town center.
    Own(String),
    /// The node of a kind nearest the learner's town center.
    Node(String),
    /// A place on the map, world `(x, z)`.
    At((f32, f32)),
    /// The other side's unit nearest the learner's town center.
    Enemy,
    /// The flag of the region nearest the learner's town center that they do not hold.
    Region,
}

/// A button of the command grid, by what it does.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Button {
    /// A villager's build page.
    Page(BuildMenu),
    /// Placing a building (its id).
    Build(String),
    /// Training a unit (its id).
    Train(String),
    /// Advancing to the next age.
    Advance,
    /// Giving carriers a haul line.
    Line,
}

impl TutorialDef {
    /// The steps in order, each with its chapter.
    pub fn steps(&self) -> impl Iterator<Item = (&Chapter, &Step)> {
        self.chapters
            .iter()
            .flat_map(|c| c.steps.iter().map(move |s| (c, s)))
    }

    /// What is wrong with it against the rest of the data, if anything.
    pub(super) fn problem(&self, data: &GameData) -> Option<String> {
        for nation in [&self.nation, &self.enemy] {
            if !data.nations.contains_key(nation) {
                return Some(format!("its nation \"{nation}\" is not in data/nations"));
            }
        }
        if let Some(u) = self
            .units
            .iter()
            .find(|u| !data.units.contains_key(&u.kind))
        {
            return Some(format!(
                "it puts a unit \"{}\" on the map, which is not in units.ron",
                u.kind
            ));
        }
        if let Some(n) = self
            .nodes
            .iter()
            .find(|n| !data.resources.contains_key(&n.kind))
        {
            return Some(format!(
                "it puts a node \"{}\" on the map, which is not in resources.ron",
                n.kind
            ));
        }
        if self.chapters.is_empty() || self.chapters.iter().any(|c| c.steps.is_empty()) {
            return Some("it has no chapter, or a chapter with no step".into());
        }
        let mut ids = std::collections::BTreeSet::new();
        for (chapter, step) in self.steps() {
            let at = format!("{}.{}", chapter.id, step.id);
            if !ids.insert(at.clone()) {
                return Some(format!("step \"{at}\" is given twice"));
            }
            if step.id == "title" {
                return Some(format!(
                    "step \"{at}\": \"title\" names the chapter's title in the language tables"
                ));
            }
            let thing =
                |kind: &str| data.units.contains_key(kind) || data.buildings.contains_key(kind);
            let named = match &step.goal {
                Goal::Select(u) => data.units.contains_key(u).then_some(()).ok_or(u),
                Goal::Have(k, _) => thing(k).then_some(()).ok_or(k),
                _ => Ok(()),
            };
            if let Err(kind) = named {
                return Some(format!(
                    "step \"{at}\" counts \"{kind}\", which is neither a unit nor a building"
                ));
            }
            for point in &step.point {
                let known = match point {
                    Point::Own(k) => thing(k),
                    Point::Node(k) => data.resources.contains_key(k),
                    Point::Button(Button::Build(b)) => data.buildings.contains_key(b),
                    Point::Button(Button::Train(u)) => data.units.contains_key(u),
                    _ => true,
                };
                if !known {
                    return Some(format!(
                        "step \"{at}\" points at {point:?}, which the data does not have"
                    ));
                }
            }
        }
        None
    }
}
