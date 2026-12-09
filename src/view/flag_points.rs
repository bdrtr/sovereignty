//! The regions' flag points as things standing on the map (design document, section 8): at each
//! region's centre its flag point model (`tools/blender/nodes.py`) — a land region's `flag_point`, a
//! sea region's `buoy_tower`, riding the swell as ships do — in its holder's colour, pale while no
//! one holds it; and, over a held point, a column of light in the holder's colour, so who holds what
//! reads across the map. A point a building stands on (a home region's, under its town center) shows
//! neither: the building is the flag there.

use gizmo::core::component::IsHidden;
use gizmo::prelude::*;
use gizmo::renderer::renderer::Vertex;

use super::models::{self, Look, Moves};
use crate::data::GameData;
use crate::sim::region::{RegionKind, Regions};
use crate::sim::{PlayerId, SimBuilding, SimId};

/// The column of light: where it rises from (the banner's finial, so the flag stays clean), how tall
/// and wide, metres, and how bright at its foot. It fades toward its top in `COLUMN_BANDS` bands, a
/// material each: the unlit material takes no vertex colour.
const COLUMN_FROM: f32 = 8.2;
const COLUMN_FROM_SEA: f32 = 7.5;
const COLUMN_HEIGHT: f32 = 24.0;
const COLUMN_RADIUS: f32 = 0.7;
const COLUMN_GLOW: f32 = 0.6;
const COLUMN_SIDES: usize = 12;
const COLUMN_BANDS: usize = 8;
/// An unheld banner's colour, as seen on screen.
const UNHELD: Vec4 = Vec4::new(0.80, 0.78, 0.72, 1.0);
/// The models' kinds in `assets/models/blockout/`.
const MODEL: &str = "flag_point";
const MODEL_SEA: &str = "buoy_tower";
/// The half extents of the buoy's float, for the swell.
const FLOAT: Vec3 = Vec3::new(1.6, 0.35, 1.6);

/// One flag point drawn: its model's root, its column, and the holder it was drawn for.
struct Point {
    root: Entity,
    column: Vec<Entity>,
    holder: Option<PlayerId>,
    covered: bool,
}

/// The flag points drawn, by region (a resource).
#[derive(Default)]
pub struct FlagPoints(Vec<Option<Point>>);

/// Spawns, recolours and hides the flag points as the regions and the buildings change.
pub(super) fn update(world: &mut World) {
    let Some(regions) = world.get_resource::<Regions>().map(|r| {
        r.list
            .iter()
            .map(|r| (r.centre, r.kind, r.owner))
            .collect::<Vec<_>>()
    }) else {
        return;
    };
    let Some(players) = world
        .get_resource::<GameData>()
        .map(|d| d.palette.players.clone())
    else {
        return;
    };
    let mut points = world.remove_resource::<FlagPoints>().unwrap_or_default();
    points.0.resize_with(regions.len(), || None);
    let height = super::ground::heights(world);
    let covers: Vec<(Vec2, Vec2)> = world
        .query::<(&SimBuilding, &Transform)>()
        .iter()
        .filter(|(b, _)| b.blocks)
        .map(|(b, t)| {
            let c = Vec2::new(t.position.x, t.position.z);
            (c - b.footprint * 0.5, c + b.footprint * 0.5)
        })
        .collect();
    for (i, &(centre, kind, holder)) in regions.iter().enumerate() {
        let sea = kind == RegionKind::Sea;
        let at = Vec3::new(
            centre.x,
            if sea { 0.0 } else { height(centre.x, centre.y) },
            centre.y,
        );
        let colour = holder.map_or(super::albedo_srgb(UNHELD), |p| {
            super::albedo(players[usize::from(p.0) % players.len()].colour)
        });
        let point = points.0[i].get_or_insert_with(|| {
            let root = world.spawn_bundle((Transform::new(at), GlobalTransform::default()));
            models::attach(
                world,
                root,
                &Look::plain(if sea { MODEL_SEA } else { MODEL }, SimId(i as u32)),
                Some(colour),
                Moves::Still,
            );
            if sea {
                world.add_component(root, super::fleet::afloat(FLOAT));
            }
            Point {
                root,
                column: Vec::new(),
                holder,
                covered: false,
            }
        });
        if point.holder != holder {
            models::recolour(world, point.root, colour);
            for c in point.column.drain(..) {
                world.despawn(c);
            }
            point.holder = holder;
        }
        if holder.is_some() && point.column.is_empty() {
            point.column = column(
                world,
                at + Vec3::Y * if sea { COLUMN_FROM_SEA } else { COLUMN_FROM },
                colour,
            );
            if point.covered {
                for &c in &point.column {
                    world.add_component(c, IsHidden);
                }
            }
        }
        let covered = covers
            .iter()
            .any(|(min, max)| centre.cmpge(*min).all() && centre.cmple(*max).all());
        if covered != point.covered {
            for &e in std::iter::once(&point.root).chain(&point.column) {
                if covered {
                    world.add_component(e, IsHidden);
                } else {
                    world.remove_component::<IsHidden>(e);
                }
            }
            point.covered = covered;
        }
    }
    world.insert_resource(points);
}

/// A column of light rising from `at`, `colour` (linear) at its foot fading to nothing at its top:
/// bands of an open tube, added to what is behind them, unlit, both faces.
fn column(world: &mut World, at: Vec3, colour: Vec4) -> Vec<Entity> {
    let ring = |k: usize| {
        let a = k as f32 / COLUMN_SIDES as f32 * std::f32::consts::TAU;
        Vec2::new(a.cos(), a.sin()) * COLUMN_RADIUS
    };
    let band = COLUMN_HEIGHT / COLUMN_BANDS as f32;
    let vertex = |p: Vec2, y: f32| Vertex {
        position: [p.x, y, p.y],
        normal: [p.x, 0.0, p.y],
        ..Default::default()
    };
    (0..COLUMN_BANDS)
        .map(|i| {
            let (y0, y1) = (i as f32 * band, (i + 1) as f32 * band);
            let mut vertices = Vec::with_capacity(COLUMN_SIDES * 6);
            for k in 0..COLUMN_SIDES {
                let (a, b) = (ring(k), ring(k + 1));
                vertices.extend([
                    vertex(a, y0),
                    vertex(b, y0),
                    vertex(b, y1),
                    vertex(a, y0),
                    vertex(b, y1),
                    vertex(a, y1),
                ]);
            }
            let glow = COLUMN_GLOW * (1.0 - (i as f32 + 0.5) / COLUMN_BANDS as f32).powf(1.5);
            world.spawn_bundle((
                Transform::new(at),
                GlobalTransform::default(),
                MeshData::new(vertices),
                MaterialDesc::new()
                    .with_unlit(colour * glow)
                    .with_transparent(true)
                    .with_blend_mode(gizmo::renderer::components::BlendMode::Additive)
                    .with_double_sided(true),
                MeshRenderer::new(),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{setup, Scenario};

    fn duel() -> World {
        let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        let mut world = World::new();
        setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
        world
    }

    fn point(world: &World, i: usize) -> (Entity, usize, bool) {
        let p = world.get_resource::<FlagPoints>().unwrap().0[i]
            .as_ref()
            .map(|p| (p.root, p.column.len(), p.covered))
            .unwrap();
        p
    }

    #[test]
    fn a_held_point_has_a_column_of_light_and_a_town_center_stands_for_its_own() {
        let mut world = duel();
        update(&mut world);
        let regions: Vec<(Vec2, Option<PlayerId>)> = world
            .get_resource::<Regions>()
            .unwrap()
            .list
            .iter()
            .map(|r| (r.centre, r.owner))
            .collect();
        let neutral = regions
            .iter()
            .position(|(_, o)| o.is_none())
            .expect("a neutral region");
        let home = regions
            .iter()
            .position(|(_, o)| o.is_some())
            .expect("a home region");
        assert_eq!(point(&world, neutral).1, 0, "no one holds it: no column");
        let (root, columns, covered) = point(&world, home);
        assert!(
            columns > 0 && covered,
            "held, and its town center stands on it"
        );
        assert!(world.query::<&IsHidden>().get(root).is_some());
        world.get_resource_mut::<Regions>().unwrap().list[neutral].owner = Some(PlayerId(1));
        update(&mut world);
        assert_eq!(
            point(&world, neutral).1,
            COLUMN_BANDS,
            "taken: its column rises"
        );
        world.get_resource_mut::<Regions>().unwrap().list[neutral].owner = None;
        update(&mut world);
        assert_eq!(point(&world, neutral).1, 0, "lost: its column is gone");
    }
}
