//! Roads (design document, section 2): tracks and stone roads, laid a cell at a time. A finished
//! piece makes its cell fast ground for every unit on it (`NavGrid::set_speed_world`, each unit by
//! its road affinity), and joins its owner's road network; so do a bridge ([`super::bridge`]), all
//! its cells, and a rail piece — section 2 joins a region to the town center by "kesintisiz yol,
//! ray", road and rail alike.
//!
//! Each step [`index`] sorts every finished drop-off: whether it writes to the main stock (a town
//! center, or within `main_radius` of one: [`Depots::main`], what `depot::is_main` reads), and
//! whether its owner's roads join it to a town center ([`Depots::connected`]: section 2's
//! "connected" depots and regions — the tax and sovereignty bonuses of section 8 build on it). A
//! road does not bring goods home by itself: a depot joined by road keeps its local store, and
//! carts still haul it (section 2's table: an ox cart on a stone road is the point of a road).
//! The network — road cells and drop-offs, joined where they touch — is a `gizmo_rts::Graph`.

use std::collections::{BTreeMap, BTreeSet};

use gizmo::ai::NavGrid;
use gizmo::prelude::*;
use gizmo::rts::{CellRect, Graph, PlacementGrid};

use super::building::{SimBuilding, TOWN_CENTER};
use super::construction::Construction;
use super::ids::{SimId, SimIndex};
use super::PlayerId;
use crate::data::GameData;
use crate::grid::CELL_SIZE;

/// This step's drop-offs, sorted, and how far each player's network reaches (a resource).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Depots {
    /// Those that write to their owner's main stock.
    pub main: BTreeSet<SimId>,
    /// Those their owner's roads join to one of its town centers (town centers included).
    pub connected: BTreeSet<SimId>,
    /// Per player, the road and rail cells joined to one of their town centers.
    pub reached: BTreeMap<PlayerId, BTreeSet<(i32, i32)>>,
}

/// A finished building of a road kind paves its cells: fast ground from now on.
pub(super) fn pave(world: &mut World, building: Entity) {
    let Some((b, at)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return;
    };
    let Some(speed) = world
        .get_resource::<GameData>()
        .and_then(|d| d.buildings.get(&b.kind).and_then(|d| d.ground_speed))
    else {
        return;
    };
    let centres: Vec<Vec3> = {
        let Some(grid) = world.get_resource::<PlacementGrid>() else {
            return;
        };
        cells_of(&grid, &b, at)
            .cells()
            .map(|(x, z)| {
                grid.centre_of(CellRect {
                    x,
                    z,
                    width: 1,
                    depth: 1,
                })
            })
            .collect()
    };
    if let Some(mut nav) = world.get_resource_mut::<NavGrid>() {
        for c in centres {
            nav.set_speed_world(c, speed);
        }
    }
}

fn cells_of(grid: &PlacementGrid, b: &SimBuilding, at: Vec3) -> CellRect {
    grid.footprint_at(
        at,
        (
            (b.footprint.x / CELL_SIZE).round() as u32,
            (b.footprint.y / CELL_SIZE).round() as u32,
        ),
    )
}

/// A node of the road network.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Node {
    /// A finished road piece's cell.
    Road(i32, i32),
    /// A drop-off.
    Depot(SimId),
}

/// Rebuilds [`Depots`]: per player, the drop-offs that are town centers or lie within
/// `main_radius` of one, and those its finished roads join to one.
pub(super) fn index(world: &mut World) {
    let mut main = BTreeSet::new();
    let mut connected = BTreeSet::new();
    let mut reached: BTreeMap<PlayerId, BTreeSet<(i32, i32)>> = BTreeMap::new();
    {
        let (Some(index), Some(data), Some(grid)) = (
            world.get_resource::<SimIndex>(),
            world.get_resource::<GameData>(),
            world.get_resource::<PlacementGrid>(),
        ) else {
            return;
        };
        let radius = data.rules.main_radius;
        let buildings = world.query::<(&SimBuilding, &Transform)>();
        let sites = world.query::<&Construction>();
        // Per player: road cells, and drop-offs with their cells and whether each is a root.
        let mut roads: BTreeMap<PlayerId, BTreeSet<(i32, i32)>> = BTreeMap::new();
        let mut depots: Vec<(PlayerId, SimId, CellRect, Vec3, bool)> = Vec::new();
        for (id, e) in index.iter() {
            let Some((b, t)) = buildings.get(e) else {
                continue;
            };
            if sites.get(e).is_some() {
                continue;
            }
            let def = data.buildings.get(&b.kind);
            // A bridge carries the road over the water; rails join it as a road does.
            if def.is_some_and(|d| d.ground_speed.is_some() || d.span.is_some() || d.rail) {
                roads
                    .entry(b.owner)
                    .or_default()
                    .extend(cells_of(&grid, b, t.position).cells());
            } else if !b.accepts.is_empty() {
                depots.push((
                    b.owner,
                    id,
                    cells_of(&grid, b, t.position),
                    t.position,
                    b.kind == TOWN_CENTER,
                ));
            }
        }
        let players: BTreeSet<PlayerId> = depots.iter().map(|d| d.0).collect();
        let none = BTreeSet::new();
        for player in players {
            let cells = roads.get(&player).unwrap_or(&none);
            let mine: Vec<&(PlayerId, SimId, CellRect, Vec3, bool)> =
                depots.iter().filter(|d| d.0 == player).collect();
            let centres: Vec<Vec3> = mine.iter().filter(|d| d.4).map(|d| d.3).collect();
            // Roots and those near a root.
            for d in &mine {
                if d.4 || centres.iter().any(|c| c.distance(d.3) <= radius) {
                    main.insert(d.1);
                }
                if d.4 {
                    connected.insert(d.1);
                }
            }
            if cells.is_empty() {
                continue;
            }
            // The network: road cells joined side to side; a drop-off joined to every road cell
            // touching a side of its footprint.
            let mut graph: Graph<Node> = Graph::new();
            for &(x, z) in cells {
                graph.add_node(Node::Road(x, z));
                for n in [(x + 1, z), (x, z + 1)] {
                    if cells.contains(&n) {
                        graph.add_edge(Node::Road(x, z), Node::Road(n.0, n.1), 1.0);
                    }
                }
            }
            for d in &mine {
                let r = d.2;
                let rim = (r.x..r.x + r.width as i32)
                    .flat_map(|x| [(x, r.z - 1), (x, r.z + r.depth as i32)])
                    .chain(
                        (r.z..r.z + r.depth as i32)
                            .flat_map(|z| [(r.x - 1, z), (r.x + r.width as i32, z)]),
                    );
                for c in rim.filter(|c| cells.contains(c)) {
                    graph.add_edge(Node::Depot(d.1), Node::Road(c.0, c.1), 1.0);
                }
            }
            for root in mine.iter().filter(|d| d.4) {
                for node in graph.reachable(Node::Depot(root.1)) {
                    match node {
                        Node::Depot(id) => {
                            connected.insert(id);
                        }
                        Node::Road(x, z) => {
                            reached.entry(player).or_default().insert((x, z));
                        }
                    }
                }
            }
        }
    }
    world.insert_resource(Depots {
        main,
        connected,
        reached,
    });
}
