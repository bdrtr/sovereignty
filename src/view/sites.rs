//! Building sites as they are worked: a timber scaffold stands round a building going up — poles
//! along its sides, ledgers at each storey — and the building rises inside it; while builders work
//! on it chips and dust fly from its sides; when it is finished the scaffold is struck. View only,
//! and seen as the building is: a site the viewer does not see shows nothing of it.
//!
//! Not round what is laid flat or low (a field, a road, a track, a rail, a fence, a bridge) nor round
//! a wall's segments (a line of them would be a fence of poles); round a tower, a tall one.

use std::collections::BTreeMap;

use gizmo::core::component::IsHidden;
use gizmo::core::hierarchy::HierarchyExt;
use gizmo::prelude::*;

use crate::data::GameData;
use crate::sim::{Construction, SimBuilding, SimClock, SimId};

/// The kinds and tags no scaffold stands round.
const FLAT: [&str; 6] = [
    "farm",
    "track",
    "stone_road",
    "wagon_rail",
    "bridge",
    "wooden_fence",
];
const UNSCAFFOLDED_TAGS: [&str; 2] = ["wall", "rail"];
/// How far out from the footprint's edge the poles stand, metres; how far apart at most.
const OUT: f32 = 0.35;
const POLE_GAP: f32 = 2.6;
/// A storey's height, metres: a ledger runs round at each.
const STOREY: f32 = 1.5;
/// A pole's and a ledger's half thickness, metres (thicker than a real one: seen from 30 m).
const POLE: f32 = 0.07;
const LEDGER: f32 = 0.06;
/// How tall a tower's scaffold stands, metres (its footprint says little of its height).
const TOWER_HEIGHT: f32 = 6.5;
/// How often a worked site throws up chips, steps.
const CHIPS_EVERY: u64 = 12;

/// The sites' scaffolds (a resource): by the building's id, the scaffold's root and the work done
/// when last seen.
#[derive(Default)]
pub(super) struct Sites(BTreeMap<SimId, (Entity, u64)>);

/// Scaffolds up for new sites, struck for finished or gone ones; chips where work is done.
pub(super) fn update(world: &mut World) {
    let mut sites = world.remove_resource::<Sites>().unwrap_or_default();
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    // (id, where, footprint, tower, work done) of every site going up.
    let going_up: Vec<(SimId, Vec3, Vec2, bool, u64)> = {
        let data = world.get_resource::<GameData>();
        world
            .query::<(&SimBuilding, &Construction, &Transform)>()
            .iter()
            .filter_map(|(b, c, t)| {
                let tags = data
                    .as_ref()
                    .and_then(|d| d.buildings.get(&b.kind).map(|def| def.tags.clone()))
                    .unwrap_or_default();
                let flat = FLAT.contains(&b.kind.as_str())
                    || tags.iter().any(|t| UNSCAFFOLDED_TAGS.contains(&t.as_str()));
                (!flat).then(|| {
                    (
                        b.id,
                        t.position,
                        b.footprint,
                        tags.iter().any(|t| t == "tower"),
                        c.work_done,
                    )
                })
            })
            .collect()
    };
    let up: std::collections::BTreeSet<SimId> = going_up.iter().map(|g| g.0).collect();
    let struck: Vec<SimId> = sites
        .0
        .keys()
        .filter(|id| !up.contains(id))
        .copied()
        .collect();
    for id in struck {
        if let Some(e) = sites.0.remove(&id).and_then(|(e, _)| world.live(e)) {
            world.despawn_recursive(e);
        }
    }
    for (id, at, footprint, tower, work) in going_up {
        let Some((view, ground)) = super::view_of(world, id) else {
            continue;
        };
        let hidden = world.query::<&IsHidden>().get(view).is_some();
        let (scaffold, before) = match sites.0.get(&id).copied() {
            Some((e, before)) if world.live(e).is_some() => (e, before),
            _ => {
                let height = if tower {
                    TOWER_HEIGHT
                } else {
                    super::placeholder::building_height(footprint)
                };
                (
                    raise(world, Vec3::new(at.x, ground.y, at.z), footprint, height),
                    work,
                )
            }
        };
        match (hidden, world.query::<&IsHidden>().get(scaffold).is_some()) {
            (true, false) => world.add_component(scaffold, IsHidden),
            (false, true) => world.remove_component::<IsHidden>(scaffold),
            _ => {}
        }
        // Chips fly while it is worked, now and then, from a side of its own each time.
        if work > before && !hidden && (now + u64::from(id.0)).is_multiple_of(CHIPS_EVERY) {
            let side = edge(
                footprint,
                now.wrapping_mul(2_654_435_761)
                    .wrapping_add(u64::from(id.0)),
            );
            super::effects::burst(
                world,
                Vec3::new(at.x, ground.y, at.z) + side + Vec3::Y * 0.6,
                super::effects::Burst::Worked,
            );
        }
        sites.0.insert(id, (scaffold, work));
    }
    world.insert_resource(sites);
}

/// A point on the edge of a footprint, from its middle, chosen by `seed`.
fn edge(footprint: Vec2, seed: u64) -> Vec3 {
    let along = ((seed >> 8) % 1000) as f32 / 1000.0 - 0.5;
    let (hx, hz) = (footprint.x * 0.5, footprint.y * 0.5);
    match seed % 4 {
        0 => Vec3::new(along * footprint.x, 0.0, -hz),
        1 => Vec3::new(along * footprint.x, 0.0, hz),
        2 => Vec3::new(-hx, 0.0, along * footprint.y),
        _ => Vec3::new(hx, 0.0, along * footprint.y),
    }
}

/// A scaffold round `footprint` at `at`, `height` tall: its root.
fn raise(world: &mut World, at: Vec3, footprint: Vec2, height: f32) -> Entity {
    let wood = world
        .get_resource::<GameData>()
        .and_then(|d| {
            d.palette
                .materials
                .iter()
                .find(|s| s.name == "raw_wood")
                .map(|s| super::albedo(s.colour))
        })
        .unwrap_or(Vec4::new(0.45, 0.32, 0.2, 1.0));
    let root = world.spawn_bundle((Transform::new(at), GlobalTransform::default()));
    for (centre, half) in frame(footprint, height) {
        let part = world.spawn_bundle((
            Transform::new(centre).with_scale(half),
            GlobalTransform::default(),
            MeshSource("standard_cube".into()),
            MaterialDesc::new().with_pbr(wood, 0.9, 0.0),
            MeshRenderer::new(),
        ));
        world.add_child(root, part);
    }
    root
}

/// A scaffold's timbers round `footprint`, `height` tall: each one's centre and half extents, from
/// the scaffold's foot.
fn frame(footprint: Vec2, height: f32) -> Vec<(Vec3, Vec3)> {
    let (hx, hz) = (footprint.x * 0.5 + OUT, footprint.y * 0.5 + OUT);
    let mut timbers = Vec::new();
    // Poles round the sides, a corner's shared.
    let poles = |length: f32| ((length / POLE_GAP).ceil() as usize).max(1);
    let (nx, nz) = (poles(2.0 * hx), poles(2.0 * hz));
    let mut feet = Vec::new();
    for i in 0..nx {
        let x = -hx + 2.0 * hx * i as f32 / nx as f32;
        feet.push(Vec2::new(x, -hz));
        feet.push(Vec2::new(-x, hz));
    }
    for i in 0..nz {
        let z = -hz + 2.0 * hz * i as f32 / nz as f32;
        feet.push(Vec2::new(hx, z));
        feet.push(Vec2::new(-hx, -z));
    }
    for foot in feet {
        timbers.push((
            Vec3::new(foot.x, height * 0.5, foot.y),
            Vec3::new(POLE, height * 0.5, POLE),
        ));
    }
    // Ledgers round at each storey, the top one just under the poles' tops.
    let storeys = ((height - 0.3) / STOREY).floor().max(1.0) as usize;
    for s in 1..=storeys {
        let y = s as f32 * STOREY;
        timbers.push((Vec3::new(0.0, y, -hz), Vec3::new(hx, LEDGER, LEDGER * 2.0)));
        timbers.push((Vec3::new(0.0, y, hz), Vec3::new(hx, LEDGER, LEDGER * 2.0)));
        timbers.push((Vec3::new(-hx, y, 0.0), Vec3::new(LEDGER * 2.0, LEDGER, hz)));
        timbers.push((Vec3::new(hx, y, 0.0), Vec3::new(LEDGER * 2.0, LEDGER, hz)));
    }
    timbers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scaffold_has_poles_round_every_side_and_a_ledger_at_each_storey() {
        let timbers = frame(Vec2::new(6.0, 6.0), 4.3);
        let poles: Vec<_> = timbers.iter().filter(|(_, h)| h.y > 1.0).collect();
        let ledgers: Vec<_> = timbers.iter().filter(|(_, h)| h.y < 0.1).collect();
        // 6.7 m a side at most 2.6 m apart: three gaps a side, twelve poles round.
        assert_eq!(poles.len(), 12);
        assert_eq!(ledgers.len(), 4 * 2, "two storeys under 4.3 m");
        assert!(
            poles.iter().all(|(c, _)| c.x.abs().max(c.z.abs()) > 3.0),
            "outside the footprint"
        );
        assert!(ledgers.iter().all(|(c, _)| c.y < 4.3));
        // A tower's 2 m: a pole at each corner at least.
        assert!(
            frame(Vec2::new(2.0, 2.0), TOWER_HEIGHT)
                .iter()
                .filter(|(_, h)| h.y > 1.0)
                .count()
                >= 4
        );
    }

    #[test]
    fn chips_fly_from_the_edge_of_the_footprint() {
        for seed in 0..40 {
            let p = edge(Vec2::new(8.0, 6.0), seed * 7919);
            assert!(
                (p.x.abs() - 4.0).abs() < 1e-4 || (p.z.abs() - 3.0).abs() < 1e-4,
                "{p}"
            );
            assert!(p.x.abs() <= 4.0 + 1e-4 && p.z.abs() <= 3.0 + 1e-4);
        }
    }
}
