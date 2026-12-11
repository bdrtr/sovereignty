//! Gathering: a worker walks to a node, takes from it at the node's rate until its hands are full
//! or the node is empty, carries the load to the nearest finished building that accepts it, and
//! goes back (design document, section 2).
//!
//! An animal on its feet (a deer, `super::animal`) is hunted first: the worker runs it down and
//! strikes it, each blow sending it running, until it falls; then it is gathered as any node.
//!
//! Fish lie on the water and are worked by boats alone, which carry their catch to a building on
//! the shore (a harbour); a villager works the land's nodes and drops off at any building that
//! takes the load.
//!
//! Workers sent to a node together spread over the clump around it ([`spread`]): one to a node
//! while there are free ones, the least worked first (the owner's wish, 2026-12-09: "tek ağaca
//! odaklanmamalı, o öbekteki tüm ağaçlara yayılmalı; birbirine takılıp durmamalı"). At a node, a
//! worker does not take the spot another already works from.
//!
//! When a node runs out the worker finds the next one itself: the least worked, then the nearest,
//! of the same kind within [`NEXT_NODE_RADIUS`] of the old one, else the one of that kind nearest its drop-off in a region
//! its owner holds — on foot, only one it can walk to ([`super::reach`]): not across the sea or a
//! river with no way over. With none, it stands idle, and is counted so.
//! Every "nearest" breaks ties by id, so the choice is the same on every machine.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::building::{SimBuilding, STAND_OFF};
use super::construction::Construction;
use super::ids::{SimId, SimIndex};
use super::resource::{self, SimResource};
use super::unit::SimUnit;
use super::worker::{position, set_task, standing, walk, Task, Worker, AT_SPOT};
use super::PlayerId;
use crate::data::Resource;

/// Where a worker looks for the next node of the same kind when one runs out, metres
/// (design document, section 2: "8 m içindeki aynı tür kaynağa geçer").
pub const NEXT_NODE_RADIUS: f32 = 8.0;

/// How far around the node they were sent to workers sent together spread, metres: as far as a
/// worker looks for the next node (the clump's).
pub const SPREAD_RADIUS: f32 = NEXT_NODE_RADIUS;

/// Where each of `workers`, sent by `owner` to `node` together, goes: the nodes of its kind within
/// [`SPREAD_RADIUS`] of it that `owner` may work, each in turn — the one with the fewest workers
/// (those already there, and those sent now), the one clicked first among equals, then the nearest
/// it — taken by the nearest worker not yet sent that can walk to it. So a few workers take a
/// node each, and a crowd larger than the clump doubles up evenly. Ties by id.
pub(super) fn spread(
    world: &World,
    owner: PlayerId,
    node: SimId,
    workers: &[Entity],
) -> Vec<(Entity, SimId)> {
    let Some((kind, at)) = node_kind_at(world, node) else {
        return workers.iter().map(|&e| (e, node)).collect();
    };
    let busy = worked(world, workers);
    let mut nodes: Vec<(SimId, Vec3, u32)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return Vec::new();
        };
        let all = world.query::<(&SimResource, &Transform)>();
        index
            .iter()
            .filter_map(|(id, e)| {
                all.get(e)
                    .filter(|(n, t)| {
                        n.kind == kind
                            && n.open_to(owner)
                            && t.position.distance(at) <= SPREAD_RADIUS
                    })
                    .map(|(_, t)| (id, t.position, busy.get(&id).copied().unwrap_or(0)))
            })
            .collect()
    };
    nodes.sort_by(|a, b| {
        (a.0 != node)
            .cmp(&(b.0 != node))
            .then(a.1.distance(at).total_cmp(&b.1.distance(at)))
            .then(a.0.cmp(&b.0))
    });
    let ids = world.query::<&SimUnit>();
    let mut left: Vec<(Entity, SimId, Vec3)> = workers
        .iter()
        .filter_map(|&e| Some((e, ids.get(e)?.id, position(world, e))))
        .collect();
    left.sort_by_key(|w| w.1);
    let mut sent = Vec::with_capacity(left.len());
    while !left.is_empty() {
        // The least worked node (in the order above), and the nearest worker that gets there.
        let Some(i) = (0..nodes.len()).min_by_key(|&i| (nodes[i].2, i)) else {
            break;
        };
        let to = nodes[i].1;
        let nearest = left
            .iter()
            .enumerate()
            .filter(|(_, w)| super::reach::can_get_to(world, w.0, to))
            .min_by(|a, b| {
                a.1 .2
                    .distance(to)
                    .total_cmp(&b.1 .2.distance(to))
                    .then(a.1 .1.cmp(&b.1 .1))
            })
            .map(|(j, _)| j);
        match nearest {
            Some(j) => {
                sent.push((left.remove(j).0, nodes[i].0));
                nodes[i].2 += 1;
            }
            None => {
                nodes.remove(i);
            }
        }
    }
    // Any no node around could take: to the one clicked, as one alone would go.
    sent.extend(left.into_iter().map(|w| (w.0, node)));
    sent
}

/// A node's kind and where it stands.
fn node_kind_at(world: &World, node: SimId) -> Option<(String, Vec3)> {
    let entity = world.get_resource::<SimIndex>()?.entity(node)?;
    world
        .query::<(&SimResource, &Transform)>()
        .get(entity)
        .map(|(n, t)| (n.kind.clone(), t.position))
}

/// How many workers, `but` these, each node has: walking to it, working it, or carrying from it.
fn worked(world: &World, but: &[Entity]) -> BTreeMap<SimId, u32> {
    let mut count = BTreeMap::new();
    for (e, w) in world.query::<(Entity, &Worker)>().iter() {
        if let (Task::ToNode(n) | Task::Gathering(n) | Task::ToDrop { node: Some(n) }, false) =
            (&w.task, but.contains(&e))
        {
            *count.entry(*n).or_insert(0) += 1;
        }
    }
    count
}

/// Where the other workers working `node` stand.
fn held_spots(world: &World, node: SimId, unit: Entity) -> Vec<Vec3> {
    let places = world.query::<&Transform>();
    world
        .query::<(Entity, &Worker)>()
        .iter()
        .filter(|(e, w)| *e != unit && w.task == Task::Gathering(node))
        .filter_map(|(e, _)| places.get(e).map(|t| t.position))
        .collect()
}

/// Whether `unit`, a worker, can work `node`: a boat the water's, anyone else the land's.
pub(super) fn can_work(world: &World, unit: Entity, node: SimId) -> bool {
    let afloat = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(node))
        .and_then(|e| world.query::<&SimResource>().get(e).map(|n| n.afloat));
    afloat.is_some_and(|a| a == super::combat::afloat(world, unit))
}

/// Sends a worker to gather `node`, walking there, if it [can work](can_work) it. Done by the
/// `Gather` command.
pub(super) fn assign(world: &mut World, unit: Entity, node: SimId) {
    if can_work(world, unit, node) {
        go_to_node(world, unit, node);
    }
}

/// Walks a worker to `node` and remembers what it is going for: if the node is gone before the
/// worker gets there (another emptied it), it looks for the next of that kind around it.
fn go_to_node(world: &mut World, unit: Entity, node: SimId) {
    let Some(target) = node_approach(world, unit, node) else {
        return next_node(world, unit);
    };
    let kind = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(node))
        .and_then(|e| {
            world
                .query::<(&SimResource, &Transform)>()
                .get(e)
                .map(|(n, t)| (n.kind.clone(), t.position))
        });
    if let (Some(kind), Some(mut w)) = (kind, world.query_mut::<&mut Worker>().get_mut(unit)) {
        w.last_node = Some(kind);
    }
    set_task(world, unit, Task::ToNode(node));
    walk(world, unit, target);
}

pub(super) fn to_node(world: &mut World, unit: Entity, node: SimId) {
    // An animal on its feet is run down and struck down before it is cut up.
    if let Some(prey) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(node))
        .filter(|&e| super::animal::alive(world, e))
    {
        return hunt(world, unit, prey);
    }
    let Some(spot) = node_approach(world, unit, node) else {
        return next_node(world, unit);
    };
    // At work once near its spot, but still walking on to it: stopped there, it worked up to two
    // metres off (playtest, 2026-11-30); held short by a crowd, it works where it is held.
    if position(world, unit).distance(spot) <= AT_SPOT {
        set_task(world, unit, Task::Gathering(node));
    } else if standing(world, unit) {
        // Pushed off its way, or its spot changed (a neighbouring node ran out): walk on.
        walk(world, unit, spot);
    }
}

/// How far beyond an animal's edge a hunter strikes it from, metres: a villager's arm and spear.
const STRIKE_REACH: f32 = 1.0;
/// How far the animal may get from where its hunter is walking before the hunter turns after it,
/// metres.
const RETARGET: f32 = 1.0;

/// A worker after animal `prey`: within reach it strikes it whenever its arm is ready (its attack,
/// as its owner has researched it — the blow sends the animal running, or fells it); out of reach
/// it walks after it, turning as the animal runs. A worker that cannot strike stands.
fn hunt(world: &mut World, unit: Entity, prey: Entity) {
    let Some((at, radius)) = world
        .query::<(&SimResource, &Transform)>()
        .get(prey)
        .map(|(n, t)| (t.position, n.radius))
    else {
        return;
    };
    let from = position(world, unit);
    if Vec2::new(from.x - at.x, from.z - at.z).length() > radius + STRIKE_REACH {
        let goal = at
            + Vec3::new(from.x - at.x, 0.0, from.z - at.z).normalize_or(Vec3::Z)
                * (radius + STRIKE_REACH * 0.5);
        let heading = world
            .query::<&gizmo::ai::NavAgent>()
            .get(unit)
            .and_then(|a| a.target);
        if heading.is_none_or(|h| h.distance(goal) > RETARGET) {
            walk(world, unit, goal);
        }
        return;
    }
    super::worker::stop(world, unit);
    let ready = world
        .query::<&super::combat::Combat>()
        .get(unit)
        .map(|c| c.cooldown == 0);
    let attack = world.query::<&SimUnit>().get(unit).and_then(|u| {
        let data = world.get_resource::<crate::data::GameData>()?;
        super::combat::attack_of(world, u.owner, data.unit(&u.kind)?)
    });
    let (Some(ready), Some(attack)) = (ready, attack) else {
        let id = world.query::<&SimUnit>().get(unit).map(|u| u.id.0);
        tracing::debug!(unit = ?id, "a worker with no blow to strike with cannot hunt");
        return set_task(world, unit, Task::Idle);
    };
    if !ready {
        return;
    }
    super::animal::strike(world, prey, from, attack.damage);
    if let Some(mut c) = world
        .query_mut::<&mut super::combat::Combat>()
        .get_mut(unit)
    {
        c.cooldown = ((attack.interval * super::HZ as f32).round() as u32).max(1);
    }
}

pub(super) fn gathering(world: &mut World, unit: Entity, node: SimId) {
    let Some(entity) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(node))
    else {
        return next_node(world, unit);
    };
    let Some((owner, tags)) = world
        .query::<&SimUnit>()
        .get(unit)
        .map(|u| u.owner)
        .zip(unit_tags(world, unit))
    else {
        return;
    };
    let Some((resource, rate, kind, at)) = world
        .query::<(&SimResource, &Transform)>()
        .get(entity)
        .map(|(n, t)| {
            (
                n.resource,
                super::region::fishing(
                    world,
                    owner,
                    &n.kind,
                    t.position,
                    super::modifiers::gather_rate(world, owner, &tags, n),
                ),
                n.kind.clone(),
                t.position,
            )
        })
    else {
        return next_node(world, unit);
    };
    let (capacity, carried) = {
        let Some(w) = world
            .query::<&Worker>()
            .get(unit)
            .map(|w| (w.capacity, w.carrying))
        else {
            return;
        };
        // A load of another resource is dropped where the worker stands.
        (
            w.0 + super::modifiers::extra_carry(world, owner, &tags),
            w.1.filter(|(r, _)| *r == resource).map_or(0, |(_, m)| m),
        )
    };
    let taken = resource::take(world, entity, rate.min(capacity - carried));
    let full = carried + taken >= capacity;
    let emptied = world.live(entity).is_none();
    if let Some(mut w) = world.query_mut::<&mut Worker>().get_mut(unit) {
        w.carrying = Some((resource, carried + taken));
        w.last_node = Some((kind, at));
    }
    if full || emptied {
        set_task(
            world,
            unit,
            Task::ToDrop {
                node: (!emptied).then_some(node),
            },
        );
        head_for_drop_off(world, unit);
    }
}

pub(super) fn to_drop(world: &mut World, unit: Entity, node: Option<SimId>) {
    let Some((owner, resource, load)) = load_of(world, unit) else {
        // Nothing to unload: straight back to work.
        return resume(world, unit, node);
    };
    let at = position(world, unit);
    let afloat = super::combat::afloat(world, unit);
    let Some((_, centre, building)) = nearest_drop_off(world, owner, resource, at, unit) else {
        tracing::debug!(
            owner = owner.0,
            ?resource,
            "no building accepts this load; the worker waits"
        );
        return set_task(world, unit, Task::Idle);
    };
    // A boat stops on the water before the pier, a cell farther out.
    let slack = if afloat { crate::grid::CELL_SIZE } else { 0.0 };
    if building.distance_to(centre, at) <= STAND_OFF + AT_SPOT + slack {
        // Into the main stock, or the building's store; a full store keeps the worker waiting.
        let Some(entity) = world
            .get_resource::<SimIndex>()
            .and_then(|i| i.entity(building.id))
        else {
            return;
        };
        if !super::depot::deliver(world, owner, entity, resource, load) {
            return;
        }
        super::stats::gathered(world, owner, resource, load);
        if let Some(mut w) = world.query_mut::<&mut Worker>().get_mut(unit) {
            w.carrying = None;
        }
        resume(world, unit, node);
    } else if standing(world, unit) {
        // Pushed off its way, or a nearer drop-off has been finished since it set out.
        walk(world, unit, building.stand_spot(centre, at));
    }
}

/// Back to `node` after unloading, or on to the next one if it is gone.
fn resume(world: &mut World, unit: Entity, node: Option<SimId>) {
    match node {
        Some(n) => go_to_node(world, unit, n),
        None => next_node(world, unit),
    }
}

/// The node ran out (or vanished): the nearest of the same kind within [`NEXT_NODE_RADIUS`] of it,
/// else the one of that kind nearest the worker's drop-off in a region its owner holds — of those
/// it can get to; else nothing to do.
fn next_node(world: &mut World, unit: Entity) {
    let Some((kind, was)) = world
        .query::<&Worker>()
        .get(unit)
        .and_then(|w| w.last_node.clone())
    else {
        return set_task(world, unit, Task::Idle);
    };
    let Some(owner) = world.query::<&SimUnit>().get(unit).map(|u| u.owner) else {
        return;
    };
    let afloat = super::combat::afloat(world, unit);
    let candidates: Vec<(SimId, Vec3)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let nodes = world.query::<(&SimResource, &Transform)>();
        index
            .iter()
            .filter_map(|(id, e)| {
                nodes
                    .get(e)
                    .filter(|(n, _)| n.kind == kind && n.open_to(owner))
                    .map(|(_, t)| (id, t.position))
            })
            // Only what it can get to: not a node across the sea or the river, nor fish in a lake.
            .filter(|(_, at)| super::reach::can_get_to(world, unit, *at))
            .collect()
    };
    // Around the old one, the least worked first: workers who emptied a clump's nodes together do
    // not all go for the same next one.
    let busy = worked(world, &[unit]);
    let near = candidates
        .iter()
        .copied()
        .filter(|(_, at)| at.distance(was) <= NEXT_NODE_RADIUS)
        .min_by(|a, b| {
            busy.get(&a.0)
                .cmp(&busy.get(&b.0))
                .then(a.1.distance(was).total_cmp(&b.1.distance(was)))
                .then(a.0.cmp(&b.0))
        });
    let next = near.or_else(|| {
        let resource = world.query::<&Worker>().get(unit)?.carrying.map(|(r, _)| r);
        let home = resource
            .and_then(|r| nearest_drop_off(world, owner, r, was, unit))
            .map(|(_, c, _)| c)
            .unwrap_or(was);
        // Farther out, on foot, only in its owner's own regions: not into a rival's base, where it
        // would be cut down (the owner's limit on the design document's rule, 2026-12-08).
        let regions = world.get_resource::<super::region::Regions>();
        let held = |at: Vec3| {
            afloat
                || regions.as_ref().is_none_or(|r| {
                    r.at(Vec2::new(at.x, at.z))
                        .is_some_and(|id| r.get(id).owner == Some(owner))
                })
        };
        candidates
            .iter()
            .copied()
            .filter(|(_, at)| held(*at))
            .min_by(|a, b| {
                a.1.distance(home)
                    .total_cmp(&b.1.distance(home))
                    .then(a.0.cmp(&b.0))
            })
    });
    match next {
        Some((id, _)) => go_to_node(world, unit, id),
        None => set_task(world, unit, Task::Idle),
    }
}

/// [`next_node`], for the tests.
#[cfg(test)]
pub(super) fn next_node_for_test(world: &mut World, unit: Entity) {
    next_node(world, unit);
}

fn head_for_drop_off(world: &mut World, unit: Entity) {
    let Some((owner, resource, _)) = load_of(world, unit) else {
        return;
    };
    let from = position(world, unit);
    if let Some((_, centre, building)) = nearest_drop_off(world, owner, resource, from, unit) {
        walk(world, unit, building.stand_spot(centre, from));
    }
}

/// The owner's finished building nearest `from` that accepts `resource`, by footprint edge distance,
/// ties by id, for `unit` to take its load to — one it can get to before any other (not the camp
/// over the river, with its own bank's farther off), and for a boat only one on the shore. A
/// building still going up takes nothing.
fn nearest_drop_off(
    world: &World,
    owner: PlayerId,
    resource: Resource,
    from: Vec3,
    unit: Entity,
) -> Option<(SimId, Vec3, SimBuilding)> {
    let afloat = super::combat::afloat(world, unit);
    let index = world.get_resource::<SimIndex>()?;
    let data = world.get_resource::<crate::data::GameData>()?;
    let reached = |b: &SimBuilding| !afloat || data.buildings.get(&b.kind).is_some_and(|d| d.shore);
    let buildings = world.query::<(&SimBuilding, &Transform)>();
    let sites = world.query::<&Construction>();
    index
        .iter()
        .filter(|(_, e)| sites.get(*e).is_none())
        .filter_map(|(id, e)| buildings.get(e).map(|(b, t)| (id, t.position, b.clone())))
        .filter(|(_, _, b)| b.owner == owner && b.accepts.contains(&resource) && reached(b))
        .map(|(id, at, b)| {
            let beyond = !super::reach::can_get_to(world, unit, b.stand_spot(at, from));
            (beyond, b.distance_to(at, from), (id, at, b))
        })
        .min_by(|a, b| {
            a.0.cmp(&b.0)
                .then(a.1.total_cmp(&b.1))
                .then(a.2 .0.cmp(&b.2 .0))
        })
        .map(|(_, _, found)| found)
}

/// Where a node stands and its radius.
fn node_spot(world: &World, node: SimId) -> Option<(Vec3, f32)> {
    let entity = world.get_resource::<SimIndex>()?.entity(node)?;
    world
        .query::<(&SimResource, &Transform)>()
        .get(entity)
        .map(|(n, t)| (t.position, n.radius))
}

/// How far beyond a node's edge a worker stands to work it, metres.
const WORK_GAP: f32 = 0.5;
/// How far inside its open cell the work spot stays, metres: past the cell's near edge or corner.
const INSIDE: f32 = 0.15;

/// Where to stand to work a node. A node that blocks paths sits on an obstacle cell, often with
/// more nodes around it (a forest): the worker walks to the open cell beside it nearest the worker
/// — side or corner: preferring side cells crowded a bush's few of them — and stands at that cell's
/// edge toward the node, not its centre (playtest, 2026-11-30: villagers picked berries four metres
/// off the bush). A node that does not block (a deer struck down) is walked up to, on the
/// worker's side.
fn node_approach(world: &World, unit: Entity, node: SimId) -> Option<Vec3> {
    let (at, radius) = node_spot(world, node)?;
    let (blocks, field) = world
        .get_resource::<SimIndex>()?
        .entity(node)
        .and_then(|e| {
            world
                .query::<&SimResource>()
                .get(e)
                .map(|n| (n.blocks, n.farm.is_some()))
        })?;
    let from = position(world, unit);
    if field {
        // A farmer works standing in its field, a little off the middle on its own side.
        let dir = Vec3::new(from.x - at.x, 0.0, from.z - at.z).normalize_or(Vec3::Z);
        return Some(Vec3::new(at.x, 0.0, at.z) + dir * (radius * 0.25));
    }
    // Not a spot another worker already works the node from, while there is a free one.
    let held = held_spots(world, node, unit);
    let free = |spot: &Vec3| {
        !held
            .iter()
            .any(|h| Vec2::new(h.x - spot.x, h.z - spot.z).length() < SPOT_TAKEN)
    };
    let nearest = |spots: Vec<Vec3>| {
        let pick = |s: &[Vec3]| {
            s.iter().copied().min_by(|a, b| {
                a.distance(from)
                    .total_cmp(&b.distance(from))
                    .then(a.x.total_cmp(&b.x))
                    .then(a.z.total_cmp(&b.z))
            })
        };
        let open: Vec<Vec3> = spots.iter().copied().filter(free).collect();
        pick(&open).or_else(|| pick(&spots))
    };
    let around = [
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ];
    if !blocks {
        // On the worker's side, or around it from there.
        let dir = Vec3::new(from.x - at.x, 0.0, from.z - at.z).normalize_or(Vec3::Z);
        let ahead = at + dir * (radius + 0.4);
        if free(&ahead) {
            return Some(ahead);
        }
        return nearest(
            around
                .iter()
                .map(|&(dx, dz)| {
                    at + Vec3::new(dx as f32, 0.0, dz as f32).normalize() * (radius + 0.4)
                })
                .collect(),
        );
    }
    let grid = world.get_resource::<gizmo::ai::NavGrid>()?;
    let cell = grid.world_to_grid(at);
    // From the node's centre toward each open cell: just past the node's edge, but inside the
    // cell — its near edge is half a cell off for a side cell, its corner √2 times that for a
    // corner one. The nearest the worker; ties broken by position, the same everywhere.
    let spots = around
        .iter()
        .map(|&(dx, dz)| {
            (
                (dx, dz),
                gizmo::ai::pathfinding::GridPos::new(cell.x + dx, cell.y, cell.z + dz),
            )
        })
        .filter(|(_, c)| grid.is_walkable(*c))
        .map(|(offset, c)| {
            let open = grid.grid_to_world(c);
            let away = Vec3::new(open.x - at.x, 0.0, open.z - at.z).normalize_or_zero();
            let near_side = crate::grid::CELL_SIZE
                * 0.5
                * if offset.0 != 0 && offset.1 != 0 {
                    std::f32::consts::SQRT_2
                } else {
                    1.0
                };
            let reach = (radius + WORK_GAP).max(near_side + INSIDE);
            Vec3::new(at.x, 0.0, at.z) + away * reach
        })
        .collect();
    nearest(spots)
}

/// How near another worker's place a work spot is taken, metres.
const SPOT_TAKEN: f32 = 0.6;

/// The tags of `unit`'s kind, from its data.
fn unit_tags(world: &World, unit: Entity) -> Option<Vec<String>> {
    let kind = world.query::<&SimUnit>().get(unit)?.kind.clone();
    Some(
        world
            .get_resource::<crate::data::GameData>()?
            .unit(&kind)?
            .tags
            .clone(),
    )
}

fn load_of(world: &World, unit: Entity) -> Option<(PlayerId, Resource, u64)> {
    let owner = world.query::<&SimUnit>().get(unit)?.owner;
    let (resource, load) = world.query::<&Worker>().get(unit)?.carrying?;
    (load > 0).then_some((owner, resource, load))
}
