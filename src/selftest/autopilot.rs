//! A scripted first player for the 10-minute match (`--test`'s ninth check): once a second it looks
//! at its base and gives the orders a careful beginner would — through the command queue, as any
//! player or AI does. Villagers gather whichever of food and wood is lower; the town center trains
//! villagers until there are [`VILLAGERS`]; a house goes up when the population nears its cap; a
//! barracks at [`BARRACKS_AT`] seconds, which then trains militia without end; the militia wait in
//! front of the town center, defensive, and go for any enemy that comes within [`ALARM`] of it.
//! Builders are taken from the villagers not already building, and a foundation left without one
//! gets one.

use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use crate::data::{GameData, Resource};
use crate::grid::CELL_SIZE;
use crate::sim::{
    self, Command, CommandKind, CommandQueue, Construction, PlayerId, ProductionQueue, SimBuilding,
    SimClock, SimId, SimIndex, SimResource, SimUnit, Stocks,
};

/// Who it plays.
const ME: PlayerId = PlayerId(0);
/// How many villagers it trains.
const VILLAGERS: usize = 14;
/// When it builds its barracks, seconds.
const BARRACKS_AT: f32 = 100.0;
/// How close to the population cap it builds a house.
const HOUSE_MARGIN: u32 = 3;
/// An enemy this close to the town center, metres, brings out the militia.
const ALARM: f32 = 25.0;

/// The step it last thought at (a resource): a step lasts several frames.
struct LastThought(u64);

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
    let Some(base) = building_of(world, "town_center").map(|(_, _, at)| at) else {
        return;
    };
    let mut orders: Vec<CommandKind> = Vec::new();
    let stock = world
        .get_resource::<Stocks>()
        .and_then(|s| s.0.get(&ME).copied())
        .unwrap_or_default();
    let villagers = units_of(world, "villager");
    // Builders come from the villagers who are not building already.
    let free: Vec<SimId> = {
        let index = world.get_resource::<SimIndex>();
        let workers = world.query::<&sim::Worker>();
        villagers
            .iter()
            .copied()
            .filter(|id| {
                index
                    .as_ref()
                    .and_then(|i| i.entity(*id))
                    .and_then(|e| workers.get(e))
                    .is_some_and(|w| !matches!(w.task, sim::Task::Build(_)))
            })
            .collect()
    };

    // A foundation nobody is building gets a builder.
    let unattended: Vec<SimId> = {
        let index = world.get_resource::<SimIndex>();
        let sites = world.query::<(&SimBuilding, &Construction)>();
        let building: Vec<SimId> = world
            .query::<&sim::Worker>()
            .iter()
            .filter_map(|w| {
                if let sim::Task::Build(s) = w.task {
                    Some(s)
                } else {
                    None
                }
            })
            .collect();
        index
            .map(|i| {
                i.iter()
                    .filter(|(id, e)| {
                        sites.get(*e).is_some_and(|(b, _)| b.owner == ME) && !building.contains(id)
                    })
                    .map(|(id, _)| id)
                    .collect()
            })
            .unwrap_or_default()
    };
    for (site, builder) in unattended.iter().zip(free.iter().rev()) {
        orders.push(CommandKind::Construct {
            units: vec![*builder],
            site: *site,
        });
    }

    // An enemy near the town center: every militia goes for the nearest one.
    if let Some(enemy) = nearest_enemy(world, base, ALARM) {
        let militia = units_of(world, "militia");
        if !militia.is_empty() {
            orders.push(CommandKind::Attack {
                units: militia,
                target: enemy,
            });
        }
    }

    // Idle villagers to whichever of food and wood is lower.
    let idle = sim::worker::idle(world, ME);
    for (i, unit) in idle.iter().enumerate() {
        let wants_food =
            (stock.whole(Resource::Food) <= stock.whole(Resource::Wood)) == (i % 2 == 0);
        let node = nearest_node(
            world,
            if wants_food {
                Resource::Food
            } else {
                Resource::Wood
            },
            base,
        )
        .or_else(|| {
            nearest_node(
                world,
                if wants_food {
                    Resource::Wood
                } else {
                    Resource::Food
                },
                base,
            )
        });
        if let Some(node) = node {
            orders.push(CommandKind::Gather {
                units: vec![*unit],
                node,
            });
        }
    }

    // The town center trains villagers until there are enough.
    if let Some((tc, entity, _)) = building_of(world, "town_center") {
        let repeat = world
            .query::<&ProductionQueue>()
            .get(entity)
            .is_some_and(|q| q.repeat);
        let want = villagers.len() < VILLAGERS;
        if want
            && world
                .query::<&ProductionQueue>()
                .get(entity)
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
    }

    // A house when the population nears its cap and none is going up.
    let pop = sim::population(world, ME);
    let building_now = |kind: &str| {
        world
            .query::<(&SimBuilding, &Construction)>()
            .iter()
            .any(|(b, _)| b.owner == ME && b.kind == kind)
    };
    if pop.cap < pop.used + HOUSE_MARGIN
        && pop.cap
            < world
                .get_resource::<GameData>()
                .map_or(0, |d| d.rules.pop_cap)
        && !building_now("house")
    {
        if let Some(order) = build(world, "house", base, &free, 1) {
            orders.push(order);
        }
    }

    // A barracks, then militia without end, waiting in front of the town center.
    let seconds = step as f32 / sim::HZ as f32;
    match building_of(world, "barracks") {
        None if seconds >= BARRACKS_AT => {
            if let Some(order) = build(world, "barracks", base, &free, 2) {
                orders.push(order);
            }
        }
        Some((barracks, entity, _)) if world.query::<&Construction>().get(entity).is_none() => {
            let q = world
                .query::<&ProductionQueue>()
                .get(entity)
                .cloned()
                .unwrap_or_default();
            if q.items.is_empty() && !q.repeat {
                let ahead = sim::Scenario::facing(Vec2::new(base.x, base.z));
                let post = Vec2::new(base.x, base.z) + ahead * 12.0;
                orders.push(CommandKind::SetRally {
                    buildings: vec![barracks],
                    rally: sim::Rally::Ground(post),
                });
                orders.push(CommandKind::Train {
                    building: barracks,
                    unit: "militia".into(),
                });
                orders.push(CommandKind::Repeat {
                    building: barracks,
                    on: true,
                });
            }
        }
        _ => {}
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

/// A `Build` order for `kind` on free ground near `base`, by `builders` villagers — `None` when it
/// cannot be paid for or no spot is free.
fn build(
    world: &World,
    kind: &str,
    base: Vec3,
    villagers: &[SimId],
    builders: usize,
) -> Option<CommandKind> {
    let data = world.get_resource::<GameData>()?;
    let def = data.buildings.get(kind)?;
    let stock = world.get_resource::<Stocks>()?.0.get(&ME).copied()?;
    if !stock.covers(&sim::Stock::from_cost(def.cost)) || villagers.is_empty() {
        return None;
    }
    let (w, d) = def.footprint?;
    let size = (
        (w / CELL_SIZE).round() as u32 + 2,
        (d / CELL_SIZE).round() as u32 + 2,
    );
    let grid = world.get_resource::<PlacementGrid>()?;
    // Rings around the town center, behind it first (away from the map's centre and the waves);
    // the footprint must be free with a cell of room on every side, so paths stay open.
    let away = -sim::Scenario::facing(Vec2::new(base.x, base.z));
    let spot = [14.0f32, 18.0, 22.0, 26.0].iter().find_map(|&r| {
        (0..12).find_map(|k| {
            let angle = (k as f32 * 30.0).to_radians();
            let dir = Vec2::new(
                away.x * angle.cos() - away.y * angle.sin(),
                away.x * angle.sin() + away.y * angle.cos(),
            );
            let at = Vec2::new(base.x, base.z) + dir * r;
            let cells = grid.footprint_at(Vec3::new(at.x, 0.0, at.y), size);
            grid.is_free(cells).then(|| centre(&grid, cells))
        })
    })?;
    Some(CommandKind::Build {
        units: villagers.iter().take(builders).copied().collect(),
        building: kind.to_string(),
        at: spot,
    })
}

fn centre(grid: &PlacementGrid, cells: CellRect) -> Vec2 {
    let c = grid.centre_of(cells);
    Vec2::new(c.x, c.z)
}

/// My building of `kind`: its id, entity and place.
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

/// The node of `resource` nearest `from`, ties by id.
fn nearest_node(world: &World, resource: Resource, from: Vec3) -> Option<SimId> {
    let index = world.get_resource::<SimIndex>()?;
    let nodes = world.query::<(&SimResource, &Transform)>();
    index
        .iter()
        .filter_map(|(id, e)| {
            nodes
                .get(e)
                .filter(|(n, _)| n.resource == resource)
                .map(|(_, t)| (id, t.position.distance(from)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|(id, _)| id)
}

/// The enemy unit nearest `at` within `radius`, ties by id.
fn nearest_enemy(world: &World, at: Vec3, radius: f32) -> Option<SimId> {
    let index = world.get_resource::<SimIndex>()?;
    let units = world.query::<(&SimUnit, &Transform)>();
    index
        .iter()
        .filter_map(|(id, e)| {
            units
                .get(e)
                .filter(|(u, _)| u.owner != ME)
                .map(|(_, t)| (id, t.position.distance(at)))
        })
        .filter(|(_, d)| *d <= radius)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|(id, _)| id)
}
