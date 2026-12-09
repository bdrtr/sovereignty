//! The logistics view (design document, section 2: "L key: lines, depot fill, flow arrows"),
//! turned on and off with L. Drawn on the ground, over everything else there, for the viewer's own
//! things:
//!
//! - each ox cart route as a line from the store it loads at to the one it unloads at, with
//!   arrows along it the way the goods go;
//! - every drop-off outlined: green if it writes to the main stock; a local store yellow if roads
//!   join it to a town center (section 2's "connected"), orange if not;
//! - under each local store with a capacity, a bar of how full it is, green to red.
//!
//! Rebuilt only when what it shows changes.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::asset::primitives::ribbon::{ribbon_data, Ribbon};
use gizmo::renderer::components::MeshData;

use super::Viewer;
use crate::sim::{depot, route_ends, Construction, SimBuilding, SimId, SimIndex, SimUnit, Store};

const KEY: &str = "l";
/// Over the ground and the roads (0.03), metres.
const LIFT: f32 = 0.12;
/// Between two arrows along a route, metres.
const ARROW_EVERY: f32 = 6.0;

const ROUTE: Vec4 = Vec4::new(0.20, 0.55, 0.95, 1.0);
const MAIN: Vec4 = Vec4::new(0.35, 0.85, 0.40, 1.0);
const LOCAL: Vec4 = Vec4::new(0.90, 0.40, 0.08, 1.0);
const CONNECTED: Vec4 = Vec4::new(0.95, 0.85, 0.25, 1.0);
const EMPTY: Vec4 = Vec4::new(0.12, 0.10, 0.08, 1.0);
const FULL: Vec4 = Vec4::new(0.90, 0.25, 0.20, 1.0);

/// The colours above are as seen on screen (sRGB); the unlit material takes linear ones.
fn linear(c: Vec4) -> Vec4 {
    Vec4::new(c.x.powf(2.2), c.y.powf(2.2), c.z.powf(2.2), c.w)
}

/// Whether the view is on, and what it last drew (a resource).
#[derive(Default)]
pub struct LogisticsView {
    pub on: bool,
    drawn: Option<(Shown, Vec<Entity>)>,
}

/// What the view shows, to tell when it has changed.
#[derive(Clone, Debug, Default, PartialEq)]
struct Shown {
    /// Each route once: from, to (centres on the ground).
    routes: Vec<(SimId, SimId, Vec2, Vec2)>,
    /// Each drop-off: centre, footprint, how it stands, how full (twentieths) if it has a capacity.
    depots: Vec<(SimId, Vec2, Vec2, Standing, Option<u32>)>,
}

/// How a drop-off stands toward the main stock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Standing {
    Main,
    Connected,
    Local,
}

pub(super) fn update(world: &mut World) {
    let pressed = world
        .get_resource::<Input>()
        .is_some_and(|i| code_from_name(KEY).is_some_and(|k| i.is_key_just_pressed(k)));
    let mut view = world.remove_resource::<LogisticsView>().unwrap_or_default();
    if pressed {
        view.on = !view.on;
        tracing::debug!(on = view.on, "logistics view");
    }
    let shown = if view.on { gather(world) } else { None };
    if view.drawn.as_ref().map(|(s, _)| s) != shown.as_ref() {
        for e in view.drawn.take().map(|(_, es)| es).unwrap_or_default() {
            if let Some(e) = world.live(e) {
                world.despawn(e);
            }
        }
        if let Some(shown) = shown {
            let entities = draw(world, &shown);
            view.drawn = Some((shown, entities));
        }
    }
    world.insert_resource(view);
}

fn gather(world: &World) -> Option<Shown> {
    let viewer = world.get_resource::<Viewer>()?.player;
    let index = world.get_resource::<SimIndex>()?;
    let buildings = world.query::<(&SimBuilding, &Transform)>();
    let units = world.query::<&SimUnit>();
    let held = world.query::<&Store>();
    let sites = world.query::<&Construction>();
    let flat = |e: Entity| {
        buildings
            .get(e)
            .map(|(b, t)| (b.id, Vec2::new(t.position.x, t.position.z)))
    };
    let mut shown = Shown::default();
    for (_, e) in index.iter() {
        if units.get(e).is_some_and(|u| u.owner == viewer) {
            if let Some(((from, a), (to, b))) =
                route_ends(world, e).and_then(|(f, t)| Some((flat(f)?, flat(t)?)))
            {
                if !shown.routes.iter().any(|r| r.0 == from && r.1 == to) {
                    shown.routes.push((from, to, a, b));
                }
            }
        }
        let Some((b, t)) = buildings.get(e) else {
            continue;
        };
        if b.owner != viewer || b.accepts.is_empty() || sites.get(e).is_some() {
            continue;
        }
        let main = depot::is_main(world, e);
        let fill = (!main)
            .then(|| depot::capacity(world, e))
            .flatten()
            .map(|of| {
                let total = held.get(e).map_or(0, |s| s.total());
                ((total * 20) / u64::from(of).max(1)).min(20) as u32
            });
        let standing = if main {
            Standing::Main
        } else if depot::is_connected(world, e) {
            Standing::Connected
        } else {
            Standing::Local
        };
        shown.depots.push((
            b.id,
            Vec2::new(t.position.x, t.position.z),
            b.footprint,
            standing,
            fill,
        ));
    }
    Some(shown)
}

fn draw(world: &mut World, shown: &Shown) -> Vec<Entity> {
    let flat = super::ground::heights(world);
    let line = |width: f32| Ribbon {
        lift: LIFT,
        skirt: 0.0,
        ..Ribbon::new(width)
    };
    let mut parts: Vec<(Vec4, Vec<gizmo::renderer::renderer::Vertex>)> = Vec::new();
    // Routes, and arrows along them.
    let mut route = Vec::new();
    for &(_, _, a, b) in &shown.routes {
        route.extend(ribbon_data(&[a, b], &line(0.45), &flat));
        let dir = (b - a).normalize_or_zero();
        let length = a.distance(b);
        let mut at = ARROW_EVERY * 0.5;
        while at + 1.0 < length {
            // A head tapering forward: three short strips, each narrower.
            for (k, width) in [1.6f32, 1.1, 0.6].into_iter().enumerate() {
                let start = a + dir * (at + k as f32 * 0.3);
                route.extend(ribbon_data(
                    &[start, start + dir * 0.3],
                    &line(width),
                    &flat,
                ));
            }
            at += ARROW_EVERY;
        }
    }
    parts.push((ROUTE, route));
    // Outlines, and fill bars.
    let (mut main, mut connected, mut local, mut empty) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut fills: Vec<(Vec4, Vec<_>)> = Vec::new();
    for &(_, c, size, standing, fill) in &shown.depots {
        let h = size * 0.5 + Vec2::splat(0.6);
        let corners = [
            c + Vec2::new(-h.x, -h.y),
            c + Vec2::new(h.x, -h.y),
            c + Vec2::new(h.x, h.y),
            c + Vec2::new(-h.x, h.y),
            c + Vec2::new(-h.x, -h.y),
        ];
        let outline = match standing {
            Standing::Main => &mut main,
            Standing::Connected => &mut connected,
            Standing::Local => &mut local,
        };
        for w in corners.windows(2) {
            outline.extend(ribbon_data(&[w[0], w[1]], &line(0.3), &flat));
        }
        if let Some(twentieths) = fill {
            let z = c.y + h.y + 0.9;
            let (left, right) = (c.x - size.x * 0.5, c.x + size.x * 0.5);
            empty.extend(ribbon_data(
                &[Vec2::new(left, z), Vec2::new(right, z)],
                &line(0.7),
                &flat,
            ));
            if twentieths > 0 {
                let f = twentieths as f32 / 20.0;
                let colour = MAIN.lerp(FULL, f);
                let bar = Ribbon {
                    lift: LIFT + 0.01,
                    ..line(0.5)
                };
                fills.push((
                    colour,
                    ribbon_data(
                        &[Vec2::new(left, z), Vec2::new(left + size.x * f, z)],
                        &bar,
                        &flat,
                    ),
                ));
            }
        }
    }
    parts.extend([
        (MAIN, main),
        (CONNECTED, connected),
        (LOCAL, local),
        (EMPTY, empty),
    ]);
    parts.extend(fills);
    parts
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(colour, vertices)| {
            world.spawn_bundle((
                Transform::new(Vec3::ZERO),
                GlobalTransform::default(),
                MeshData::new(vertices),
                MaterialDesc::new().with_unlit(linear(colour)),
                MeshRenderer::new(),
            ))
        })
        .collect()
}
