//! The tutorial mission (design document, section 12: "Yeni başlayanlar için 6 bölümlük eğitim
//! görevi (toplama, inşa, ordu, çağ atlama, bölge alma, lojistik)"; roadmap, phase 7).
//!
//! The mission is the data's (`data/tutorial.ron`, [`crate::data::TutorialDef`]): a match on a test
//! map against a second player no one plays, a band of its soldiers waiting on the map and a mine
//! far from the learner's base, and six chapters of steps. This module follows the learner through
//! them: it holds where they are ([`Mission`]), passes a step once its goal holds in the match
//! (read, never written: the learner plays as in any match, through the command queue), and says
//! what to show — the step's words, how far along its goal is, and what to point at ([`shown`]).
//! The HUD shows it (`crate::hud`).
//!
//! A goal is a state of the match, not an event: one already reached passes at once, so the
//! learner may go ahead and the tutorial follows. A step with nothing to bring about (`Read`) waits
//! for the learner to go on ([`go_on`]).

use gizmo::prelude::*;

use crate::data::tutorial::{Button, Goal, Point};
use crate::data::{GameData, TutorialDef};
use crate::sim::depot::Store;
use crate::sim::economy::MICRO;
use crate::sim::region::Regions;
use crate::sim::stats::Records;
use crate::sim::{
    self, Construction, Hauler, PlayerId, Scenario, SimBuilding, SimResource, SimUnit,
};
use crate::view::{SimView, Viewer};

/// Where the learner is in the mission (a resource while a tutorial is played).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mission {
    /// The step shown, counted through every chapter.
    step: usize,
    /// The learner asked to go on from a step that waits for it.
    went_on: bool,
    /// Every step passed.
    done: bool,
}

/// What the HUD shows of the mission now.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// The chapter's number (from 1), of how many.
    pub chapter: (usize, usize),
    /// Its title's key in the language tables (`tutorial.chapters.<chapter>.title`), and the
    /// step's words' (`tutorial.chapters.<chapter>.<step>`).
    pub title: String,
    pub words: String,
    /// How far along the goal is, `(have, need)`, when it counts more than one.
    pub progress: Option<(u64, u64)>,
    /// The step waits for the learner to go on.
    pub waits: bool,
    /// Every step is passed: the words are the end's.
    pub done: bool,
    /// What to point at: the step's points the match has, in its order. The HUD points at the
    /// first it can show (a button shows only for the right selection).
    pub targets: Vec<Target>,
}

/// What the HUD points at.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// A place on the ground, world `(x, z)`.
    Ground(Vec2),
    /// A button of the command grid, which the HUD finds if it shows.
    Button(Button),
}

/// The tutorial's match: its test map, the learner first on their nation, the other side on its
/// own, the band and the far mine put on the map; no points, wonder or raid to win or lose it by,
/// and no computer playing the other side.
pub fn scenario(data: &GameData) -> Result<Scenario, String> {
    let def = data
        .tutorial
        .as_ref()
        .ok_or("the data has no tutorial (data/tutorial.ron)")?;
    let mut scenario = Scenario::named(&def.map)
        .ok_or_else(|| format!("the tutorial's map \"{}\" is not a test map", def.map))?;
    scenario = scenario.with_nations(&[def.nation.clone(), def.enemy.clone()]);
    scenario
        .nodes
        .extend(def.nodes.iter().map(|n| sim::MapNode {
            kind: n.kind.clone(),
            at: Vec2::new(n.at.0, n.at.1),
            amount: None,
        }));
    scenario.units = def
        .units
        .iter()
        .map(|u| sim::PlacedUnit {
            player: PlayerId(u.player),
            kind: u.kind.clone(),
            at: Vec2::new(u.at.0, u.at.1),
        })
        .collect();
    let settings = sim::settings::MatchSettings {
        target: None,
        wonder_victory: false,
        raids: false,
        computers: Vec::new(),
        ..sim::settings::MatchSettings::of(data)
    };
    Ok(scenario.with_settings(settings))
}

/// The mission begins, at its first step.
pub fn start(world: &mut World) {
    world.insert_resource(Mission::default());
    if let Some((chapter, _)) =
        def(world).and_then(|d| d.steps().next().map(|(c, s)| (c.id.clone(), s.id.clone())))
    {
        tracing::info!(chapter = %chapter, "the tutorial began");
    }
}

/// Passes the step shown if its goal holds — one step a call, so each is shown at least a frame.
pub fn update(world: &mut World) {
    let Some(mission) = world.get_resource::<Mission>().map(|m| m.clone()) else {
        return;
    };
    if mission.done {
        return;
    }
    let Some(def) = def(world) else { return };
    let Some((chapter, step)) = def
        .steps()
        .nth(mission.step)
        .map(|(c, s)| (c.clone(), s.clone()))
    else {
        return;
    };
    let passed = match step.goal {
        Goal::Read => mission.went_on,
        ref goal => progress(world, goal).is_some_and(|(have, need)| have >= need),
    };
    if !passed {
        return;
    }
    let now = world.get_resource::<sim::SimClock>().map_or(0, |c| c.step);
    let next = def.steps().nth(mission.step + 1).map(|(c, _)| c.id.clone());
    tracing::debug!(step = now, chapter = %chapter.id, passed = %step.id, "a tutorial step was passed");
    match &next {
        Some(c) if *c != chapter.id => {
            tracing::info!(step = now, chapter = %c, "a tutorial chapter began")
        }
        None => tracing::info!(step = now, "the tutorial was finished"),
        _ => {}
    }
    if let Some(mut m) = world.get_resource_mut::<Mission>() {
        m.step += 1;
        m.went_on = false;
        m.done = next.is_none();
    }
}

/// The learner goes on from a step that waits for them.
pub fn go_on(world: &mut World) {
    if let Some(mut m) = world.get_resource_mut::<Mission>() {
        m.went_on = true;
    }
}

/// What the HUD shows now; `None` with no tutorial played.
pub fn shown(world: &World) -> Option<Shown> {
    let mission = world.get_resource::<Mission>()?;
    let def = def(world)?;
    let chapters = def.chapters.len();
    if mission.done {
        return Some(Shown {
            chapter: (chapters, chapters),
            title: "tutorial.end.title".into(),
            words: "tutorial.end.words".into(),
            progress: None,
            waits: false,
            done: true,
            targets: Vec::new(),
        });
    }
    let (chapter, step) = def.steps().nth(mission.step)?;
    let number = def
        .chapters
        .iter()
        .position(|c| c.id == chapter.id)
        .map_or(1, |i| i + 1);
    let progress = progress(world, &step.goal).filter(|(_, need)| *need > 1);
    Some(Shown {
        chapter: (number, chapters),
        title: format!("tutorial.chapters.{}.title", chapter.id),
        words: format!("tutorial.chapters.{}.{}", chapter.id, step.id),
        progress,
        waits: step.goal == Goal::Read,
        done: false,
        targets: step.point.iter().filter_map(|p| target(world, p)).collect(),
    })
}

/// Whether a tutorial is played.
pub fn playing(world: &World) -> bool {
    world.get_resource::<Mission>().is_some()
}

/// The steps passed so far, and how many there are; for `--test`.
pub fn passed(world: &World) -> Option<(usize, usize)> {
    let mission = world.get_resource::<Mission>()?;
    Some((mission.step, def(world)?.steps().count()))
}

/// The goal of the step shown; for `--test`'s learner.
pub fn goal(world: &World) -> Option<Goal> {
    let mission = world.get_resource::<Mission>()?;
    def(world)?
        .steps()
        .nth(mission.step)
        .map(|(_, s)| s.goal.clone())
}

fn def(world: &World) -> Option<TutorialDef> {
    world
        .get_resource::<GameData>()
        .and_then(|d| d.tutorial.clone())
}

/// The learner: the player the screen belongs to.
fn learner(world: &World) -> PlayerId {
    world
        .get_resource::<Viewer>()
        .map_or(PlayerId(0), |v| v.player)
}

/// How far along `goal` is: what the learner has, and what it needs. `None` for reading.
fn progress(world: &World, goal: &Goal) -> Option<(u64, u64)> {
    let me = learner(world);
    let record = world
        .get_resource::<Records>()
        .and_then(|r| r.0.get(&me).cloned())
        .unwrap_or_default();
    let yes = |b: bool| (u64::from(b), 1);
    Some(match goal {
        Goal::Read => return None,
        Goal::Select(kind) => yes(selected(world, me, kind)),
        Goal::Gather(resource, n) => (record.gathered.get(*resource) / MICRO, u64::from(*n)),
        Goal::Stock(resource, n) => (
            world
                .get_resource::<sim::Stocks>()
                .and_then(|s| s.0.get(&me).map(|s| s.get(*resource)))
                .unwrap_or(0)
                / MICRO,
            u64::from(*n),
        ),
        Goal::Have(kind, n) => (have(world, me, kind), u64::from(*n)),
        Goal::Kill(n) => (u64::from(record.killed), u64::from(*n)),
        Goal::Advance(age) => {
            let now = sim::age::of(world, me);
            let next = world
                .get_resource::<GameData>()
                .and_then(|d| sim::age::next(&d, now).map(|a| a.age));
            yes(now >= *age || (sim::age::advancing(world, me) && next == Some(*age)))
        }
        Goal::Reach(age) => yes(sim::age::of(world, me) >= *age),
        Goal::Hold(n) => (
            world.get_resource::<Regions>().map_or(0, |r| {
                r.list.iter().filter(|g| g.owner == Some(me)).count() as u64
            }),
            u64::from(*n),
        ),
        Goal::Store(n) => (stored(world, me), u64::from(*n)),
        Goal::Line => yes(world
            .query::<(&SimUnit, &Hauler)>()
            .iter()
            .any(|(u, h)| u.owner == me && h.from.is_some())),
        Goal::Haul(n) => (record.hauled / MICRO, u64::from(*n)),
    })
}

/// Whether one of `me`'s units of `kind` is selected.
fn selected(world: &World, me: PlayerId, kind: &str) -> bool {
    let Some(selection) = world.get_resource::<gizmo::rts::Selection>() else {
        return false;
    };
    let views = world.query::<&SimView>();
    let units = world.query::<&SimUnit>();
    let found = selection
        .entities()
        .iter()
        .filter_map(|e| views.get(*e))
        .filter_map(|v| units.get(v.sim))
        .any(|u| u.owner == me && u.kind == kind);
    found
}

/// How many of `me`'s units, and finished buildings, of `kind` there are.
fn have(world: &World, me: PlayerId, kind: &str) -> u64 {
    let units = world
        .query::<&SimUnit>()
        .iter()
        .filter(|u| u.owner == me && u.kind == kind)
        .count();
    let sites = world.query::<&Construction>();
    let buildings = world
        .query::<(Entity, &SimBuilding)>()
        .iter()
        .filter(|(e, b)| b.owner == me && b.kind == kind && sites.get(*e).is_none())
        .count();
    (units + buildings) as u64
}

/// What `me`'s stores hold beyond the main stock's reach, whole units.
fn stored(world: &World, me: PlayerId) -> u64 {
    let stores = world.query::<(&SimBuilding, &Store)>();
    let held = stores
        .iter()
        .filter(|(b, _)| b.owner == me)
        .map(|(_, s)| s.total())
        .sum();
    held
}

/// Where `point` is in the match now, if it has it.
pub fn target(world: &World, point: &Point) -> Option<Target> {
    let me = learner(world);
    let home = home(world, me);
    let nearest = |places: Vec<Vec2>| {
        places.into_iter().min_by(|a, b| {
            a.distance_squared(home)
                .total_cmp(&b.distance_squared(home))
        })
    };
    let ground = |t: &Transform| Vec2::new(t.position.x, t.position.z);
    let place = match point {
        Point::Button(b) => return Some(Target::Button(b.clone())),
        Point::At((x, z)) => Some(Vec2::new(*x, *z)),
        Point::Own(kind) => {
            let units = world
                .query::<(&SimUnit, &Transform)>()
                .iter()
                .filter(|(u, _)| u.owner == me && u.kind == *kind)
                .map(|(_, t)| ground(t))
                .collect::<Vec<_>>();
            let buildings = world
                .query::<(&SimBuilding, &Transform)>()
                .iter()
                .filter(|(b, _)| b.owner == me && b.kind == *kind)
                .map(|(_, t)| ground(t))
                .collect::<Vec<_>>();
            nearest(units.into_iter().chain(buildings).collect())
        }
        Point::Node(kind) => nearest(
            world
                .query::<(&SimResource, &Transform)>()
                .iter()
                .filter(|(n, _)| n.kind == *kind && n.remaining > 0)
                .map(|(_, t)| ground(t))
                .collect(),
        ),
        Point::Enemy => nearest(
            world
                .query::<(&SimUnit, &Transform)>()
                .iter()
                .filter(|(u, _)| u.owner != me)
                .map(|(_, t)| ground(t))
                .collect(),
        ),
        Point::Region => {
            let regions = world.get_resource::<Regions>()?;
            let neutral: Vec<Vec2> = regions
                .list
                .iter()
                .filter(|r| r.owner.is_none())
                .map(|r| r.centre)
                .collect();
            let others: Vec<Vec2> = regions
                .list
                .iter()
                .filter(|r| r.owner != Some(me))
                .map(|r| r.centre)
                .collect();
            nearest(neutral).or_else(|| nearest(others))
        }
    };
    place.map(Target::Ground)
}

/// Where `me`'s town center stands (the first, by id), or the map's centre.
fn home(world: &World, me: PlayerId) -> Vec2 {
    let mut centres: Vec<(sim::SimId, Vec2)> = world
        .query::<(&SimBuilding, &Transform)>()
        .iter()
        .filter(|(b, _)| b.owner == me && b.kind == sim::TOWN_CENTER)
        .map(|(b, t)| (b.id, Vec2::new(t.position.x, t.position.z)))
        .collect();
    centres.sort_by_key(|(id, _)| *id);
    centres.first().map_or(Vec2::ZERO, |(_, at)| *at)
}

#[cfg(test)]
mod tests;
