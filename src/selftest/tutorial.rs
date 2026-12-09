//! The tutorial played from the main menu to its end (roadmap, phase 7: "Eğitim görevi, 6 bölüm:
//! toplama, inşa, ordu, çağ atlama, bölge alma, lojistik"), used through the game's frame: Tutorial
//! on the main menu starts it, with no replay being kept; the tip says each step's words as the
//! step comes up; Next goes on from a step that is only read; a click on a villager passes the
//! step that asks for one selected, the arrow pointing at one; with the town center selected the
//! arrow rings its Train villager button.
//!
//! The rest is played by a scripted learner ([`think`]) that gives, through the command queue as
//! any player does, only the orders the step on screen asks for — idle villagers sent to food and
//! wood apart — so a step that asks for what the steps before it have not made possible (a
//! building it cannot pay for, a soldier with no room) stops it, and the check fails. The whole of
//! it must pass within [`LIMIT_S`] of the match's time, and the end's Main menu takes the match off
//! the world.

use std::path::Path;

use gizmo::core::input::mouse;
use gizmo::prelude::*;
use gizmo::simple::HeadlessFrames;
use gizmo::ui::UiPlugin;

use super::{click_at, click_node, FRAME_DT};
use crate::data::tutorial::{Button, Goal};
use crate::data::{GameData, Resource};
use crate::hud::main_menu::{Item, MainMenu};
use crate::sim::depot::Store;
use crate::sim::{
    self, Command, CommandKind, CommandQueue, Construction, Hauler, Job, PlayerId, ProductionQueue,
    SimBuilding, SimClock, SimId, SimIndex, SimResource, SimUnit, Stock, Stocks, Task, Worker, HZ,
};
use crate::tutorial::{self, Target};
use crate::{app, hud, lang};

/// The learner.
const ME: PlayerId = PlayerId(0);
/// The match time the whole tutorial may take the scripted learner, seconds.
const LIMIT_S: u64 = 25 * 60;
/// A simulation step a frame while the learner plays.
const STEP_DT: f32 = 1.0 / HZ as f32;
/// How far from its town center the learner sends villagers to gather, metres.
const REACH: f32 = 34.0;
/// How many villagers it sends to a far mine, and how many build a building.
const MINERS: usize = 2;
const BUILDERS: usize = 2;
/// How often it orders its soldiers again, seconds.
const ORDER_EVERY: u64 = 5;
/// How far up a villager a click on it is aimed, metres (a building, twice that).
const BODY: f32 = 0.9;

pub(super) fn tutorial(dir: &Path) -> bool {
    let files = match app::load_data_from(dir) {
        Ok(files) => files,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    let mut world = World::new();
    world.insert_resource(WindowInfo {
        width: 1280.0,
        height: 720.0,
    });
    app::open_menu(
        &mut world,
        files,
        hud::Fonts::NONE,
        &sim::MapChoice::Test("duel".into()),
    );
    let mut run = HeadlessFrames::new(world).add_plugin(UiPlugin);
    shown(&mut run);
    let mut ok = true;
    let mut fail = |what: String| {
        tracing::error!("tutorial: {what}");
        ok = false;
    };

    // From the main menu.
    let started = run
        .world
        .get_resource::<MainMenu>()
        .and_then(|m| m.button(Item::Tutorial))
        .is_some_and(|b| click_node(&mut run, b));
    shown(&mut run);
    if !started
        || !tutorial::playing(&run.world)
        || run.world.get_resource::<hud::Hud>().is_none()
        || run.world.get_resource::<MainMenu>().is_some()
    {
        fail("Tutorial on the main menu did not start the tutorial".into());
        return ok;
    }
    if sim::replay::recorded(&run.world).is_some() {
        fail("the tutorial is recorded, to be kept as a replay".into());
    }
    if !hud::may_leave(&run.world) {
        fail("the tutorial cannot be left for the main menu".into());
    }

    let mut last = None;
    let mut chapters: Vec<(String, u64)> = Vec::new();
    let mut ringed = false;
    loop {
        let now = run.world.get_resource::<SimClock>().map_or(0, |c| c.step);
        let (Some(step), Some((passed, steps))) =
            (tutorial::shown(&run.world), tutorial::passed(&run.world))
        else {
            fail("the tutorial stopped being played".into());
            return ok;
        };
        if step.done {
            break;
        }
        if last != Some(passed) {
            last = Some(passed);
            // The tip says this step.
            let words = lang::text(&run.world, &step.words);
            let said = hud::tutorial_tip(&run.world).map(|t| t.words);
            if said.as_deref() != Some(words.as_str()) {
                fail(format!(
                    "at step {} of {steps} the tip says {said:?}, not {:?}",
                    passed + 1,
                    step.words
                ));
            }
            if chapters
                .last()
                .is_none_or(|(title, _)| *title != step.title)
            {
                chapters.push((step.title.clone(), now));
            }
        }
        if now > LIMIT_S * u64::from(HZ) {
            fail(format!(
                "the learner is still at step {} of {steps} ({}) after {LIMIT_S} s: {:?}",
                passed + 1,
                step.words,
                step.progress
            ));
            return ok;
        }
        let Some(goal) = tutorial::goal(&run.world) else {
            break;
        };
        match &goal {
            Goal::Read => {
                // (its Next just shown: placed in one frame, laid out in the next)
                shown(&mut run);
                let next = hud::tutorial_tip(&run.world).map(|t| t.next);
                if !next.is_some_and(|b| click_node(&mut run, b)) {
                    fail(format!(
                        "the step {} is only read, and has no Next to go on by",
                        step.words
                    ));
                    return ok;
                }
                // (the step passes in the frame after the click)
                run.frame(FRAME_DT, app::frame);
            }
            Goal::Select(kind) => {
                shown(&mut run);
                if !hud::tutorial_tip(&run.world).is_some_and(|t| t.arrow) {
                    fail(format!("no arrow points at a {kind} to select"));
                }
                let at = own_views(&run.world, kind).first().copied();
                if !at.is_some_and(|at| click_at(&mut run, at + Vec3::Y * BODY, mouse::LEFT)) {
                    fail(format!(
                        "the learner's {kind} is not on the screen to be clicked"
                    ));
                    return ok;
                }
            }
            _ => {
                // Once: with the town center selected, the arrow is at the button the step is about.
                let train = step
                    .targets
                    .iter()
                    .any(|t| matches!(t, Target::Button(Button::Train(_))));
                if train && !ringed {
                    ringed = true;
                    let centre = own_views(&run.world, sim::TOWN_CENTER).first().copied();
                    let clicked = centre.is_some_and(|at| {
                        click_at(&mut run, at + Vec3::Y * 2.0 * BODY, mouse::LEFT)
                    });
                    shown(&mut run);
                    if !clicked || !hud::tutorial_tip(&run.world).is_some_and(|t| t.arrow && t.ring)
                    {
                        fail(format!("with the town center selected, the arrow does not ring the button of {}", step.words));
                    }
                }
                think(&mut run.world, &goal, &step.targets);
                run.frame(STEP_DT, app::frame);
            }
        }
    }
    let ended = run.world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let clock = |step: u64| {
        format!(
            "{}:{:02}",
            step / u64::from(HZ) / 60,
            step / u64::from(HZ) % 60
        )
    };
    let times: Vec<String> = chapters
        .iter()
        .map(|(title, at)| format!("{} from {}", lang::text(&run.world, title), clock(*at)))
        .collect();
    println!(
        "sovereignty --test: the tutorial played through in {}: {}",
        clock(ended),
        times.join(", ")
    );
    if chapters.len() != 6 {
        fail(format!(
            "the learner went through {} chapters, not six",
            chapters.len()
        ));
    }

    // The end: said, and the main menu from it.
    shown(&mut run);
    let end = lang::text(&run.world, "tutorial.end.words");
    let tip = hud::tutorial_tip(&run.world);
    if tip.as_ref().map(|t| t.words.as_str()) != Some(end.as_str())
        || tip.as_ref().is_some_and(|t| t.arrow)
    {
        fail("the tutorial's end is not said, or the arrow still points".into());
    }
    let left = tip.is_some_and(|t| click_node(&mut run, t.next));
    shown(&mut run);
    if !left
        || tutorial::playing(&run.world)
        || run.world.get_resource::<SimClock>().is_some()
        || run.world.get_resource::<MainMenu>().is_none()
    {
        fail(
            "the end's Main menu did not take the tutorial off the world and show the menu".into(),
        );
    }
    if !lang::missing(&run.world).is_empty() {
        fail(format!(
            "words missing from the tables: {:?}",
            lang::missing(&run.world)
        ));
    }
    ok
}

/// Two frames, for a screen just shown to be placed and laid out.
fn shown(run: &mut HeadlessFrames) {
    for _ in 0..2 {
        run.frame(FRAME_DT, app::frame);
    }
}

/// Where the views of the learner's units and buildings of `kind` stand.
fn own_views(world: &World, kind: &str) -> Vec<Vec3> {
    let units = world.query::<&SimUnit>();
    let buildings = world.query::<&SimBuilding>();
    let found = world
        .query::<(&crate::view::SimView, &Transform)>()
        .iter()
        .filter(|(v, _)| {
            units
                .get(v.sim)
                .is_some_and(|u| u.owner == ME && u.kind == kind)
                || buildings
                    .get(v.sim)
                    .is_some_and(|b| b.owner == ME && b.kind == kind)
        })
        .map(|(_, t)| t.position)
        .collect();
    found
}

/// The step the learner last thought at (a resource).
struct LastThought(u64);

/// Once a second, the orders `goal` asks for, about the step's `targets`; and every idle villager
/// to food or wood.
fn think(world: &mut World, goal: &Goal, targets: &[Target]) {
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    if !step.is_multiple_of(u64::from(HZ))
        || world
            .get_resource::<LastThought>()
            .is_some_and(|l| l.0 == step)
    {
        return;
    }
    world.insert_resource(LastThought(step));
    let Some(data) = world.get_resource::<GameData>().map(|d| d.clone()) else {
        return;
    };
    let Some((centre, home)) = buildings(world, sim::TOWN_CENTER, true).first().copied() else {
        return;
    };
    let stock = world
        .get_resource::<Stocks>()
        .and_then(|s| s.0.get(&ME).copied())
        .unwrap_or_default();
    let ground = targets.iter().find_map(|t| {
        if let Target::Ground(at) = t {
            Some(*at)
        } else {
            None
        }
    });
    let soldiers = units(world, "militia");
    let again = step.is_multiple_of(ORDER_EVERY * u64::from(HZ));
    let mut orders: Vec<CommandKind> = Vec::new();
    let mut workers = workers(world);

    // A foundation nobody builds gets builders.
    let being_built: Vec<SimId> = workers
        .iter()
        .filter_map(|w| {
            if let Task::Build(site) = w.task {
                Some(site)
            } else {
                None
            }
        })
        .collect();
    for (site, _) in buildings(world, "", false)
        .into_iter()
        .filter(|(site, _)| !being_built.contains(site))
    {
        let hands = take(&mut workers, BUILDERS, None);
        if !hands.is_empty() {
            orders.push(CommandKind::Construct { units: hands, site });
        }
    }

    match goal {
        Goal::Have(kind, n) if data.units.contains_key(kind) => {
            let queued: usize = queues(world)
                .iter()
                .map(|(_, jobs)| {
                    jobs.iter()
                        .filter(|j| **j == Job::Unit(kind.clone()))
                        .count()
                })
                .sum();
            let price = Stock::from_cost(data.units[kind].cost);
            let at = trains(world, &data, kind);
            if units(world, kind).len() + queued < *n as usize && stock.covers(&price) {
                if let Some(building) = at {
                    orders.push(CommandKind::Train {
                        building,
                        unit: kind.clone(),
                    });
                }
            }
        }
        Goal::Have(kind, _) => {
            let price = data
                .buildings
                .get(kind)
                .map(|b| Stock::from_cost(b.cost))
                .unwrap_or_default();
            let standing = !buildings(world, kind, true).is_empty()
                || buildings(world, "", false)
                    .iter()
                    .any(|(id, _)| kind_of(world, *id).as_deref() == Some(kind.as_str()));
            let near = ground.unwrap_or(home);
            if !standing && stock.covers(&price) {
                if let Some(at) = crate::ai::site::spot_out(world, &data, kind, near, 4.0) {
                    let hands = take(&mut workers, BUILDERS, None);
                    orders.push(CommandKind::Build {
                        units: hands,
                        building: kind.clone(),
                        at,
                    });
                }
            }
        }
        Goal::Kill(_) if again => {
            if let Some(target) = enemy(world, home) {
                orders.push(CommandKind::Attack {
                    units: soldiers.clone(),
                    target,
                });
            }
        }
        Goal::Advance(age) => {
            let price = data
                .ages
                .get(age)
                .map(|a| Stock::from_cost(a.cost))
                .unwrap_or_default();
            if stock.covers(&price) && !sim::age::advancing(world, ME) {
                orders.push(CommandKind::Advance { building: centre });
            }
        }
        Goal::Hold(_) if again => {
            if let Some(flag) = ground {
                orders.push(CommandKind::Move {
                    units: soldiers.clone(),
                    to: flag,
                });
            }
        }
        Goal::Store(_) => {
            // The mine the step points at, worked by a few.
            let mine =
                ground.and_then(|at| node(world, |n| n.kind == "gold_mine", at, f32::INFINITY));
            if let Some(mine) = mine {
                let there = workers.iter().filter(|w| w.node == Some(mine)).count();
                let hands = take(&mut workers, MINERS.saturating_sub(there), Some(mine));
                if !hands.is_empty() {
                    orders.push(CommandKind::Gather {
                        units: hands,
                        node: mine,
                    });
                }
            }
        }
        Goal::Line => {
            let carts: Vec<SimId> = {
                world
                    .query::<(&SimUnit, &Hauler)>()
                    .iter()
                    .filter(|(u, _)| u.owner == ME)
                    .map(|(u, _)| u.id)
                    .collect()
            };
            let from = {
                world
                    .query::<(&SimBuilding, &Store)>()
                    .iter()
                    .filter(|(b, s)| b.owner == ME && s.total() > 0)
                    .map(|(b, _)| b.id)
                    .min()
            };
            if let (Some(from), false) = (from, carts.is_empty()) {
                orders.push(CommandKind::Haul {
                    units: carts,
                    from,
                    to: Some(centre),
                });
            }
        }
        _ => {}
    }

    // Whoever stands idle goes to gather: to what the step asks for, else to what fewer work. (A
    // farm's field is one villager's.)
    let wanted = match goal {
        Goal::Gather(resource, _) | Goal::Stock(resource, _) => Some(*resource),
        _ => None,
    };
    let on = |workers: &[Hand], resource: Resource| {
        workers
            .iter()
            .filter(|w| w.resource == Some(resource))
            .count()
    };
    let near = |world: &World, workers: &[Hand], resource: Resource| {
        let taken = |n: &SimResource| {
            data.resources.get(&n.kind).is_some_and(|r| r.field)
                && workers.iter().any(|w| w.node == Some(n.id))
        };
        node(world, |n| n.resource == resource && !taken(n), home, REACH)
    };
    let idle: Vec<SimId> = workers
        .iter()
        .filter(|w| !w.busy && matches!(w.task, Task::Idle))
        .map(|w| w.id)
        .collect();
    for id in idle {
        let resource = wanted.unwrap_or(
            if on(&workers, Resource::Food) <= on(&workers, Resource::Wood) {
                Resource::Food
            } else {
                Resource::Wood
            },
        );
        if let Some(to) = near(world, &workers, resource) {
            orders.push(CommandKind::Gather {
                units: vec![id],
                node: to,
            });
            if let Some(w) = workers.iter_mut().find(|w| w.id == id) {
                w.resource = Some(resource);
                w.node = Some(to);
                w.busy = true;
            }
        }
    }
    // One villager a second moves over: to what the step asks for until half of them work it —
    // saving for an age, all but one — else from food to wood or back while one has two more.
    let (food, wood) = (on(&workers, Resource::Food), on(&workers, Resource::Wood));
    let to = match wanted {
        Some(resource) => {
            let share = if matches!(goal, Goal::Stock(..)) {
                workers.len().saturating_sub(1)
            } else {
                workers.len() / 2
            };
            (on(&workers, resource) < share).then_some(resource)
        }
        None if food >= wood + 2 => Some(Resource::Wood),
        None if wood >= food + 2 => Some(Resource::Food),
        None => None,
    };
    if let Some(resource) = to {
        let from = if resource == Resource::Food {
            Resource::Wood
        } else {
            Resource::Food
        };
        let moved = workers
            .iter()
            .find(|w| !w.busy && w.resource == Some(from))
            .map(|w| w.id);
        if let (Some(moved), Some(to)) = (moved, near(world, &workers, resource)) {
            orders.push(CommandKind::Gather {
                units: vec![moved],
                node: to,
            });
        }
    }

    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        for kind in orders {
            queue.push(Command {
                player: ME,
                step,
                kind,
            });
        }
    }
}

/// One of the learner's villagers: its task, the node it is about and what that gives.
#[derive(Clone, Debug)]
struct Hand {
    id: SimId,
    task: Task,
    node: Option<SimId>,
    resource: Option<Resource>,
    /// Given a job this second.
    busy: bool,
}

/// The learner's villagers, by id.
fn workers(world: &World) -> Vec<Hand> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let nodes = world.query::<&SimResource>();
    let workers = world.query::<(&SimUnit, &Worker)>();
    let mut hands: Vec<Hand> = workers
        .iter()
        .filter(|(u, _)| u.owner == ME)
        .map(|(u, w)| {
            let node = match w.task {
                Task::ToNode(n) | Task::Gathering(n) => Some(n),
                Task::ToDrop { node } => node,
                _ => None,
            };
            let resource = node
                .and_then(|n| index.entity(n))
                .and_then(|e| nodes.get(e))
                .map(|n| n.resource)
                .or(w
                    .carrying
                    .map(|c| c.0)
                    .filter(|_| matches!(w.task, Task::ToDrop { .. })));
            Hand {
                id: u.id,
                task: w.task.clone(),
                node,
                resource,
                busy: false,
            }
        })
        .collect();
    hands.sort_by_key(|h| h.id);
    hands
}

/// Takes up to `count` villagers for a job — the idle first, then gatherers, never a builder nor
/// one already working `keep` — and marks them busy.
fn take(workers: &mut [Hand], count: usize, keep: Option<SimId>) -> Vec<SimId> {
    let mut picked = Vec::new();
    for idle_first in [true, false] {
        for w in workers.iter_mut() {
            if picked.len() == count {
                break;
            }
            let free =
                !w.busy && !matches!(w.task, Task::Build(_)) && (keep.is_none() || w.node != keep);
            if free && matches!(w.task, Task::Idle) == idle_first {
                picked.push(w.id);
                w.busy = true;
                w.node = keep;
                w.resource = None;
            }
        }
    }
    picked
}

/// The learner's buildings of `kind` (any, for ""), finished or (`finished` false) going up: id
/// and place, by id.
fn buildings(world: &World, kind: &str, finished: bool) -> Vec<(SimId, Vec2)> {
    let sites = world.query::<&Construction>();
    let mut found: Vec<(SimId, Vec2)> = world
        .query::<(Entity, &SimBuilding, &Transform)>()
        .iter()
        .filter(|(e, b, _)| {
            b.owner == ME
                && (kind.is_empty() || b.kind == kind)
                && sites.get(*e).is_none() == finished
        })
        .map(|(_, b, t)| (b.id, Vec2::new(t.position.x, t.position.z)))
        .collect();
    found.sort_by_key(|(id, _)| *id);
    found
}

fn kind_of(world: &World, building: SimId) -> Option<String> {
    let e = world.get_resource::<SimIndex>()?.entity(building)?;
    world.query::<&SimBuilding>().get(e).map(|b| b.kind.clone())
}

/// The learner's units of `kind`, by id.
fn units(world: &World, kind: &str) -> Vec<SimId> {
    let mut found: Vec<SimId> = world
        .query::<&SimUnit>()
        .iter()
        .filter(|u| u.owner == ME && u.kind == kind)
        .map(|u| u.id)
        .collect();
    found.sort();
    found
}

/// The learner's production queues.
fn queues(world: &World) -> Vec<(SimId, Vec<Job>)> {
    world
        .query::<(&SimBuilding, &ProductionQueue)>()
        .iter()
        .filter(|(b, _)| b.owner == ME)
        .map(|(b, q)| (b.id, q.items.iter().cloned().collect()))
        .collect()
}

/// A finished building of the learner's that trains `unit`, the one with the shortest queue.
fn trains(world: &World, data: &GameData, unit: &str) -> Option<SimId> {
    let queues = queues(world);
    buildings(world, "", true)
        .into_iter()
        .filter(|(id, _)| {
            kind_of(world, *id)
                .and_then(|k| {
                    data.buildings
                        .get(&k)
                        .map(|b| b.trains.iter().any(|t| t == unit))
                })
                .unwrap_or(false)
        })
        .min_by_key(|(id, _)| {
            (
                queues
                    .iter()
                    .find(|(q, _)| q == id)
                    .map_or(0, |(_, jobs)| jobs.len()),
                *id,
            )
        })
        .map(|(id, _)| id)
}

/// The node `wanted` nearest `from` within `reach` that has something left.
fn node(
    world: &World,
    wanted: impl Fn(&SimResource) -> bool,
    from: Vec2,
    reach: f32,
) -> Option<SimId> {
    let nodes = world.query::<(&SimResource, &Transform)>();
    let found = nodes
        .iter()
        .filter(|(n, _)| n.remaining > 0 && wanted(n))
        .map(|(n, t)| (n.id, Vec2::new(t.position.x, t.position.z).distance(from)))
        .filter(|(_, d)| *d <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|(id, _)| id);
    found
}

/// The other side's unit nearest `from`.
fn enemy(world: &World, from: Vec2) -> Option<SimId> {
    let units = world.query::<(&SimUnit, &Transform)>();
    let found = units
        .iter()
        .filter(|(u, _)| u.owner != ME)
        .map(|(u, t)| (u.id, Vec2::new(t.position.x, t.position.z).distance(from)))
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|(id, _)| id);
    found
}
