//! Where a computer player raises a building and which node a villager is sent to.

use gizmo::prelude::*;
use gizmo::rts::PlacementGrid;

use super::own::Own;
use crate::data::{GameData, PlanRules, Resource};
use crate::grid::CELL_SIZE;
use crate::sim::{SimId, SimIndex, SimResource, Task};

/// Free ground for a building of `kind` within `reach` of `near`, a ring at a time from close,
/// inside the main stock's radius of its base (a drop-off beyond it would keep what it is brought:
/// an outpost's store is [`spot_out`]'s); `None` when nothing is free.
pub fn spot(
    world: &World,
    data: &GameData,
    own: &Own,
    kind: &str,
    near: Vec2,
    reach: f32,
) -> Option<Vec2> {
    let base = own.base()?;
    let within = data.rules.main_radius - 2.0 * CELL_SIZE;
    free(world, data, kind, near, reach, |spot| {
        base.distance(spot) <= within
    })
}

/// Free ground for a building of `kind` within `reach` of `near`, wherever that is.
pub fn spot_out(
    world: &World,
    data: &GameData,
    kind: &str,
    near: Vec2,
    reach: f32,
) -> Option<Vec2> {
    free(world, data, kind, near, reach, |_| true)
}

/// Room on the shore for a building of `kind` (half its ground wet) nearest `near`, out to
/// `within` metres, a ring of 3 m at a time.
pub fn spot_shore(
    world: &World,
    data: &GameData,
    kind: &str,
    near: Vec2,
    within: f32,
) -> Option<Vec2> {
    let (w, d) = data.buildings.get(kind)?.footprint?;
    let size = (
        (w / CELL_SIZE).round() as u32,
        (d / CELL_SIZE).round() as u32,
    );
    let grid = world.get_resource::<PlacementGrid>()?;
    let rings = (within / 3.0).ceil() as u32;
    (1..=rings).find_map(|ring| {
        let r = ring as f32 * 3.0;
        (0..24).find_map(|k| {
            let angle = (k as f32 * 15.0).to_radians();
            let at = near + Vec2::new(r * angle.cos(), r * angle.sin());
            let cells = grid.footprint_at(Vec3::new(at.x, 0.0, at.y), size);
            let c = grid.centre_of(cells);
            grid.fits(cells, gizmo::rts::Footing::Shore)
                .then_some(Vec2::new(c.x, c.z))
        })
    })
}

fn free(
    world: &World,
    data: &GameData,
    kind: &str,
    near: Vec2,
    reach: f32,
    keep: impl Fn(Vec2) -> bool,
) -> Option<Vec2> {
    let (w, d) = data.buildings.get(kind)?.footprint?;
    // A cell of room on every side, so paths stay open.
    let size = (
        (w / CELL_SIZE).round() as u32 + 2,
        (d / CELL_SIZE).round() as u32 + 2,
    );
    let grid = world.get_resource::<PlacementGrid>()?;
    // Each ring from the side away from the map's middle — behind the base, where it is safe and
    // keeps clear of the way out (an island's shore toward the others) — then a step either side of
    // it in turn: the same choice for every base, however the map turns it. (A ring from the east
    // made one base build toward the middle and the one turned from it toward the edge: 60% of the
    // night's matches to the first seat, 2026-12-08.)
    let ahead = near.try_normalize().unwrap_or(Vec2::Y);
    let first = ahead.y.atan2(ahead.x);
    (0..8).find_map(|ring| {
        let r = reach + ring as f32 * 1.5 * CELL_SIZE;
        (0..16u32).find_map(|k| {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let angle = first + side * (k.div_ceil(2) as f32 * 22.5).to_radians();
            let at = near + Vec2::new(r * angle.cos(), r * angle.sin());
            let cells = grid.footprint_at(Vec3::new(at.x, 0.0, at.y), size);
            let c = grid.centre_of(cells);
            let spot = Vec2::new(c.x, c.z);
            (grid.is_free(cells) && keep(spot)).then_some(spot)
        })
    })
}

/// The nodes its villagers go to or work, one entry a villager.
pub fn worked(own: &Own) -> Vec<SimId> {
    own.villagers
        .iter()
        .filter_map(|v| {
            if let Task::ToNode(n) | Task::Gathering(n) = v.task {
                Some(n)
            } else {
                None
            }
        })
        .collect()
}

/// The nodes of `resource` its villagers may work, `(id, where, kind)`, in index order: the
/// map's on land (fish are boats' work), and its own farms' fields.
fn nodes(world: &World, own: &Own, resource: Resource) -> Vec<(SimId, Vec2, SimResource)> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let afloat = |kind: &str| {
        world
            .get_resource::<GameData>()
            .is_some_and(|d| d.resources.get(kind).is_some_and(|r| r.water.is_some()))
    };
    let nodes = world.query::<(&SimResource, &Transform)>();
    index
        .iter()
        .filter_map(|(id, e)| {
            nodes
                .get(e)
                .filter(|(n, _)| {
                    n.resource == resource
                        && n.farm.is_none_or(|f| f.1 == own.player)
                        && !afloat(&n.kind)
                })
                .map(|(n, t)| (id, Vec2::new(t.position.x, t.position.z), n.clone()))
        })
        .collect()
}

/// The node of `resource` nearest `from` within the rules' reach, or within their logistics'
/// `around` of one of the outposts' stores `around`, with room for one more (their `per_node`
/// workers, `per_mine` on gold), ties by id; for food, a field of its own nobody works first and
/// then wild food within their `wild_food` of `from` only. `worked`: the nodes taken, one entry a
/// worker.
pub fn node_for(
    world: &World,
    own: &Own,
    rules: &PlanRules,
    resource: Resource,
    from: Vec2,
    around: &[Vec2],
    worked: &[SimId],
) -> Option<SimId> {
    let on = |id: SimId| worked.iter().filter(|w| **w == id).count() as u32;
    let all = nodes(world, own, resource);
    if resource == Resource::Food {
        if let Some((id, ..)) = all
            .iter()
            .find(|(id, _, n)| n.farm.is_some() && on(*id) == 0)
        {
            return Some(*id);
        }
    }
    let most = if resource == Resource::Gold {
        rules.per_mine
    } else {
        rules.per_node
    };
    let reach = if resource == Resource::Food {
        rules.wild_food
    } else {
        rules.reach
    };
    let out = |at: Vec2| {
        resource != Resource::Food
            && around
                .iter()
                .any(|s| s.distance(at) <= rules.logistics.around)
    };
    all.iter()
        .filter(|(id, at, n)| {
            n.farm.is_none() && (at.distance(from) <= reach || out(*at)) && on(*id) < most
        })
        .min_by(|a, b| {
            a.1.distance(from)
                .total_cmp(&b.1.distance(from))
                .then(a.0.cmp(&b.0))
        })
        .map(|(id, ..)| *id)
}

/// Where the node nearest `from` within `reach` of a resource a drop-off `accepts` stands: where
/// the drop-off goes (fields and game left out: a mill by the bushes).
pub fn drop_off_near(
    world: &World,
    data: &GameData,
    own: &Own,
    accepts: &[Resource],
    from: Vec2,
    reach: f32,
) -> Option<Vec2> {
    let game = |kind: &str| data.resources.get(kind).is_some_and(|d| d.hunted);
    accepts
        .iter()
        .flat_map(|r| nodes(world, own, *r))
        .filter(|(_, at, n)| n.farm.is_none() && !game(&n.kind) && at.distance(from) <= reach)
        .min_by(|a, b| {
            a.1.distance(from)
                .total_cmp(&b.1.distance(from))
                .then(a.0.cmp(&b.0))
        })
        .map(|(_, at, _)| at)
}
