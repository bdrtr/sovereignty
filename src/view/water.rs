//! The water as the player sees it. A coast map's sea (`sim::map::Sea`): a strip of sand along the
//! shore, the shallows, then the deep water out past the map's edge, each a flat sheet just above the
//! ground following the shore as it wanders in and out. A river map's river (`sim::map::River`):
//! sand along both banks, the water between them, and sand across it where it is forded. An
//! archipelago's sea (`sim::map::Islands`): the same three sheets cut from a grid over the whole
//! map by how far each point is from the nearest shore. All of it runs on past the map's edge as
//! far as the land does ([`super::beyond`]). Drawn once, when the match starts: the water does not
//! change.
//!
//! The water is a surface of the game's own (`water.wgsl`, the engine's `CustomSurface`, lit as
//! its own materials are): each vertex brings its colour and how far out from the shore it is, in
//! its texture's u; the surface ripples, glints, and breaks foam on the shore. The shallows are the
//! palette's shallow water, a little lighter at the shore; where the deep water begins it drops
//! off, a step darker, and darkens to the palette's deep water [`DEEPEST`] metres on — so the
//! player sees where a deep-draught ship can sail. Without the surface — no renderer to
//! compose it (a headless match), or it was refused — the water is drawn in the same colours,
//! still. The sand darkens toward the water's edge, wet. A river's water breaks no surf, only a
//! thin line along its banks (its vertices say so in their texture's v), and a ford is the river
//! run shallow over sand: its water fades toward the sand's colour from either end to its middle.

use gizmo::prelude::*;
use gizmo::renderer::components::{MaterialType, MeshData};
use gizmo::renderer::custom_material::SurfaceId;
use gizmo::renderer::gpu_types::Vertex;

use crate::data::Palette;
use crate::sim::map::{MapSpec, Runs};

/// The water's surface, WGSL for `Renderer::add_surface_material`.
pub const WATER_WGSL: &str = include_str!("water.wgsl");

/// The water's surface as the renderer composed it (a resource, before the match starts).
#[derive(Clone, Copy, Debug)]
pub struct WaterSurface(pub SurfaceId);

/// How wide the beach is, inland of the shore, metres.
const BEACH: f32 = 3.0;
/// How finely the shore is followed along the coast, metres.
const STEP: f32 = 1.0;
/// How wide the sand is along each bank of a river, metres.
const BANK: f32 = 1.0;
/// How far above the ground each sheet lies, so the nearer one always shows: sand, shallows, deep,
/// and a ford's sand over the river.
const LIFT: [f32; 4] = [0.01, 0.02, 0.025, 0.022];
/// How far past the deep water's edge it is at its deepest colour, metres.
const DEEPEST: f32 = 14.0;
/// How much lighter the shallows are at the shore than at their outer edge, a factor.
const SHORE_LIGHT: f32 = 1.12;
/// How far the colour steps toward the deep water's where the deep water begins, a share.
const DROP_OFF: f32 = 0.55;
/// How dark wet sand is beside dry, a factor on its colour.
const WET: f32 = 0.72;
/// The grid an archipelago's sheets are cut from, metres a square: the shore runs straight across
/// each of its triangles.
const FIELD_STEP: f32 = 2.0;
/// How far a ford's water fades in from the river's colour at either end, metres.
const FORD_FADE: f32 = 2.0;
/// How near the sand's colour a ford's water is at its middle, a share.
const FORD_SAND: f32 = 0.7;

/// Which water a sheet is: the sea, which breaks surf on its shore, or a river, which does not.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Waters {
    Sea,
    River,
}

/// Spawns the water's sheets on `map`: its sea's and its river's, as it has them.
pub fn spawn(world: &mut World, map: &MapSpec, palette: &Palette) {
    // Drawn on past the map's edge as far as the land is ([`super::beyond`]): what runs to the edge
    // runs on past it.
    let half = map.half_extent() + super::beyond::REACH;
    let colours = Colours::of(palette);
    if let Some(sea) = map.sea {
        // The east sea's sheets, and on a map with a sea on both sides their mirror in the west.
        for &side in sea.sides() {
            let inland = |p: Vec3| sea.shore_at(p.z) - p.x * side;
            let out = |p: Vec3| p.x * side - sea.shore_at(p.z);
            sand(
                world,
                &colours,
                mirrored(
                    sheet(
                        (-half, half),
                        LIFT[0],
                        |z| sea.shore_at(z) - BEACH,
                        |z| sea.shore_at(z).min(half),
                    ),
                    side,
                ),
                &inland,
                BEACH,
            );
            let shallows = mirrored(
                sheet(
                    (-half, half),
                    LIFT[1],
                    |z| sea.shore_at(z).min(half),
                    |z| sea.deep_at(z).min(half),
                ),
                side,
            );
            water(world, Waters::Sea, shallows, &out, &|_, d| {
                colours.shallows(d / sea.shallows)
            });
            let deep = mirrored(
                sheet(
                    (-half, half),
                    LIFT[2],
                    |z| sea.deep_at(z).min(half),
                    |_| half,
                ),
                side,
            );
            water(world, Waters::Sea, deep, &out, &|_, d| {
                colours.deep(d - sea.shallows)
            });
        }
    }
    if let Some(islands) = &map.islands {
        // Each sheet the part of the map between two distances from the shore.
        let out = |p: Vec3| islands.out_at(p.x, p.z);
        sand(
            world,
            &colours,
            field(half, LIFT[0], &out, (-BEACH, 0.0)),
            &|p| -out(p),
            BEACH,
        );
        water(
            world,
            Waters::Sea,
            field(half, LIFT[1], &out, (0.0, islands.shallows)),
            &out,
            &|_, d| colours.shallows(d / islands.shallows),
        );
        water(
            world,
            Waters::Sea,
            field(half, LIFT[2], &out, (islands.shallows, f32::INFINITY)),
            &out,
            &|_, d| colours.deep(d - islands.shallows),
        );
    }
    if let Some(river) = &map.river {
        // A sheet along the river between two lines off its middle, each `k` of its half width
        // (−1, 0 or 1) and `m` metres on: laid along z, and for a river running west to east its x
        // and z swapped (each triangle turned back up).
        let lay = |v: Vec<Vertex>| {
            if river.runs == Runs::WestEast {
                across(v)
            } else {
                v
            }
        };
        let line =
            |t: f32, (k, m): (f32, f32)| river.middle_at(t) + k * river.width_at(t) * 0.5 + m;
        let band = |along: (f32, f32), lift: f32, a: (f32, f32), b: (f32, f32)| {
            lay(sheet(along, lift, |t| line(t, a), |t| line(t, b)))
        };
        let local = |p: Vec3| river.local(p.x, p.z);
        let wide = |p: Vec3| river.width_at(local(p).0) * 0.5;
        let from_middle = |p: Vec3| {
            let (along, across) = local(p);
            (across - river.middle_at(along)).abs()
        };
        for side in [-1.0f32, 1.0] {
            // Each bank's sand, wet toward the water; then the water from that bank to the middle,
            // so its distance from the shore rises to the middle and falls again.
            let (bank, dry) = ((side, 0.0), (side, side * BANK));
            let (a, b) = if side < 0.0 { (dry, bank) } else { (bank, dry) };
            sand(
                world,
                &colours,
                band((-half, half), LIFT[0], a, b),
                &|p| from_middle(p) - wide(p),
                BANK,
            );
            let (a, b) = if side < 0.0 {
                (bank, (0.0, 0.0))
            } else {
                ((0.0, 0.0), bank)
            };
            water(
                world,
                Waters::River,
                band((-half, half), LIFT[1], a, b),
                &|p| wide(p) - from_middle(p),
                &|p, d| colours.shallows(d / wide(p)),
            );
        }
        for &(from, to) in river.fords.iter() {
            // Over the river's own water, a little longer than the ford so that it fades in.
            let shallow = |p: Vec3, d: f32| {
                let along = local(p).0;
                let into = ((along - from + FORD_FADE).min(to + FORD_FADE - along) / FORD_FADE)
                    .clamp(0.0, 1.0);
                colours
                    .shallows(d / wide(p))
                    .lerp(colours.sand, FORD_SAND * into)
                    .with_w(1.0)
            };
            // In two halves, as the river is, so that each reaches from a bank to the middle.
            for (a, b) in [((-1.0, 0.0), (0.0, 0.0)), ((0.0, 0.0), (1.0, 0.0))] {
                water(
                    world,
                    Waters::River,
                    band((from - FORD_FADE, to + FORD_FADE), LIFT[3], a, b),
                    &|p| wide(p) - from_middle(p),
                    &shallow,
                );
            }
        }
    }
}

/// The palette's colours the water and its sand are drawn in, linear.
struct Colours {
    sand: Vec4,
    shallow: Vec4,
    deep: Vec4,
}

impl Colours {
    fn of(palette: &Palette) -> Self {
        let swatch = |name: &str| match palette.terrain.iter().find(|s| s.name == name) {
            Some(s) => super::albedo(s.colour),
            None => {
                tracing::warn!(
                    swatch = name,
                    "terrain swatch missing from palette.ron; the water drawn grey"
                );
                Vec4::new(0.2, 0.2, 0.2, 1.0)
            }
        };
        Self {
            sand: swatch("sand"),
            shallow: swatch("shallow_water"),
            deep: swatch("deep_water"),
        }
    }

    /// The shallows' colour `across` of the way out over them (0 at the shore, 1 at their edge).
    fn shallows(&self, across: f32) -> Vec4 {
        (self.shallow * (SHORE_LIGHT - (SHORE_LIGHT - 1.0) * across.clamp(0.0, 1.0))).with_w(1.0)
    }

    /// The deep water's colour `past` metres past its edge.
    fn deep(&self, past: f32) -> Vec4 {
        let t = (past / DEEPEST).clamp(0.0, 1.0);
        self.shallow
            .lerp(self.deep, DROP_OFF + (1.0 - DROP_OFF) * t * (2.0 - t))
            .with_w(1.0)
    }
}

/// A sheet of sand, dry `dry` metres from the water (`inland` says how far a point is) and wet at
/// its edge.
fn sand(
    world: &mut World,
    colours: &Colours,
    mut vertices: Vec<Vertex>,
    inland: &dyn Fn(Vec3) -> f32,
    dry: f32,
) {
    for v in &mut vertices {
        let wet = 1.0 - (inland(Vec3::from(v.position)) / dry).clamp(0.0, 1.0);
        v.color = (colours.sand * (1.0 - (1.0 - WET) * wet))
            .with_w(1.0)
            .to_array();
    }
    world.spawn_bundle((
        Transform::new(Vec3::ZERO),
        GlobalTransform::default(),
        MeshData::new(vertices),
        MaterialDesc::new().with_pbr(Vec4::ONE, 0.95, 0.0),
        MeshRenderer::new(),
    ));
}

/// A sheet of `waters`: each vertex how far out from the shore it is (`out` says) in its u, for
/// the surface's foam, whether it is a river's in its v, and the colour `colour` gives it there.
fn water(
    world: &mut World,
    waters: Waters,
    mut vertices: Vec<Vertex>,
    out: &dyn Fn(Vec3) -> f32,
    colour: &dyn Fn(Vec3, f32) -> Vec4,
) {
    for v in &mut vertices {
        let p = Vec3::from(v.position);
        let d = out(p).max(0.0);
        v.color = colour(p, d).to_array();
        v.tex_coords = [d, if waters == Waters::River { 1.0 } else { 0.0 }];
    }
    let mut material = MaterialDesc::new().with_pbr(Vec4::ONE, 0.3, 0.0);
    if let Some(surface) = world.get_resource::<WaterSurface>() {
        material.material_type = MaterialType::CustomSurface(surface.0);
    }
    world.spawn_bundle((
        Transform::new(Vec3::ZERO),
        GlobalTransform::default(),
        MeshData::new(vertices),
        material,
        MeshRenderer::new(),
    ));
}

/// A flat sheet at height `lift` between x = `from(z)` and x = `to(z)`, along z from `along.0` to
/// `along.1`, facing up.
fn sheet(
    along: (f32, f32),
    lift: f32,
    from: impl Fn(f32) -> f32,
    to: impl Fn(f32) -> f32,
) -> Vec<Vertex> {
    let steps = ((along.1 - along.0) / STEP).ceil().max(1.0) as i32;
    let step = (along.1 - along.0) / steps as f32;
    let mut out = Vec::with_capacity(steps as usize * 6);
    let v = |x: f32, z: f32| Vertex {
        position: [x, lift, z],
        normal: [0.0, 1.0, 0.0],
        ..Default::default()
    };
    for i in 0..steps {
        let (z0, z1) = (along.0 + i as f32 * step, along.0 + (i + 1) as f32 * step);
        let (a0, a1, b0, b1) = (from(z0), from(z1), to(z0), to(z1));
        // Two triangles, wound to face up.
        out.extend([
            v(a0, z0),
            v(a1, z1),
            v(b0, z0),
            v(b0, z0),
            v(a1, z1),
            v(b1, z1),
        ]);
    }
    out
}

/// A flat sheet at height `lift` over the map of half extent `half` where `f` is within `range`:
/// a grid of [`FIELD_STEP`] squares, two triangles each, every triangle cut where `f` (taken as
/// running straight across it) leaves the range. Facing up.
fn field(half: f32, lift: f32, f: &dyn Fn(Vec3) -> f32, range: (f32, f32)) -> Vec<Vertex> {
    let n = (2.0 * half / FIELD_STEP).ceil() as i32;
    let at = |i: i32, j: i32| {
        Vec3::new(
            -half + i as f32 * FIELD_STEP,
            lift,
            -half + j as f32 * FIELD_STEP,
        )
    };
    // The values at the grid's corners, once each.
    let values: Vec<f32> = (0..=n)
        .flat_map(|j| (0..=n).map(move |i| (i, j)))
        .map(|(i, j)| f(at(i, j)))
        .collect();
    let value = |i: i32, j: i32| values[(j * (n + 1) + i) as usize];
    let v = |p: Vec3| Vertex {
        position: p.to_array(),
        normal: [0.0, 1.0, 0.0],
        ..Default::default()
    };
    let mut out = Vec::new();
    for j in 0..n {
        for i in 0..n {
            // Wound to face up, as `sheet`'s are: (i, j), (i, j+1), (i+1, j) and (i+1, j), (i, j+1), (i+1, j+1).
            for tri in [
                [(i, j), (i, j + 1), (i + 1, j)],
                [(i + 1, j), (i, j + 1), (i + 1, j + 1)],
            ] {
                let corners: Vec<(Vec3, f32)> =
                    tri.iter().map(|&(a, b)| (at(a, b), value(a, b))).collect();
                if corners.iter().all(|c| c.1 < range.0) || corners.iter().all(|c| c.1 > range.1) {
                    continue;
                }
                let cut = clip(&clip(&corners, range.0, 1.0), range.1, -1.0);
                for k in 1..cut.len().saturating_sub(1) {
                    out.extend([v(cut[0].0), v(cut[k].0), v(cut[k + 1].0)]);
                }
            }
        }
    }
    out
}

/// The part of the convex polygon `poly` (each corner with its value) where `sign` × (value −
/// `edge`) is at least zero, its value taken as running straight between corners.
fn clip(poly: &[(Vec3, f32)], edge: f32, sign: f32) -> Vec<(Vec3, f32)> {
    if !edge.is_finite() {
        return poly.to_vec();
    }
    let inside = |c: &(Vec3, f32)| sign * (c.1 - edge) >= 0.0;
    let mut out = Vec::with_capacity(poly.len() + 1);
    for (k, a) in poly.iter().enumerate() {
        let b = &poly[(k + 1) % poly.len()];
        if inside(a) {
            out.push(*a);
        }
        if inside(a) != inside(b) {
            let t = (edge - a.1) / (b.1 - a.1);
            out.push((a.0.lerp(b.0, t), edge));
        }
    }
    out
}

/// A sheet as it is (`side` 1), or mirrored east to west (−1), each triangle wound back to face up.
fn mirrored(mut vertices: Vec<Vertex>, side: f32) -> Vec<Vertex> {
    if side < 0.0 {
        for v in &mut vertices {
            v.position[0] = -v.position[0];
        }
        for t in vertices.chunks_mut(3) {
            t.swap(1, 2);
        }
    }
    vertices
}

/// A sheet laid along x instead of z: x and z swapped, and each triangle wound back to face up (the
/// swap is a mirror).
fn across(mut vertices: Vec<Vertex>) -> Vec<Vertex> {
    for v in &mut vertices {
        v.position.swap(0, 2);
    }
    for t in vertices.chunks_mut(3) {
        t.swap(1, 2);
    }
    vertices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_covers_its_strip_and_faces_up() {
        let vertices = sheet((-80.0, 80.0), 0.02, |_| 30.0, |_| 40.0);
        assert_eq!(vertices.len(), 160 * 6);
        for t in vertices.chunks(3) {
            let [a, b, c] = [t[0].position, t[1].position, t[2].position].map(Vec3::from);
            assert!((b - a).cross(c - a).y > 0.0, "wound to face up");
            assert!(t.iter().all(|v| (30.0..=40.0).contains(&v.position[0])));
        }
    }

    #[test]
    fn the_deep_water_steps_darker_where_it_begins_and_the_shallows_lighten_at_the_shore() {
        let c = Colours {
            sand: Vec4::ONE,
            shallow: Vec4::new(0.4, 0.5, 0.5, 1.0),
            deep: Vec4::new(0.1, 0.2, 0.2, 1.0),
        };
        assert!(
            c.shallows(0.0).x > c.shallows(1.0).x,
            "lighter at the shore"
        );
        assert!(
            (c.shallows(1.0) - c.shallow).length() < 1e-6,
            "the palette's at the shallows' edge"
        );
        let step = c.shallows(1.0).x - c.deep(0.0).x;
        assert!(
            (step - DROP_OFF * (c.shallow.x - c.deep.x)).abs() < 1e-6,
            "a step at the deep water's edge"
        );
        assert!(
            (c.deep(DEEPEST) - c.deep).length() < 1e-6
                && (c.deep(DEEPEST * 3.0) - c.deep).length() < 1e-6
        );
    }

    #[test]
    fn a_field_sheet_covers_its_band_and_no_more_and_faces_up() {
        // A disc of radius 10: the band from its shore 4 m out.
        let out = |p: Vec3| Vec2::new(p.x, p.z).length() - 10.0;
        let vertices = field(20.0, 0.02, &out, (0.0, 4.0));
        assert!(!vertices.is_empty());
        let mut area = 0.0;
        for t in vertices.chunks(3) {
            let [a, b, c] = [t[0].position, t[1].position, t[2].position].map(Vec3::from);
            let up = (b - a).cross(c - a).y;
            assert!(up >= 0.0, "wound to face up");
            area += up * 0.5;
            assert!(
                t.iter()
                    .all(|v| (-0.2..=4.2).contains(&out(Vec3::from(v.position)))),
                "within the band"
            );
        }
        let ring = std::f32::consts::PI * (14.0f32.powi(2) - 10.0f32.powi(2));
        assert!(
            (area - ring).abs() < ring * 0.03,
            "the ring's area: {area} of {ring}"
        );
    }

    #[test]
    fn a_sheet_laid_along_x_still_faces_up() {
        let vertices = across(sheet((-50.0, -44.0), 0.02, |_| -4.0, |_| 4.0));
        assert_eq!(vertices.len(), 6 * 6);
        for t in vertices.chunks(3) {
            let [a, b, c] = [t[0].position, t[1].position, t[2].position].map(Vec3::from);
            assert!((b - a).cross(c - a).y > 0.0, "wound to face up");
            assert!(t.iter().all(|v| (-50.0..=-44.0).contains(&v.position[0])
                && (-4.0..=4.0).contains(&v.position[2])));
        }
    }
}
