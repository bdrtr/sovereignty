//! A scripted economy for the 15-minute match (`--test`'s tenth check): a player with no enemy to
//! fear, out to reach the third age. Once a second it gives the orders through the command queue,
//! as any player or AI does:
//!
//! - the town center trains villagers until there are [`VILLAGERS`] — but once it meets the next
//!   age's requirements and has [`SAVE_FROM`] villagers, it stops to save for advancing;
//! - an idle villager goes to the resource furthest below its share for the age ([`shares`]), and
//!   each second one worker moves from the resource furthest over its share to that one:
//!   food from a farm of its own nobody works, else the nearest bush or deer, else it lays a new
//!   farm; wood from the nearest tree; gold from the nearest mine;
//! - drop-offs by the work — a lumber camp by the forest, a mill by the bushes, a mining camp by
//!   the gold — which are also the two tribal kinds the kingdom age asks for; in the kingdom age a
//!   blacksmith and a market, the two it asks for the empire age;
//! - a house when the population nears its cap;
//! - it advances as soon as it meets an age's requirements and can pay; a resource it holds more
//!   of than the next age and the plan's buildings need gets a quarter of its share, and once it
//!   has a market and only the price is missing it trades the surplus for what is short.
//!
//! Foundations left without a builder get one. It never fights.

use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use crate::data::{Age, GameData, Resource};
use crate::grid::CELL_SIZE;
use crate::sim::{
    self, age, Command, CommandKind, CommandQueue, Construction, PlayerId, ProductionQueue,
    SimBuilding, SimClock, SimId, SimIndex, SimResource, SimUnit, Stocks, Task, Worker,
};

/// Who it plays.
pub(super) const ME: PlayerId = PlayerId(0);
/// How many villagers it trains.
const VILLAGERS: usize = 30;
/// How close to the population cap it builds a house.
const HOUSE_MARGIN: u32 = 4;
/// How far from the town center it looks for bushes and deer before laying farms, metres.
const WILD_FOOD: f32 = 30.0;
/// How far from the town center it sends anyone to work, metres: no farther than its own region.
const REACH: f32 = 60.0;
/// With this many villagers it stops training to save for the next age.
const SAVE_FROM: usize = 14;

/// The step it last thought at (a resource).
struct LastThought(u64);

/// What share of the villagers works food, wood and gold in `age`.
fn shares(age: Age) -> [(Resource, f32); 3] {
    match age {
        Age::Tribal => [
            (Resource::Food, 0.60),
            (Resource::Wood, 0.32),
            (Resource::Gold, 0.08),
        ],
        Age::Kingdom => [
            (Resource::Food, 0.50),
            (Resource::Wood, 0.20),
            (Resource::Gold, 0.30),
        ],
        _ => [
            (Resource::Food, 0.40),
            (Resource::Wood, 0.30),
            (Resource::Gold, 0.30),
        ],
    }
}

/// The buildings it raises, in order: the kind, the villagers it waits for, the age it waits for,
/// and the node it stands by (`None`: near the town center).
const PLAN: [(&str, usize, Age, Option<&str>); 5] = [
    ("lumber_camp", 5, Age::Tribal, Some("tree")),
    ("mill", 7, Age::Tribal, Some("berry_bush")),
    ("mining_camp", 12, Age::Tribal, Some("gold_mine")),
    ("blacksmith", 0, Age::Kingdom, None),
    ("market", 0, Age::Kingdom, None),
];

/// Gives this second's orders, once, if a second has passed since the last ones.
pub(super) fn think(world: &mut World) {
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    if !step.is_multiple_of(u64::from(sim::HZ))
        || world
            .get_resource::<LastThought>()
            .is_some_and(|l| l.0 == step)
    {
        return;
    }
    world.insert_resource(LastThought(step));
    let Some((tc, tc_entity, base)) = building_of(world, "town_center") else {
        return;
    };
    let Some(data) = world.get_resource::<GameData>().map(|d| d.clone()) else {
        return;
    };
    let mut orders: Vec<CommandKind> = Vec::new();
    let mut stock = world
        .get_resource::<Stocks>()
        .and_then(|s| s.0.get(&ME).copied())
        .unwrap_or_default();
    let now = age::of(world, ME);
    let villagers = units_of(world, "villager");
    let mut workers: Vec<(SimId, Task, Option<Resource>)> = {
        let index = world.get_resource::<SimIndex>();
        let w = world.query::<&Worker>();
        villagers
            .iter()
            .filter_map(|&id| {
                index
                    .as_ref()?
                    .entity(id)
                    .and_then(|e| w.get(e))
                    .map(|w| (id, w.task.clone(), w.carrying.map(|c| c.0)))
            })
            .collect()
    };
    let free: Vec<SimId> = workers
        .iter()
        .filter(|(_, t, _)| !matches!(t, Task::Build(_)))
        .map(|(id, _, _)| *id)
        .collect();
    let mut spare = free.iter().rev().copied();

    // A foundation nobody is building gets a builder.
    let building: Vec<SimId> = workers
        .iter()
        .filter_map(|(_, t, _)| {
            if let Task::Build(s) = t {
                Some(*s)
            } else {
                None
            }
        })
        .collect();
    for site in foundations(world)
        .into_iter()
        .filter(|s| !building.contains(s))
    {
        if let Some(b) = spare.next() {
            orders.push(CommandKind::Construct {
                units: vec![b],
                site,
            });
        }
    }

    // What the next age and the plan's buildings still to raise cost, whole units.
    let goal = {
        let mut g =
            age::next(&data, now).map_or(sim::Stock::default(), |a| sim::Stock::from_cost(a.cost));
        for (kind, ..) in PLAN.iter().filter(|(kind, _, at, _)| {
            building_of(world, kind).is_none()
                && *at <= age::next(&data, now).map_or(now, |a| a.age)
        }) {
            if let Some(def) = data.buildings.get(*kind) {
                let c = sim::Stock::from_cost(def.cost);
                g.food += c.food;
                g.wood += c.wood;
                g.gold += c.gold;
            }
        }
        g
    };
    // Measured on this second's stock, before the orders below spend from it.
    let held = stock;
    let surplus = |r: Resource| held.whole(r) as i64 - goal.whole(r) as i64;

    // Advance as soon as it can; save for it once only the price is missing.
    let mut saving = false;
    if let Some(next) = age::next(&data, now) {
        let busy = world
            .query::<&ProductionQueue>()
            .get(tc_entity)
            .is_some_and(|q| q.items.iter().any(|j| matches!(j, sim::Job::Advance(_))));
        let price = sim::Stock::from_cost(next.cost);
        if !busy && age::unmet(world, ME, next).is_none() {
            if stock.covers(&price) {
                orders.push(CommandKind::Advance { building: tc });
                stock.pay(&price);
            } else {
                saving = villagers.len() >= SAVE_FROM;
            }
        }
    }

    // The town center trains villagers until there are enough.
    let repeat = world
        .query::<&ProductionQueue>()
        .get(tc_entity)
        .is_some_and(|q| q.repeat);
    let want = villagers.len() < VILLAGERS && !saving;
    if want
        && world
            .query::<&ProductionQueue>()
            .get(tc_entity)
            .is_some_and(|q| q.items.is_empty())
    {
        orders.push(CommandKind::Train {
            building: tc,
            unit: "villager".into(),
        });
    }
    if want != repeat {
        orders.push(CommandKind::Repeat {
            building: tc,
            on: want,
        });
    }

    // A house when the population nears its cap and none is going up.
    let pop = sim::population(world, ME);
    if pop.cap < pop.used + HOUSE_MARGIN
        && pop.cap < data.rules.pop_cap
        && !going_up(world, "house")
    {
        if let Some(b) = spare.next() {
            if let Some(order) = build(world, &data, &mut stock, "house", base, 14.0, b) {
                orders.push(order);
            }
        }
    }

    // The plan's buildings, one going up at a time.
    if !PLAN.iter().any(|(kind, ..)| going_up(world, kind)) {
        let next = PLAN.iter().find(|(kind, need, at, _)| {
            building_of(world, kind).is_none() && villagers.len() >= *need && now >= *at
        });
        if let Some(&(kind, _, _, by)) = next {
            let near = by
                .and_then(|k| node_of_kind(world, k, base))
                .unwrap_or(base);
            let reach = if by.is_some() { 4.0 } else { 14.0 };
            if let Some(b) = spare.next() {
                if let Some(order) = build(world, &data, &mut stock, kind, near, reach, b) {
                    orders.push(order);
                }
            }
        }
    }

    // The age's shares, a quarter of it for what is held beyond the goal.
    let share: Vec<(Resource, f32)> = shares(now)
        .iter()
        .map(|&(r, s)| (r, if surplus(r) > 150 { s * 0.25 } else { s }))
        .collect();

    // Idle villagers to the resource furthest below its share.
    let count = |r: Resource| {
        workers
            .iter()
            .filter(|(_, t, carrying)| works(world, t, *carrying) == Some(r))
            .count() as f32
    };
    let mut working: Vec<(Resource, f32)> = share.iter().map(|&(r, _)| (r, count(r))).collect();
    let total = villagers.len() as f32;
    let mut farming_laid = going_up(world, "farm");
    for unit in sim::worker::idle(world, ME) {
        let Some(&(want, _)) = share.iter().max_by(|a, b| {
            let gap = |(r, s): &(Resource, f32)| {
                s * total - working.iter().find(|w| w.0 == *r).map_or(0.0, |w| w.1)
            };
            gap(a).total_cmp(&gap(b))
        }) else {
            continue;
        };
        let order = match want {
            Resource::Food => match food_node(world, &workers, base) {
                Some(node) => Some(CommandKind::Gather {
                    units: vec![unit],
                    node,
                }),
                None if !farming_laid => {
                    farming_laid = true;
                    build(world, &data, &mut stock, "farm", base, 12.0, unit)
                }
                None => nearest_node(world, &workers, Resource::Wood, base).map(|node| {
                    CommandKind::Gather {
                        units: vec![unit],
                        node,
                    }
                }),
            },
            r => nearest_node(world, &workers, r, base).map(|node| CommandKind::Gather {
                units: vec![unit],
                node,
            }),
        };
        if let Some(order) = order {
            // Seen by the next one's choice this second.
            if let CommandKind::Gather { node, .. } = order {
                workers.push((unit, Task::ToNode(node), None));
            }
            orders.push(order);
            if let Some(w) = working.iter_mut().find(|w| w.0 == want) {
                w.1 += 1.0;
            }
        }
    }

    // One worker a second from the resource furthest over its share to the one furthest under.
    let gap = |r: Resource| {
        share.iter().find(|s| s.0 == r).map_or(0.0, |s| s.1 * total)
            - working.iter().find(|w| w.0 == r).map_or(0.0, |w| w.1)
    };
    let order = |a: &Resource, b: &Resource| gap(*a).total_cmp(&gap(*b));
    let all = [Resource::Food, Resource::Wood, Resource::Gold];
    if let (Some(under), Some(over)) = (
        all.iter().max_by(|a, b| order(a, b)),
        all.iter().min_by(|a, b| order(a, b)),
    ) {
        if gap(*under) >= 1.0 && gap(*over) <= -1.0 {
            // A worker at the over-share resource's work, not carrying home.
            let mover = workers
                .iter()
                .find(|(_, t, _)| {
                    matches!(t, Task::Gathering(_) | Task::ToNode(_))
                        && works(world, t, None) == Some(*over)
                })
                .map(|w| w.0);
            let target = match under {
                Resource::Food => food_node(world, &workers, base),
                r => nearest_node(world, &workers, *r, base),
            };
            if let (Some(mover), Some(node)) = (mover, target) {
                orders.push(CommandKind::Gather {
                    units: vec![mover],
                    node,
                });
            }
        }
    }

    // Saving with a market: a lot a second of what is short, bought with spare gold, or spare wood
    // sold for gold.
    if saving {
        if let Some((market, entity, _)) = building_of(world, "market") {
            let finished = world.query::<&Construction>().get(entity).is_none();
            let price = |r: Resource| {
                world
                    .get_resource::<sim::Prices>()
                    .map_or(u64::MAX, |p| p.gold(&data.rules.market, ME, r)) as i64
            };
            let short = [Resource::Food, Resource::Wood]
                .into_iter()
                .find(|r| surplus(*r) < 0);
            if let (true, Some(short)) = (finished, short) {
                if surplus(Resource::Gold) >= price(short) {
                    orders.push(CommandKind::Barter {
                        market,
                        resource: short,
                        buy: true,
                    });
                } else if short != Resource::Wood
                    && surplus(Resource::Wood) >= i64::from(data.rules.market.lot)
                {
                    orders.push(CommandKind::Barter {
                        market,
                        resource: Resource::Wood,
                        buy: false,
                    });
                }
            }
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

/// The resource a worker's task is about: the node it goes to or works, or what it carries home.
fn works(world: &World, task: &Task, carrying: Option<Resource>) -> Option<Resource> {
    match task {
        Task::ToNode(n) | Task::Gathering(n) => node(world, *n).map(|(r, _)| r.resource),
        Task::ToDrop { .. } => carrying,
        _ => None,
    }
}

fn node(world: &World, id: SimId) -> Option<(SimResource, Vec3)> {
    let e = world.get_resource::<SimIndex>()?.entity(id)?;
    world
        .query::<(&SimResource, &Transform)>()
        .get(e)
        .map(|(r, t)| (r.clone(), t.position))
}

/// How many villagers work one bush, deer or tree at most; a mine takes [`PER_MINE`].
const PER_NODE: usize = 2;
const PER_MINE: usize = 6;

/// How many of `worked` (the nodes workers go to or work) are `node`.
fn on(worked: &[SimId], node: SimId) -> usize {
    worked.iter().filter(|w| **w == node).count()
}

fn worked(workers: &[(SimId, Task, Option<Resource>)]) -> Vec<SimId> {
    workers
        .iter()
        .filter_map(|(_, t, _)| {
            if let Task::ToNode(n) | Task::Gathering(n) = t {
                Some(*n)
            } else {
                None
            }
        })
        .collect()
}

/// Food to send a villager to: a field of its own nobody works, else the nearest wild food within
/// [`WILD_FOOD`] of the town center.
fn food_node(
    world: &World,
    workers: &[(SimId, Task, Option<Resource>)],
    base: Vec3,
) -> Option<SimId> {
    let worked = worked(workers);
    let index = world.get_resource::<SimIndex>()?;
    let nodes = world.query::<(&SimResource, &Transform)>();
    let mine: Option<SimId> = index.iter().find_map(|(id, e)| {
        nodes
            .get(e)
            .filter(|(r, _)| r.farm.is_some_and(|f| f.1 == ME) && !worked.contains(&id))
            .map(|_| id)
    });
    mine.or_else(|| {
        index
            .iter()
            .filter_map(|(id, e)| {
                nodes
                    .get(e)
                    .filter(|(r, _)| r.resource == Resource::Food && r.farm.is_none())
                    .map(|(_, t)| (id, t.position.distance(base)))
            })
            .filter(|(id, d)| *d <= WILD_FOOD && on(&worked, *id) < PER_NODE)
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
            .map(|(id, _)| id)
    })
}

/// A `Build` order for `kind` on free ground within `reach` of `near` (a ring at a time, from
/// close), by `builder`, paid out of `stock` — `None` when it cannot be paid for or nothing is free.
fn build(
    world: &World,
    data: &GameData,
    stock: &mut sim::Stock,
    kind: &str,
    near: Vec3,
    reach: f32,
    builder: SimId,
) -> Option<CommandKind> {
    // Every building inside the main stock's radius: a drop-off out of it would keep what it is
    // brought instead of paying for the next age.
    let (_, _, base) = building_of(world, "town_center")?;
    let within = data.rules.main_radius - 4.0;
    let def = data.buildings.get(kind)?;
    let price = sim::Stock::from_cost(def.cost);
    if !stock.covers(&price) {
        return None;
    }
    let (w, d) = def.footprint?;
    // A cell of room on every side, so paths stay open.
    let size = (
        (w / CELL_SIZE).round() as u32 + 2,
        (d / CELL_SIZE).round() as u32 + 2,
    );
    let grid = world.get_resource::<PlacementGrid>()?;
    let spot = (0..8).find_map(|ring| {
        let r = reach + ring as f32 * 3.0;
        (0..16).find_map(|k| {
            let angle = (k as f32 * 22.5).to_radians();
            let at = Vec2::new(near.x + r * angle.cos(), near.z + r * angle.sin());
            let cells = grid.footprint_at(Vec3::new(at.x, 0.0, at.y), size);
            let spot = centre(&grid, cells);
            (grid.is_free(cells) && Vec2::new(base.x, base.z).distance(spot) <= within)
                .then_some(spot)
        })
    })?;
    stock.pay(&price);
    Some(CommandKind::Build {
        units: vec![builder],
        building: kind.to_string(),
        at: spot,
    })
}

fn centre(grid: &PlacementGrid, cells: CellRect) -> Vec2 {
    let c = grid.centre_of(cells);
    Vec2::new(c.x, c.z)
}

/// My building of `kind`, finished or going up: its id, entity and place.
fn building_of(world: &World, kind: &str) -> Option<(SimId, Entity, Vec3)> {
    let index = world.get_resource::<SimIndex>()?;
    let buildings = world.query::<(&SimBuilding, &Transform)>();
    let found = index.iter().find_map(|(id, e)| {
        buildings
            .get(e)
            .filter(|(b, _)| b.owner == ME && b.kind == kind)
            .map(|(_, t)| (id, e, t.position))
    });
    found
}

/// Whether a foundation of my `kind` is going up.
fn going_up(world: &World, kind: &str) -> bool {
    world
        .query::<(&SimBuilding, &Construction)>()
        .iter()
        .any(|(b, _)| b.owner == ME && b.kind == kind)
}

fn foundations(world: &World) -> Vec<SimId> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let sites = world.query::<(&SimBuilding, &Construction)>();
    index
        .iter()
        .filter(|(_, e)| sites.get(*e).is_some_and(|(b, _)| b.owner == ME))
        .map(|(id, _)| id)
        .collect()
}

fn units_of(world: &World, kind: &str) -> Vec<SimId> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let units = world.query::<&SimUnit>();
    index
        .iter()
        .filter(|(_, e)| {
            units
                .get(*e)
                .is_some_and(|u| u.owner == ME && u.kind == kind)
        })
        .map(|(id, _)| id)
        .collect()
}

/// The node of `resource` I may work nearest `from` that is not full of workers, ties by id.
fn nearest_node(
    world: &World,
    workers: &[(SimId, Task, Option<Resource>)],
    resource: Resource,
    from: Vec3,
) -> Option<SimId> {
    let worked = worked(workers);
    let index = world.get_resource::<SimIndex>()?;
    let nodes = world.query::<(&SimResource, &Transform)>();
    index
        .iter()
        .filter_map(|(id, e)| {
            nodes
                .get(e)
                .filter(|(n, _)| n.resource == resource && n.farm.is_none_or(|f| f.1 == ME))
                .map(|(n, t)| (id, n.resource, t.position.distance(from)))
        })
        .filter(|(id, r, d)| {
            *d <= REACH
                && on(&worked, *id)
                    < if *r == Resource::Gold {
                        PER_MINE
                    } else {
                        PER_NODE
                    }
        })
        .map(|(id, _, d)| (id, d))
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|(id, _)| id)
}

/// Where the nearest node of `kind` to `from` stands.
fn node_of_kind(world: &World, kind: &str, from: Vec3) -> Option<Vec3> {
    let index = world.get_resource::<SimIndex>()?;
    let nodes = world.query::<(&SimResource, &Transform)>();
    index
        .iter()
        .filter_map(|(id, e)| {
            nodes
                .get(e)
                .filter(|(n, _)| n.kind == kind)
                .map(|(_, t)| (id, t.position))
        })
        .min_by(|a, b| {
            a.1.distance(from)
                .total_cmp(&b.1.distance(from))
                .then(a.0.cmp(&b.0))
        })
        .map(|(_, at)| at)
}
