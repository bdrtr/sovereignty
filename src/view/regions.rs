//! The regions on the ground (`sim::region`): a faint line along every border, and each region's
//! flag point as a dashed ring of the rules' radius about its centre — dashed, so it does not read
//! as a selection ring. The ring is its meter (`sim::capture`): as many dashes as it is full, from
//! the north round clockwise, in the colour of the side it is filling for, the rest pale; a point
//! held unworn is all its holder's colour. The flag point's model and its column of light are
//! `super::flag_points`.
//!
//! The borders drawn are the regions' true ones — each the cells nearer its centre than any other's,
//! so the half-planes between the centres cut out of the map — not the 2 m cells' staircase; a cell
//! a border passes through belongs to whichever side holds its middle. Redrawn when a ring gains or
//! loses a dash.

use gizmo::prelude::*;
use gizmo::renderer::asset::primitives::ribbon::{ribbon_data, Ribbon};
use gizmo::renderer::components::MeshData;

use crate::data::GameData;
use crate::sim::region::Regions;
use crate::sim::PlayerId;

/// Over the ground, the water and the roads, metres.
const LIFT: f32 = 0.06;
const BORDER_WIDTH: f32 = 0.3;
const RING_WIDTH: f32 = 0.45;
/// Dashes round a flag point's ring, and the segments of each.
const DASHES: usize = 20;
const DASH_SEGMENTS: usize = 4;
/// How much of each dash's share of the ring is drawn.
const DASH_FILL: f32 = 0.6;
/// A border's colour, and an unheld ring's, as seen on screen (sRGB).
const BORDER: Vec4 = Vec4::new(0.84, 0.82, 0.72, 1.0);
const UNHELD: Vec4 = Vec4::new(0.80, 0.78, 0.72, 1.0);

/// What was last drawn: each ring's side and filled dashes, and the entities (a resource).
#[derive(Default)]
pub struct RegionsView {
    drawn: Option<(Vec<Ring>, Vec<Entity>)>,
}

/// A ring's side and how many of its dashes are filled.
pub type Ring = (Option<PlayerId>, usize);

impl RegionsView {
    /// Each region's ring as last drawn, in the regions' order.
    pub fn rings(&self) -> &[Ring] {
        self.drawn.as_ref().map_or(&[], |(rings, _)| rings)
    }
}

/// Dashes round a full ring.
pub const DASHES_ROUND: usize = DASHES;

fn filled(r: &crate::sim::region::Region) -> Ring {
    (r.claim, (r.amount * DASHES as f32).floor() as usize)
}

pub(super) fn update(world: &mut World) {
    // A clean picture has none: what was drawn before it was asked for is taken away.
    if world.get_resource::<super::Clean>().is_some() {
        for e in world
            .remove_resource::<RegionsView>()
            .and_then(|v| v.drawn)
            .map(|(_, es)| es)
            .unwrap_or_default()
        {
            if let Some(e) = world.live(e) {
                world.despawn(e);
            }
        }
        return;
    }
    let Some(owners) = world
        .get_resource::<Regions>()
        .map(|r| r.list.iter().map(filled).collect::<Vec<_>>())
    else {
        return;
    };
    let mut view = world.remove_resource::<RegionsView>().unwrap_or_default();
    if view.drawn.as_ref().map(|(o, _)| o) != Some(&owners) {
        for e in view.drawn.take().map(|(_, es)| es).unwrap_or_default() {
            if let Some(e) = world.live(e) {
                world.despawn(e);
            }
        }
        let entities = draw(world);
        view.drawn = Some((owners, entities));
    }
    world.insert_resource(view);
}

fn draw(world: &mut World) -> Vec<Entity> {
    let Some(regions) = world.get_resource::<Regions>().map(|r| r.clone()) else {
        return Vec::new();
    };
    let Some((radius, players)) = world
        .get_resource::<GameData>()
        .map(|d| (d.rules.regions.flag_radius, d.palette.players.clone()))
    else {
        return Vec::new();
    };
    let half = regions.half_extent();
    let flat = super::ground::heights(world);
    let line = |width: f32| Ribbon {
        lift: LIFT,
        skirt: 0.0,
        ..Ribbon::new(width)
    };
    // Linear colours, as the unlit material takes them.
    let mut parts: Vec<(Vec4, Vec<gizmo::renderer::renderer::Vertex>)> = Vec::new();
    // Each border once: the edges of each region's cell that are not on the map's edge, taken from
    // the region with the lower index of the two.
    let centres: Vec<Vec2> = regions.list.iter().map(|r| r.centre).collect();
    let mut borders = Vec::new();
    for (i, &c) in centres.iter().enumerate() {
        let cell = voronoi_cell(c, &centres, half);
        for k in 0..cell.len() {
            let (a, b) = (cell[k], cell[(k + 1) % cell.len()]);
            let on_edge = |p: Vec2| p.x.abs() >= half - 1e-3 || p.y.abs() >= half - 1e-3;
            let mid = (a + b) * 0.5;
            if on_edge(a) && on_edge(b) && on_edge(mid) {
                continue;
            }
            // The neighbour across this edge: the centre as near the edge's middle as this one.
            let neighbour = centres
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .min_by(|x, y| x.1.distance(mid).total_cmp(&y.1.distance(mid)))
                .map(|(j, _)| j);
            if neighbour.is_some_and(|j| j > i) {
                borders.extend(ribbon_data(&[a, b], &line(BORDER_WIDTH), &flat));
            }
        }
    }
    parts.push((linear(BORDER), borders));
    // The flag points' rings: the filled dashes in their side's colour, the rest pale. One mesh a
    // colour.
    let mut by_side: Vec<(Option<PlayerId>, Vec<gizmo::renderer::renderer::Vertex>)> = Vec::new();
    for r in &regions.list {
        let (side, full) = filled(r);
        for d in 0..DASHES {
            // Clockwise from the north as seen from above: north is −z, east +x.
            let start = d as f32 / DASHES as f32;
            let dash: Vec<Vec2> = (0..=DASH_SEGMENTS)
                .map(|k| {
                    (start + k as f32 / DASH_SEGMENTS as f32 * DASH_FILL / DASHES as f32)
                        * std::f32::consts::TAU
                })
                .map(|a| r.centre + Vec2::new(a.sin(), -a.cos()) * radius)
                .collect();
            let whose = if d < full { side } else { None };
            let at = match by_side.iter().position(|(s, _)| *s == whose) {
                Some(i) => i,
                None => {
                    by_side.push((whose, Vec::new()));
                    by_side.len() - 1
                }
            };
            by_side[at]
                .1
                .extend(ribbon_data(&dash, &line(RING_WIDTH), &flat));
        }
    }
    for (side, vertices) in by_side {
        let colour = side.map_or(linear(UNHELD), |p| {
            super::albedo(players[usize::from(p.0) % players.len()].colour)
        });
        parts.push((colour, vertices));
    }
    parts
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(colour, vertices)| {
            world.spawn_bundle((
                Transform::new(Vec3::ZERO),
                GlobalTransform::default(),
                MeshData::new(vertices),
                MaterialDesc::new().with_unlit(colour),
                MeshRenderer::new(),
            ))
        })
        .collect()
}

/// The colours above are as seen on screen (sRGB); the unlit material takes linear ones.
fn linear(c: Vec4) -> Vec4 {
    Vec4::new(c.x.powf(2.2), c.y.powf(2.2), c.z.powf(2.2), c.w)
}

/// The region about `centre` as a convex polygon: the map's square, `half` metres either side of
/// its middle, cut by the half-plane nearer `centre` than each of the other `centres`.
fn voronoi_cell(centre: Vec2, centres: &[Vec2], half: f32) -> Vec<Vec2> {
    let mut poly = vec![
        Vec2::new(-half, -half),
        Vec2::new(half, -half),
        Vec2::new(half, half),
        Vec2::new(-half, half),
    ];
    for &other in centres.iter().filter(|o| **o != centre) {
        // Keep the points p with (p - mid) · (other - centre) <= 0.
        let (mid, n) = ((centre + other) * 0.5, other - centre);
        let side = |p: Vec2| (p - mid).dot(n);
        let mut out = Vec::with_capacity(poly.len() + 1);
        for k in 0..poly.len() {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            let (sa, sb) = (side(a), side(b));
            if sa <= 0.0 {
                out.push(a);
            }
            if (sa <= 0.0) != (sb <= 0.0) {
                out.push(a + (b - a) * (sa / (sa - sb)));
            }
        }
        poly = out;
    }
    poly
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clean_picture_has_no_borders_or_rings() {
        let mut world = gizmo::prelude::World::new();
        let data = crate::data::GameData::load(&crate::data::default_dir())
            .expect("repository data loads");
        crate::sim::setup(&mut world, data, &crate::sim::Scenario::test_duel())
            .expect("the duel sets up");
        update(&mut world);
        let drawn = world
            .get_resource::<RegionsView>()
            .and_then(|v| v.drawn.as_ref().map(|(_, es)| es.clone()))
            .expect("drawn");
        assert!(!drawn.is_empty());
        world.insert_resource(super::super::Clean);
        update(&mut world);
        assert!(drawn.iter().all(|&e| world.live(e).is_none()), "taken away");
        assert!(world.get_resource::<RegionsView>().is_none());
    }

    #[test]
    fn a_cell_is_the_square_cut_halfway_to_each_other_centre() {
        let cell = voronoi_cell(
            Vec2::new(-10.0, 0.0),
            &[Vec2::new(-10.0, 0.0), Vec2::new(10.0, 0.0)],
            20.0,
        );
        let xs: Vec<f32> = cell.iter().map(|p| p.x).collect();
        assert!(xs.iter().all(|x| (-20.0..=0.0001).contains(x)), "{cell:?}");
        assert_eq!(cell.len(), 4);
        assert!(cell
            .iter()
            .any(|p| p.x.abs() < 1e-4 && (p.y - 20.0).abs() < 1e-4));
    }

    #[test]
    fn every_cell_holds_its_own_centre_and_the_duels_cover_the_map() {
        let regions = Regions::of(&crate::sim::Scenario::test_duel());
        let centres: Vec<Vec2> = regions.list.iter().map(|r| r.centre).collect();
        let mut area = 0.0;
        for &c in &centres {
            let cell = voronoi_cell(c, &centres, 80.0);
            // Shoelace.
            let a: f32 = (0..cell.len())
                .map(|k| cell[k].perp_dot(cell[(k + 1) % cell.len()]))
                .sum::<f32>()
                * 0.5;
            assert!(a > 0.0);
            area += a;
            // Inside: on the inner side of every edge (wound counter-clockwise).
            assert!((0..cell.len())
                .all(|k| (cell[(k + 1) % cell.len()] - cell[k]).perp_dot(c - cell[k]) >= -1e-3));
        }
        assert!((area - 160.0 * 160.0).abs() < 1.0, "{area}");
    }
}
