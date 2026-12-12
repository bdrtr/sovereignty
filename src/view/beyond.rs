//! What lies past the map's edge, only looked at (owner, 2026-12-13: "etrafta oyun aniden bitiyor,
//! bu doğal hissettirmiyor" — the ground stopped at the edge over an empty grey).
//!
//! The ground goes on for [`REACH`] metres, as far as the camera can see from anywhere it may
//! stand: at the edge it is the map's own, sample for sample, so the two meet without a seam; a
//! little way out it rises into hills, which hold the view in as a valley's sides do, and what
//! grows on them stands thicker the farther out — the template's [`Beyond`] says how high and
//! what. The water runs on as it ran up to the edge ([`super::water`] draws it [`REACH`] out): a
//! coast's sea to the horizon, a river down its valley, an archipelago's sea all round; the land
//! keeps low near it. The fog of war leaves it in daylight and hazes it with distance
//! ([`super::fog`]), so the eye reads it as country the match is not played in. A map with no
//! template (a test's) has flat grass past its edge and nothing on it.
//!
//! The simulation never knows of any of it: the camera, units and buildings stay on the map.

use gizmo::ai::Surface;
use gizmo::prelude::*;
use gizmo::terrain::{HeightField, TerrainGrid};

use super::decor::{Dice, Spot};
use super::models::{self, Look, Moves};
use crate::data::maps::Beyond;
use crate::data::GameData;
use crate::grid::CELL_SIZE;
use crate::sim::map::MapSpec;
use crate::sim::SimId;

/// How far past the map's edge the scenery reaches, metres: past what the camera sees from the
/// edge at its highest and widest (about 55 m).
pub const REACH: f32 = 80.0;
/// The land's samples past the edge, metres apart: twice the map's cell where the map is a whole
/// number of them, so each meets one of the map's.
const STEP: f32 = 2.0 * CELL_SIZE;
/// How far out the hills begin to rise, and where they reach their height, metres.
const RISE: (f32, f32) = (6.0, 50.0);
/// Near the water the land keeps low: flat this near, risen fully this far, metres.
const SHORE_FLAT: (f32, f32) = (6.0, 30.0);
/// The distances at which the water is looked for, metres, in eight directions.
const SHORE_RINGS: [f32; 7] = [0.0, 4.0, 8.0, 14.0, 20.0, 28.0, 36.0];
/// Kept clear of the water by what grows, metres.
const GROWS_CLEAR: f32 = 3.0;
/// What grows: none nearer the edge than this, thickest from the next, none past the last, metres.
/// The camera sees no more than about 27 m past the north edge, so the wood thickens soon.
const GROWS: (f32, f32, f32) = (4.0, 14.0, 64.0);
/// The size what grows may be drawn at, smallest and largest.
const SCALE: (f32, f32) = (0.9, 1.5);

/// Spawns the land past `map`'s edge and what grows on it; `colour` is the grass's where there is no
/// layered ground surface (linear).
pub fn spawn(world: &mut World, map: &MapSpec, colour: Vec4) {
    let Some(field) = world.get_resource::<HeightField>().map(|f| f.clone()) else {
        return;
    };
    let beyond = beyond_of(world, map);
    let land = land(&field, map, beyond.as_ref());
    let painted = world.get_resource::<super::ground::GroundLook>().is_some();
    let paint = painted.then(|| super::ground::paint(world, &land, map));
    let half = map.half_extent() + 0.01;
    let inside = |p: [f32; 3]| p[0].abs() <= half && p[2].abs() <= half;
    // The map's own ground is drawn there: only the triangles with a corner past its edge.
    let vertices: Vec<_> = super::ground::vertices(&land, paint.as_ref())
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|t| !t.iter().all(|v| inside(v.position)))
        .flatten()
        .copied()
        .collect();
    let material = super::ground::material(world, colour);
    world.spawn_bundle((
        Transform::new(Vec3::ZERO),
        GlobalTransform::default(),
        MeshData::new(vertices),
        material,
        MeshRenderer::new(),
    ));

    let spots = beyond.map_or_else(Vec::new, |b| growing(map, &b));
    let mut missing = std::collections::BTreeSet::new();
    for (i, s) in spots.iter().enumerate() {
        let root = world.spawn_bundle((
            Transform::new(Vec3::new(s.at.x, land.height_at(s.at.x, s.at.y), s.at.y))
                .with_rotation(Quat::from_rotation_y(s.turn))
                .with_scale(Vec3::splat(s.scale)),
            GlobalTransform::default(),
        ));
        if !models::attach(
            world,
            root,
            &Look::plain(&s.model, SimId(i as u32)),
            None,
            Moves::Still,
        ) {
            world.despawn(root);
            missing.insert(s.model.clone());
        }
    }
    // Without models (a headless run, a tool) nothing is drawn, and that is no fault.
    if !missing.is_empty() && world.get_resource::<models::Models>().is_some() {
        tracing::warn!(
            ?missing,
            "models for past the map's edge missing from assets/models/blockout/; left out"
        );
    }
    tracing::info!(grows = spots.len(), "land past the map's edge");
}

/// The template's word on what lies past the edge; none for a test map.
fn beyond_of(world: &World, map: &MapSpec) -> Option<Beyond> {
    let data = world.get_resource::<GameData>()?;
    data.maps
        .templates
        .get(map.template.as_deref()?)?
        .beyond
        .clone()
}

/// The ground from the map out to [`REACH`] past its edge, on a field centred on the map's.
pub fn land(field: &HeightField, map: &MapSpec, beyond: Option<&Beyond>) -> HeightField {
    // Twice the map's cell where the map's edge falls on it; the map's own cell where it does not.
    let step = if (map.size / STEP).fract() == 0.0 {
        STEP
    } else {
        CELL_SIZE
    };
    let span = map.size + 2.0 * REACH;
    let grid = TerrainGrid::spanning(span, span, step).expect("the land past the edge has cells");
    HeightField::from_fn(grid, |p| height(field, map, beyond, p))
        .expect("the land past the edge has its grid's samples")
}

/// The ground's height at `p`: the map's within it; past its edge the edge's, risen into the
/// hills farther out and away from the water.
fn height(field: &HeightField, map: &MapSpec, beyond: Option<&Beyond>, p: Vec2) -> f32 {
    let half = map.half_extent();
    let edge = p.clamp(Vec2::splat(-half), Vec2::splat(half));
    let base = field.height_at(edge.x, edge.y);
    let past = p.distance(edge);
    let Some(b) = beyond.filter(|_| past > 0.0) else {
        return base;
    };
    let hill = b.hills.0 + (b.hills.1 - b.hills.0) * swell(p);
    base + smoothstep(RISE.0, RISE.1, past) * hill * dry(map, p)
}

/// How far from the water `p` is, as a share of [`SHORE_FLAT`]: 0 on and near it, 1 well away.
fn dry(map: &MapSpec, p: Vec2) -> f32 {
    if map.sea.is_none() && map.river.is_none() && map.islands.is_none() {
        return 1.0;
    }
    let wet = |q: Vec2| map.surface_at(q.x, q.y) != Surface::Land;
    let near = SHORE_RINGS
        .iter()
        .find(|&&r| {
            (0..8).any(|k| {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                wet(p + Vec2::new(a.cos(), a.sin()) * r)
            })
        })
        .copied()
        .unwrap_or(f32::INFINITY);
    smoothstep(SHORE_FLAT.0, SHORE_FLAT.1, near)
}

/// A slow swell over the land, 0 to 1: where the hills are high and where they dip.
fn swell(p: Vec2) -> f32 {
    let n = (p.x * 0.043 + 0.4).sin() * (p.y * 0.051 + 2.1).sin()
        + 0.6 * (p.x * 0.021 - p.y * 0.017 + 0.9).sin();
    (n / 1.6 * 0.5 + 0.5).clamp(0.0, 1.0)
}

/// Where trees stand in clumps and where a glade opens, 0.35 to 1.
fn clump(p: Vec2) -> f32 {
    let n = (p.x * 0.09 + 1.7).sin() * (p.y * 0.08 + 0.3).sin()
        + 0.5 * (p.x * 0.031 + p.y * 0.037).sin();
    0.35 + 0.65 * smoothstep(-0.3, 0.5, n)
}

/// What grows past `map`'s edge: on land clear of the water, from a little way out, thicker
/// farther, in clumps; the same for the same map every time.
pub fn growing(map: &MapSpec, beyond: &Beyond) -> Vec<Spot> {
    let half = map.half_extent();
    let reach = half + GROWS.2;
    let mut dice = Dice(map.size.to_bits() as u64 ^ 0x4245_594F_4E44);
    let cells = (2.0 * reach / beyond.every).floor() as i32;
    let dry = |p: Vec2| {
        [Vec2::ZERO, Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
            .iter()
            .all(|d| {
                map.surface_at(p.x + d.x * GROWS_CLEAR, p.y + d.y * GROWS_CLEAR) == Surface::Land
            })
    };
    let mut out = Vec::new();
    for i in 0..cells {
        for j in 0..cells {
            // Drawn whatever: one cell's draw never shifts the next's.
            let (u, v, take, pick, turn, size) = (
                dice.unit(),
                dice.unit(),
                dice.unit(),
                dice.next(),
                dice.unit(),
                dice.unit(),
            );
            let at = Vec2::new(
                -reach + (i as f32 + u) * beyond.every,
                -reach + (j as f32 + v) * beyond.every,
            );
            let past = at.distance(at.clamp(Vec2::splat(-half), Vec2::splat(half)));
            if !(GROWS.0..=GROWS.2).contains(&past) {
                continue;
            }
            let share = beyond.share * smoothstep(GROWS.0, GROWS.1, past) * clump(at);
            if take >= share || !dry(at) {
                continue;
            }
            out.push(Spot {
                model: beyond.models[(pick % beyond.models.len() as u64) as usize].clone(),
                at,
                turn: turn * std::f32::consts::TAU,
                scale: SCALE.0 + size * (SCALE.1 - SCALE.0),
            });
        }
    }
    out
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beyond() -> Beyond {
        Beyond {
            hills: (5.0, 14.0),
            models: vec!["tree_1".into(), "tree_2".into()],
            every: 6.0,
            share: 0.65,
        }
    }

    fn generated(template: &str) -> MapSpec {
        let data = GameData::load(&crate::data::default_dir()).expect("the data loads");
        crate::sim::MapChoice::Made {
            template: template.into(),
            size: "1v1".into(),
            seed: 7,
        }
        .scenario(&data)
        .expect("the template makes a map")
        .map
    }

    #[test]
    fn the_land_meets_the_maps_ground_at_its_edge_and_rises_into_hills_past_it() {
        let map = generated("plateau");
        let field = crate::sim::ground::field(&map);
        let b = beyond();
        let land = land(&field, &map, Some(&b));
        let half = map.half_extent();
        for k in -20..=20 {
            let t = k as f32 * half / 20.0;
            for (x, z) in [(t, -half), (t, half), (-half, t), (half, t)] {
                assert!(
                    (land.height_at(x, z) - field.height_at(x, z)).abs() < 1e-4,
                    "at the edge ({x}, {z}) the land is the map's"
                );
            }
        }
        let far = land.height_at(0.0, -half - RISE.1 - 5.0);
        assert!(
            (b.hills.0..=b.hills.1 + 0.01).contains(&far),
            "well past the edge, a hill's height: {far}"
        );
        assert_eq!(
            height(&field, &map, None, Vec2::new(0.0, -half - 40.0)),
            field.height_at(0.0, -half),
            "a test map's grass goes on flat"
        );
    }

    #[test]
    fn past_a_coasts_edge_the_sea_stays_flat_and_nothing_grows_on_it() {
        let map = generated("coast");
        let field = crate::sim::ground::field(&map);
        let b = beyond();
        let half = map.half_extent();
        // Out on the east sea, past the map's edge.
        let out = Vec2::new(half + 30.0, 0.0);
        assert_ne!(map.surface_at(out.x, out.y), Surface::Land);
        assert_eq!(
            height(&field, &map, Some(&b), out),
            field.height_at(half, 0.0)
        );
        let spots = growing(&map, &b);
        assert!(!spots.is_empty(), "the land past the edge has trees");
        for s in &spots {
            assert_eq!(map.surface_at(s.at.x, s.at.y), Surface::Land, "{s:?}");
            assert!(
                s.at.x.abs() > half || s.at.y.abs() > half,
                "nothing grows on the map itself: {s:?}"
            );
        }
        assert_eq!(spots, growing(&map, &b), "the same every time");
    }
}
