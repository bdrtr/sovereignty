//! Buildings in the simulation: where they stand and what ground they take. A building still going
//! up carries [`super::construction::Construction`] as well.

use gizmo::ai::NavGrid;
use gizmo::prelude::*;

use gizmo::rts::{CellRect, PlacementGrid};

use super::health::Health;
use super::ids::{SimId, SimIndex};
use super::production::ProductionQueue;
use super::PlayerId;
use crate::data::{BuildingDef, Resource};
use crate::grid::CELL_SIZE;

/// The town center's kind: every player's first building, the root of their roads, what keeps
/// them in the match and their start region theirs.
pub const TOWN_CENTER: &str = "town_center";

/// How far outside a building's footprint a worker is sent to stand — to unload, to build — metres.
pub(super) const STAND_OFF: f32 = 0.6;

/// A building in the simulation, standing on its footprint's centre.
#[derive(Clone, Debug)]
pub struct SimBuilding {
    pub id: SimId,
    pub owner: PlayerId,
    /// Id in `data/buildings.ron`.
    pub kind: String,
    /// Footprint `(x, z)`, metres.
    pub footprint: Vec2,
    /// Resources villagers may drop off here.
    pub accepts: Vec<Resource>,
    /// Whether it blocks paths; a farm does not (units walk over it).
    pub blocks: bool,
    /// A gate: open to its owner's units only.
    pub gate: bool,
}
gizmo::core::impl_component!(SimBuilding);

impl SimBuilding {
    /// How far `point` is from the footprint's edge, metres (0 inside it).
    pub fn distance_to(&self, centre: Vec3, point: Vec3) -> f32 {
        let half = self.footprint * 0.5;
        let d = (Vec2::new(point.x - centre.x, point.z - centre.z).abs() - half).max(Vec2::ZERO);
        d.length()
    }

    /// Where a worker coming from `from` stands at the building: the nearest point of the
    /// footprint, stepped [`STAND_OFF`] out of it.
    pub fn stand_spot(&self, centre: Vec3, from: Vec3) -> Vec3 {
        let half = self.footprint * 0.5 + Vec2::splat(STAND_OFF);
        let local = Vec2::new(from.x - centre.x, from.z - centre.z).clamp(-half, half);
        // From inside the footprint, out through the nearest side.
        let local = if local.abs().cmplt(half).all() {
            let to_x = half.x - local.x.abs();
            let to_z = half.y - local.y.abs();
            if to_x <= to_z {
                Vec2::new(half.x.copysign(local.x), local.y)
            } else {
                Vec2::new(local.x, half.y.copysign(local.y))
            }
        } else {
            local
        };
        Vec3::new(centre.x + local.x, 0.0, centre.z + local.y)
    }
}

/// Why a building cannot stand where it was asked to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// Its data has no footprint.
    NoFootprint,
    /// A building, a tree or the map's edge is in the way, or the ground is not what it needs:
    /// water under a land building, a shore building not half on the water.
    Taken,
}

/// Puts a building of `def` on the ground as near `at` as the grid allows — a footprint covers
/// whole cells, so it snaps (`gizmo_rts::PlacementGrid::footprint_at`) — at full health, marks its
/// cells taken and blocks them for pathfinding.
pub(super) fn spawn(
    world: &mut World,
    def: &BuildingDef,
    owner: PlayerId,
    at: Vec3,
) -> Result<(SimId, Entity), Blocked> {
    spawn_sized(world, def, owner, at, None)
}

/// The same, its footprint `(x, z)` metres `size` where given (a bridge, as long as its crossing)
/// rather than its data's.
pub(super) fn spawn_sized(
    world: &mut World,
    def: &BuildingDef,
    owner: PlayerId,
    at: Vec3,
    size: Option<Vec2>,
) -> Result<(SimId, Entity), Blocked> {
    let (w, d) = size
        .map(|s| (s.x, s.y))
        .or(def.footprint)
        .ok_or(Blocked::NoFootprint)?;
    let size = (
        (w / CELL_SIZE).round() as u32,
        (d / CELL_SIZE).round() as u32,
    );
    let (cells, centre) = {
        let grid = world
            .get_resource::<PlacementGrid>()
            .expect("sim::setup inserts the PlacementGrid");
        let cells = grid.footprint_at(at, size);
        if !grid.fits(cells, def.footing()) {
            return Err(Blocked::Taken);
        }
        (cells, grid.centre_of(cells))
    };
    let id = world
        .get_resource::<SimIndex>()
        .expect("sim::setup inserts the SimIndex")
        .peek();
    let max_hp = super::modifiers::max_hp(world, owner, &def.id).unwrap_or(def.hp);
    let entity = world.spawn_bundle((
        Transform::new(centre),
        GlobalTransform::default(),
        SimBuilding {
            id,
            owner,
            kind: def.id.clone(),
            footprint: Vec2::new(w, d),
            accepts: def.accepts.clone(),
            blocks: !def.walkable && !def.gate,
            gate: def.gate,
        },
        Health::full(max_hp),
    ));
    if world
        .get_resource::<crate::data::GameData>()
        .is_some_and(|d| super::production::has_queue(&d, &def.id))
    {
        world.add_component(entity, ProductionQueue::default());
    }
    if def.gate {
        gate_ground(world, cells, owner, true);
    } else {
        take_ground(world, cells, !def.walkable, true);
    }
    if !def.walkable && !def.gate {
        step_off(world, entity);
    }
    // What stands on the ground levels it; what is walked over lies on it.
    if !def.walkable {
        super::ground::level(world, Vec2::new(centre.x, centre.z), Vec2::new(w, d));
    }
    Ok((
        world
            .get_resource_mut::<SimIndex>()
            .expect("checked above")
            .insert(entity),
        entity,
    ))
}

/// Units standing where a building has just gone down step out of it, through its nearest side:
/// left inside, they would stand in cells no route leaves.
fn step_off(world: &mut World, building: Entity) {
    let Some((b, centre)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return;
    };
    let inside: Vec<(Entity, Vec3)> = world
        .query::<(Entity, &super::unit::SimUnit, &Transform)>()
        .iter()
        .filter(|(_, _, t)| b.distance_to(centre, t.position) == 0.0)
        .map(|(e, _, t)| (e, t.position))
        .collect();
    for (unit, at) in inside {
        let out = b.stand_spot(centre, at);
        if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(unit) {
            t.position = out;
        }
        if let Some(mut prev) = world
            .query_mut::<&mut super::unit::PrevPosition>()
            .get_mut(unit)
        {
            prev.0 = out;
        }
        tracing::debug!(x = out.x, z = out.z, "a unit stepped off a new building");
    }
}

/// Takes (or frees) `cells` from building and makes them a gate open to `owner`'s units (or ground
/// again): the key a unit carries is its owner's ([`gate_key`]).
pub(super) fn gate_ground(world: &mut World, cells: CellRect, owner: PlayerId, taken: bool) {
    let centres: Vec<Vec3> = {
        let Some(mut grid) = world.get_resource_mut::<PlacementGrid>() else {
            return;
        };
        grid.set(cells, taken);
        cells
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
            nav.set_gate_world(c, taken.then_some(gate_key(owner)));
        }
    }
}

/// The key `player`'s units carry: their own gates open to it.
pub fn gate_key(player: PlayerId) -> u32 {
    u32::from(player.0)
}

/// Frees `building`'s ground the way it took it: a gate's, a blocking building's, a farm's.
pub(super) fn free_ground(world: &mut World, b: &SimBuilding, cells: CellRect) {
    if b.gate {
        gate_ground(world, cells, b.owner, false);
    } else {
        take_ground(world, cells, b.blocks, false);
    }
}

/// Takes (or frees) `cells` from building and, when `blocks`, from walking.
pub(super) fn take_ground(world: &mut World, cells: CellRect, blocks: bool, taken: bool) {
    if blocks {
        occupy(world, cells, taken);
    } else if let Some(mut grid) = world.get_resource_mut::<PlacementGrid>() {
        grid.set(cells, taken);
    }
}

/// Marks `cells` taken (or free) on the placement grid and blocks (or frees) them for pathfinding —
/// the one place both grids change together.
pub(super) fn occupy(world: &mut World, cells: CellRect, taken: bool) {
    let centres: Vec<Vec3> = {
        let Some(mut grid) = world.get_resource_mut::<PlacementGrid>() else {
            return;
        };
        grid.set(cells, taken);
        cells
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
            if taken {
                nav.add_obstacle_world(c);
            } else {
                nav.remove_obstacle_world(c);
            }
        }
    }
    super::reach::ground_changed(world);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn house() -> SimBuilding {
        SimBuilding {
            id: SimId(0),
            owner: PlayerId(0),
            kind: "house".into(),
            footprint: Vec2::new(4.0, 4.0),
            accepts: vec![],
            blocks: true,
            gate: false,
        }
    }

    #[test]
    fn distance_is_to_the_footprints_edge() {
        let b = house();
        assert_eq!(b.distance_to(Vec3::ZERO, Vec3::new(1.0, 0.0, 1.0)), 0.0);
        assert!((b.distance_to(Vec3::ZERO, Vec3::new(5.0, 0.0, 0.0)) - 3.0).abs() < 1e-6);
    }

    #[test]
    fn a_worker_stands_just_outside_the_nearest_side() {
        let b = house();
        // From outside: the nearest edge point, stepped out.
        assert_eq!(
            b.stand_spot(Vec3::ZERO, Vec3::new(9.0, 0.0, 1.0)),
            Vec3::new(2.0 + STAND_OFF, 0.0, 1.0)
        );
        // From inside (a worker the foundation went down on): out through the nearest side.
        assert_eq!(
            b.stand_spot(Vec3::ZERO, Vec3::new(0.5, 0.0, -1.5)),
            Vec3::new(0.5, 0.0, -2.0 - STAND_OFF)
        );
        assert!(
            (b.distance_to(
                Vec3::ZERO,
                b.stand_spot(Vec3::ZERO, Vec3::new(0.5, 0.0, -1.5))
            ) - STAND_OFF)
                .abs()
                < 1e-6
        );
    }
}
