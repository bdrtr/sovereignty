//! A computer player's own things at one weighing, read once and shared by the layers: its town
//! centers, buildings (finished or going up, with their queues), villagers (where, doing what),
//! soldiers, stock, age and population. In the simulation's index order, so the same match reads
//! the same everywhere.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use crate::data::{Age, GameData, Resource};
use crate::sim::{
    age, population, Construction, Job, PlayerId, Population, ProductionQueue, SimBuilding,
    SimIndex, SimResource, SimUnit, Stock, Stocks, Task, Worker, TOWN_CENTER,
};

/// One of its buildings.
#[derive(Clone, Debug)]
pub struct Building {
    pub id: crate::sim::SimId,
    pub kind: String,
    pub at: Vec2,
    pub finished: bool,
    /// Its jobs, waiting or under way.
    pub jobs: Vec<Job>,
}

/// One of its villagers.
#[derive(Clone, Debug)]
pub struct Villager {
    pub id: crate::sim::SimId,
    pub at: Vec2,
    pub task: Task,
    /// What it carries home, if anything.
    pub carrying: Option<Resource>,
    /// The resource its task is about: the node it goes to or works, or what it carries home.
    pub works: Option<Resource>,
    /// Where the node it goes to, works or will go back to stands.
    pub node_at: Option<Vec2>,
}

/// One of its soldiers: a unit with an attack and none of the rules' not-soldier tags.
#[derive(Clone, Debug)]
pub struct Soldier {
    pub id: crate::sim::SimId,
    pub kind: String,
    pub at: Vec2,
    /// What it cost.
    pub worth: f32,
}

/// Its things.
#[derive(Clone, Debug)]
pub struct Own {
    pub player: PlayerId,
    pub age: Age,
    pub stock: Stock,
    pub population: Population,
    pub buildings: Vec<Building>,
    pub villagers: Vec<Villager>,
    pub soldiers: Vec<Soldier>,
    /// How many units of each kind it has.
    pub units: BTreeMap<String, usize>,
}

/// What a unit of `kind` costs in all, as a soldier; 0 for what is not one.
pub fn worth(data: &GameData, kind: &str) -> f32 {
    data.unit(kind)
        .filter(|d| {
            d.attack.is_some()
                && !d
                    .tags
                    .iter()
                    .any(|t| data.rules.victory.not_soldiers.contains(t))
        })
        .map_or(0.0, |d| (d.cost.food + d.cost.wood + d.cost.gold) as f32)
}

impl Own {
    /// `player`'s things, its villagers the units tagged `villager`.
    pub fn of(world: &World, player: PlayerId, villager: &str) -> Option<Self> {
        let data = world.get_resource::<GameData>()?;
        let index = world.get_resource::<SimIndex>()?;
        let units = world.query::<&SimUnit>();
        let buildings = world.query::<&SimBuilding>();
        let transforms = world.query::<&Transform>();
        let workers = world.query::<&Worker>();
        let sites = world.query::<&Construction>();
        let queues = world.query::<&ProductionQueue>();
        let nodes = world.query::<&SimResource>();
        let node_resource = |id| {
            index
                .entity(id)
                .and_then(|e| nodes.get(e))
                .map(|n| n.resource)
        };
        let node_at = |id| {
            index
                .entity(id)
                .filter(|e| nodes.get(*e).is_some())
                .and_then(|e| transforms.get(e))
                .map(|t| Vec2::new(t.position.x, t.position.z))
        };
        let mut own = Own {
            player,
            age: age::of(world, player),
            stock: world
                .get_resource::<Stocks>()
                .and_then(|s| s.0.get(&player).copied())
                .unwrap_or_default(),
            population: population(world, player),
            buildings: Vec::new(),
            villagers: Vec::new(),
            soldiers: Vec::new(),
            units: BTreeMap::new(),
        };
        for (id, e) in index.iter() {
            let Some(at) = transforms
                .get(e)
                .map(|t| Vec2::new(t.position.x, t.position.z))
            else {
                continue;
            };
            if let Some(b) = buildings.get(e).filter(|b| b.owner == player) {
                own.buildings.push(Building {
                    id,
                    kind: b.kind.clone(),
                    at,
                    finished: sites.get(e).is_none(),
                    jobs: queues
                        .get(e)
                        .map(|q| q.items.iter().cloned().collect())
                        .unwrap_or_default(),
                });
            } else if let Some(u) = units.get(e).filter(|u| u.owner == player) {
                *own.units.entry(u.kind.clone()).or_default() += 1;
                if data
                    .unit(&u.kind)
                    .is_some_and(|d| d.tags.iter().any(|t| t == villager))
                {
                    let (task, carrying) = workers.get(e).map_or((Task::Idle, None), |w| {
                        (w.task.clone(), w.carrying.map(|c| c.0))
                    });
                    let works = match &task {
                        Task::ToNode(n) | Task::Gathering(n) => node_resource(*n),
                        Task::ToDrop { .. } => carrying,
                        _ => None,
                    };
                    let node = match &task {
                        Task::ToNode(n) | Task::Gathering(n) | Task::ToDrop { node: Some(n) } => {
                            node_at(*n)
                        }
                        _ => None,
                    };
                    own.villagers.push(Villager {
                        id,
                        at,
                        task,
                        carrying,
                        works,
                        node_at: node,
                    });
                }
                let w = worth(&data, &u.kind);
                if w > 0.0 {
                    own.soldiers.push(Soldier {
                        id,
                        kind: u.kind.clone(),
                        at,
                        worth: w,
                    });
                }
            }
        }
        Some(own)
    }

    /// Its finished town centers.
    pub fn centres(&self) -> impl Iterator<Item = &Building> {
        self.buildings
            .iter()
            .filter(|b| b.kind == TOWN_CENTER && b.finished)
    }

    /// Where its base is: its first town center.
    pub fn base(&self) -> Option<Vec2> {
        self.centres().next().map(|b| b.at)
    }

    /// Whether `at` is within `radius` of a town center of its.
    pub fn in_base(&self, at: Vec2, radius: f32) -> bool {
        self.centres().any(|c| c.at.distance(at) <= radius)
    }

    /// Whether it has a finished building of `kind`.
    pub fn has(&self, kind: &str) -> bool {
        self.buildings.iter().any(|b| b.kind == kind && b.finished)
    }

    /// Whether a building of `kind` of its is going up.
    pub fn going_up(&self, kind: &str) -> bool {
        self.buildings.iter().any(|b| b.kind == kind && !b.finished)
    }

    /// How many of its buildings' jobs are `job`.
    pub fn queued(&self, job: &Job) -> usize {
        self.buildings
            .iter()
            .map(|b| b.jobs.iter().filter(|j| *j == job).count())
            .sum()
    }

    /// Whether one of its town centers is taking it into the next age.
    pub fn advancing(&self) -> bool {
        self.centres()
            .any(|c| c.jobs.iter().any(|j| matches!(j, Job::Advance(_))))
    }

    /// Its army's strength: what its soldiers cost.
    pub fn army(&self) -> f32 {
        self.soldiers.iter().map(|s| s.worth).sum()
    }
}
