//! The map's decoration (roadmap phase 5; phase 7's river and island sets): rocks, bushes and ruins
//! scattered over open ground, the set and how thick its template's (`data/maps.ron`'s `decor`),
//! the models `tools/blender/decor.py`'s.
//!
//! Only looked at: the simulation never knows of them, so units walk through them and nothing is
//! built around them. They keep off what the eye must find — water and its edge, the bases (the
//! main stock's radius and a margin), the resource nodes, the flag points' rings — and off the
//! map's rim. A template's `shore` set stands where the rest keeps off: on the land within
//! [`SHORE_CLEAR`] of water — a river's reeds, a beach's wreck — and nearer a flag point than the
//! rest, clear of the point itself (an islet is all shore). Where they go follows from the map
//! alone (a SplitMix stream seeded by its size and regions), so the same map is always dressed
//! the same; each stands turned and sized a little differently.
//!
//! A building raised over one hides it ([`hide_under_buildings`]): a harbour stands on the very
//! shore the reeds do.

use gizmo::ai::Surface;
use gizmo::prelude::*;

use super::models::{self, Look, Moves};
use crate::data::GameData;
use crate::sim::map::MapSpec;
use crate::sim::region::Regions;
use crate::sim::{SimBuilding, SimId, SimIndex, SimResource, TOWN_CENTER};

/// Kept clear around a town center beyond the main stock's radius, metres.
const BASE_MARGIN: f32 = 6.0;
/// Kept clear around a resource node, metres.
const NODE_CLEAR: f32 = 4.0;
/// Kept clear around a flag point: its 16 m ring and a little.
const POINT_CLEAR: f32 = 18.0;
/// Kept clear of water: how far from a place its surroundings are looked at, metres.
const SHORE_CLEAR: f32 = 3.0;
/// Kept clear of the map's rim, metres.
const RIM: f32 = 4.0;
/// Kept clear around a flag point by what stands at the water's edge: the point's own radius and
/// this, metres.
const SHORE_POINT_MARGIN: f32 = 2.0;
/// Kept clear around a building's footprint, metres: what stands nearer is hidden.
const BUILDING_CLEAR: f32 = 0.5;
/// How far under the ground a hidden decoration is put, metres.
const HIDDEN: f32 = 200.0;
/// The size a decoration may be drawn at, smallest and largest.
const SCALE: (f32, f32) = (0.85, 1.2);

/// A decoration to stand.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub model: String,
    /// World `(x, z)`.
    pub at: Vec2,
    /// About the vertical, radians.
    pub turn: f32,
    pub scale: f32,
}

/// SplitMix64: the stream the places are drawn from.
pub(super) struct Dice(pub(super) u64);

impl Dice {
    pub(super) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// In `[0, 1)`.
    pub(super) fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Where `map`'s decoration stands in the match set up in `world`; none for a map with no
/// template or a template with no decoration.
pub fn spots(world: &World, map: &MapSpec) -> Vec<Spot> {
    let Some(data) = world.get_resource::<GameData>() else {
        return Vec::new();
    };
    let Some(decor) = map
        .template
        .as_deref()
        .and_then(|t| data.maps.templates.get(t))
        .and_then(|t| t.decor.clone())
    else {
        return Vec::new();
    };
    let flat = |t: &Transform| Vec2::new(t.position.x, t.position.z);
    let (mut bases, mut nodes) = (Vec::new(), Vec::new());
    if let Some(index) = world.get_resource::<SimIndex>() {
        let buildings = world.query::<(&SimBuilding, &Transform)>();
        let resources = world.query::<(&SimResource, &Transform)>();
        for (_, e) in index.iter() {
            if let Some((_, t)) = buildings.get(e).filter(|(b, _)| b.kind == TOWN_CENTER) {
                bases.push(flat(t));
            } else if let Some((_, t)) = resources.get(e) {
                nodes.push(flat(t));
            }
        }
    }
    let points: Vec<Vec2> = world
        .get_resource::<Regions>()
        .map(|r| r.list.iter().map(|r| r.centre).collect())
        .unwrap_or_default();
    let base_clear = data.rules.main_radius + BASE_MARGIN;
    let dry = |p: Vec2| {
        [Vec2::ZERO, Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
            .iter()
            .all(|d| {
                map.surface_at(p.x + d.x * SHORE_CLEAR, p.y + d.y * SHORE_CLEAR) == Surface::Land
            })
    };
    let clear = |p: Vec2| {
        bases.iter().all(|b| b.distance(p) > base_clear)
            && nodes.iter().all(|n| n.distance(p) > NODE_CLEAR)
            && points.iter().all(|c| c.distance(p) > POINT_CLEAR)
    };

    let seed = points.iter().fold(map.size.to_bits() as u64, |h, c| {
        h.rotate_left(7) ^ ((c.x.to_bits() as u64) << 32 | c.y.to_bits() as u64)
    });
    let mut dice = Dice(seed);
    let half = map.half_extent() - RIM;
    let cells = ((2.0 * half) / decor.every).floor() as i32;
    let mut out = Vec::new();
    for i in 0..cells {
        for j in 0..cells {
            // A place somewhere in its cell, and whether it gets one, drawn whatever: one cell's
            // draw never shifts the next's.
            let (u, v, take, pick, turn, size) = (
                dice.unit(),
                dice.unit(),
                dice.unit(),
                dice.next(),
                dice.unit(),
                dice.unit(),
            );
            let at = Vec2::new(
                -half + (i as f32 + u) * decor.every,
                -half + (j as f32 + v) * decor.every,
            );
            if take >= decor.share || !dry(at) || !clear(at) {
                continue;
            }
            let model = decor.models[(pick % decor.models.len() as u64) as usize].clone();
            out.push(Spot {
                model,
                at,
                turn: turn * std::f32::consts::TAU,
                scale: SCALE.0 + size * (SCALE.1 - SCALE.0),
            });
        }
    }
    // The water's edge, from a stream of its own: the open ground's places stay as they were.
    if let Some(shore) = &decor.shore {
        let point_clear = data.rules.regions.flag_radius + SHORE_POINT_MARGIN;
        let clear = |p: Vec2| {
            bases.iter().all(|b| b.distance(p) > base_clear)
                && nodes.iter().all(|n| n.distance(p) > NODE_CLEAR)
                && points.iter().all(|c| c.distance(p) > point_clear)
        };
        let mut dice = Dice(seed ^ 0x0053_484F_5245);
        let cells = ((2.0 * half) / shore.every).floor() as i32;
        for i in 0..cells {
            for j in 0..cells {
                let (u, v, take, pick, turn, size) = (
                    dice.unit(),
                    dice.unit(),
                    dice.unit(),
                    dice.next(),
                    dice.unit(),
                    dice.unit(),
                );
                let at = Vec2::new(
                    -half + (i as f32 + u) * shore.every,
                    -half + (j as f32 + v) * shore.every,
                );
                let edge = map.surface_at(at.x, at.y) == Surface::Land && !dry(at);
                if take >= shore.share || !edge || !clear(at) {
                    continue;
                }
                let model = shore.models[(pick % shore.models.len() as u64) as usize].clone();
                out.push(Spot {
                    model,
                    at,
                    turn: turn * std::f32::consts::TAU,
                    scale: SCALE.0 + size * (SCALE.1 - SCALE.0),
                });
            }
        }
    }
    out
}

/// A decoration standing on the map: where, and whether a building over it hides it (a
/// component on its view's root).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decoration {
    pub at: Vec2,
    pub hidden: bool,
}
gizmo::core::impl_component!(Decoration);

/// The buildings that stood when the decorations under them were last looked for: how many, and
/// their ids added up (a resource).
#[derive(PartialEq)]
struct BuildingsSeen(usize, u64);

/// Hides every decoration a building (or its foundation) now stands over, and shows it again
/// when the building is gone. Looked at only when the number of buildings changes.
pub fn hide_under_buildings(world: &mut World) {
    let (footprints, ids): (Vec<(Vec2, Vec2)>, Vec<u64>) = world
        .query::<(&SimBuilding, &Transform)>()
        .iter()
        .map(|(b, t)| {
            (
                (
                    Vec2::new(t.position.x, t.position.z),
                    b.footprint / 2.0 + Vec2::splat(BUILDING_CLEAR),
                ),
                u64::from(b.id.0),
            )
        })
        .unzip();
    let now = BuildingsSeen(footprints.len(), ids.iter().sum());
    if world
        .get_resource::<BuildingsSeen>()
        .is_some_and(|seen| *seen == now)
    {
        return;
    }
    world.insert_resource(now);
    let covered = |at: Vec2| {
        footprints
            .iter()
            .any(|(centre, half)| (at - *centre).abs().cmple(*half).all())
    };
    let changed: Vec<(Entity, bool)> = world
        .query::<(Entity, &Decoration)>()
        .iter()
        .filter(|(_, d)| d.hidden != covered(d.at))
        .map(|(e, d)| (e, !d.hidden))
        .collect();
    for (e, hidden) in changed {
        if let Some(mut d) = world.query_mut::<&mut Decoration>().get_mut(e) {
            d.hidden = hidden;
        }
        if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(e) {
            t.position.y += if hidden { -HIDDEN } else { HIDDEN };
        }
    }
}

/// Stands `map`'s decoration on the ground; a model the models directory lacks is told once and
/// left out.
pub fn spawn(world: &mut World, map: &MapSpec) {
    let spots = spots(world, map);
    let height = super::ground::heights(world);
    let mut missing = std::collections::BTreeSet::new();
    for (i, s) in spots.iter().enumerate() {
        let root = world.spawn_bundle((
            Transform::new(Vec3::new(s.at.x, height(s.at.x, s.at.y), s.at.y))
                .with_rotation(Quat::from_rotation_y(s.turn))
                .with_scale(Vec3::splat(s.scale)),
            GlobalTransform::default(),
        ));
        world.add_component(
            root,
            Decoration {
                at: s.at,
                hidden: false,
            },
        );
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
            "decoration models missing from assets/models/blockout/; left out"
        );
    }
    tracing::info!(
        placed = spots.len() - missing.len().min(spots.len()),
        "map decoration"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::MapChoice;

    fn world_on(template: &str) -> (World, MapSpec) {
        let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        let scenario = MapChoice::Made {
            template: template.into(),
            size: "1v1".into(),
            seed: 5,
        }
        .scenario(&data)
        .expect("the template makes a map");
        let mut world = World::new();
        crate::sim::setup(&mut world, data, &scenario).expect("the map sets up");
        (world, scenario.map)
    }

    #[test]
    fn each_template_is_dressed_in_its_own_set_off_the_bases_nodes_points_and_water_the_same_each_time(
    ) {
        for template in ["plateau", "steppe", "coast"] {
            let (world, map) = world_on(template);
            let spots = spots(&world, &map);
            assert!(spots.len() >= 20, "{template}: {} pieces", spots.len());
            let data = world.get_resource::<GameData>().unwrap();
            let set = &data.maps.templates[template].decor.as_ref().unwrap().models;
            assert!(
                spots.iter().all(|s| set.contains(&s.model)),
                "{template}: only its own set"
            );
            let tcs: Vec<Vec2> = world
                .query::<(&SimBuilding, &Transform)>()
                .iter()
                .filter(|(b, _)| b.kind == TOWN_CENTER)
                .map(|(_, t)| Vec2::new(t.position.x, t.position.z))
                .collect();
            assert!(
                spots.iter().all(|s| tcs
                    .iter()
                    .all(|b| b.distance(s.at) > data.rules.main_radius)),
                "{template}: off the bases"
            );
            let nodes: Vec<Vec2> = world
                .query::<(&SimResource, &Transform)>()
                .iter()
                .map(|(_, t)| Vec2::new(t.position.x, t.position.z))
                .collect();
            assert!(
                spots
                    .iter()
                    .all(|s| nodes.iter().all(|n| n.distance(s.at) > NODE_CLEAR)),
                "{template}: off the nodes"
            );
            assert!(
                spots
                    .iter()
                    .all(|s| map.surface_at(s.at.x, s.at.y) == Surface::Land),
                "{template}: on land"
            );
            assert_eq!(
                spots,
                super::spots(&world_on(template).0, &map),
                "{template}: the same map dressed the same"
            );
        }
    }

    #[test]
    fn a_river_and_the_islands_are_dressed_at_the_waters_edge_too() {
        for template in ["river", "archipelago"] {
            let (world, map) = world_on(template);
            let data = world.get_resource::<GameData>().unwrap();
            let decor = data.maps.templates[template].decor.clone().unwrap();
            let shore = decor.shore.expect("a shore set");
            let spots = spots(&world, &map);
            let wet = |p: Vec2| {
                [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].iter().any(|d| {
                    map.surface_at(p.x + d.x * SHORE_CLEAR, p.y + d.y * SHORE_CLEAR)
                        != Surface::Land
                })
            };
            let (edge, open): (Vec<&Spot>, Vec<&Spot>) = spots.iter().partition(|s| wet(s.at));
            assert!(
                edge.len() >= 8,
                "{template}: {} pieces at the water's edge",
                edge.len()
            );
            assert!(
                edge.iter().all(|s| shore.models.contains(&s.model)),
                "{template}: the edge is the shore set's"
            );
            assert!(
                open.iter().all(|s| decor.models.contains(&s.model)),
                "{template}: the open ground the template's own"
            );
            assert!(
                spots
                    .iter()
                    .all(|s| map.surface_at(s.at.x, s.at.y) == Surface::Land),
                "{template}: all of it on land"
            );
            let points: Vec<Vec2> = world
                .get_resource::<Regions>()
                .unwrap()
                .list
                .iter()
                .map(|r| r.centre)
                .collect();
            assert!(
                spots.iter().all(|s| points
                    .iter()
                    .all(|c| c.distance(s.at) > data.rules.regions.flag_radius)),
                "{template}: off the flag points themselves"
            );
            assert_eq!(
                spots,
                super::spots(&world_on(template).0, &map),
                "{template}: the same map dressed the same"
            );
        }
    }

    #[test]
    fn a_building_raised_over_a_decoration_hides_it_until_it_is_gone() {
        let mut world = World::new();
        let at = Vec2::new(10.0, 10.0);
        let stand = |world: &mut World, at: Vec2| {
            let e = world.spawn_bundle((Transform::new(Vec3::new(at.x, 0.0, at.y)),));
            world.add_component(e, Decoration { at, hidden: false });
            e
        };
        // One under where a house will stand (a metre off its middle), one well beside it.
        let (under, beside) = (
            stand(&mut world, at + Vec2::new(1.0, -1.0)),
            stand(&mut world, at + Vec2::new(6.0, 0.0)),
        );
        let height =
            |world: &World, e: Entity| world.query::<&Transform>().get(e).unwrap().position.y;
        hide_under_buildings(&mut world);
        assert_eq!(
            (height(&world, under), height(&world, beside)),
            (0.0, 0.0),
            "nothing stands over them yet"
        );
        let house = world.spawn_bundle((Transform::new(Vec3::new(at.x, 0.0, at.y)),));
        world.add_component(
            house,
            SimBuilding {
                id: SimId(7),
                owner: crate::sim::PlayerId(0),
                kind: "house".into(),
                footprint: Vec2::splat(4.0),
                accepts: Vec::new(),
                blocks: true,
                gate: false,
            },
        );
        hide_under_buildings(&mut world);
        assert!(
            height(&world, under) < -100.0,
            "the one under the house is put out of sight"
        );
        assert_eq!(height(&world, beside), 0.0, "the one beside it stays");
        world.despawn(house);
        hide_under_buildings(&mut world);
        assert_eq!(
            height(&world, under),
            0.0,
            "and stands again when the house is gone"
        );
    }

    #[test]
    fn a_test_map_has_no_decoration() {
        let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        let mut world = World::new();
        crate::sim::setup(&mut world, data, &crate::sim::Scenario::test_duel()).unwrap();
        assert!(spots(&world, &MapSpec::DUEL).is_empty());
    }
}
