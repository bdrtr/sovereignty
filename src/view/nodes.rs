//! Resource nodes as they are worked (design document, section 13): what is taken from a node shows.
//! View only: the simulation's `remaining` is read, never written.
//!
//! - **What is taken goes.** A gold mine's rocks and a bush shrink as they are worked, a field's crop
//!   stands lower as it is harvested (and grows back when it is sown again), a deer being cut up
//!   lies on its side and gets smaller.
//! - **A tree falls.** A tree worked out does not vanish: it topples, sideways across the screen,
//!   slowly and then fast, throws up dust where its crown lands, lies a moment and sinks into the
//!   ground; a stump is left where it stood, for a while, then it too goes.
//!
//! What is out of the viewer's sight just goes, as before: nothing hidden is told by a fall.

use gizmo::core::hierarchy::HierarchyExt;
use gizmo::prelude::*;

use crate::sim::economy::MICRO;
use crate::sim::{SimClock, SimResource, HZ};

/// How long a tree takes to fall, seconds; how long it lies; how long it takes to sink, and how
/// deep it goes, metres.
const FALL_SECONDS: f32 = 1.4;
const LIE_SECONDS: f32 = 2.5;
const SINK_SECONDS: f32 = 1.5;
const SINK_DEPTH: f32 = 1.5;
/// How far from its foot a fallen tree's crown lands, metres (the dust is thrown up there).
const CROWN: f32 = 4.0;
/// The most a tree's fall turns away from straight across the screen, radians.
const FALL_SPREAD: f32 = 0.5;
/// A stump: its radius and height, metres; how long it stands, seconds.
const STUMP_RADIUS: f32 = 0.28;
const STUMP_HEIGHT: f32 = 0.45;
const STUMP_SECONDS: u64 = 45;
/// How long a deer takes to lie down once it is first cut, seconds.
const LIE_DOWN_SECONDS: f32 = 0.5;

/// How a kind of node shows what is taken from it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wears {
    /// Shrinks to `least` of its size, worked out.
    Shrinks { least: f32 },
    /// Stands lower, to `least` of its height.
    Lowers { least: f32 },
    /// Lies on its side once cut, and shrinks.
    LiesDown,
    /// Shows nothing until it goes (a tree falls then; a shoal of fish just goes).
    Stands,
}

fn wears(kind: &str) -> Wears {
    match kind {
        "gold_mine" => Wears::Shrinks { least: 0.4 },
        "berry_bush" => Wears::Shrinks { least: 0.45 },
        "farm_field" => Wears::Lowers { least: 0.25 },
        "deer" => Wears::LiesDown,
        _ => Wears::Stands,
    }
}

/// A node's view: what it held when whole, and how far it has lain down.
#[derive(Clone, Copy, Debug)]
pub(super) struct Node {
    wears: Wears,
    /// The most it has been seen to hold (its data's amount, or more), micro-units.
    full: u64,
    /// How far a deer is lain down, 0 to 1.
    down: f32,
}
gizmo::core::impl_component!(Node);

/// A tree falling: seconds since it began, and the axis it turns about (horizontal, through its
/// foot).
#[derive(Clone, Copy, Debug)]
struct Falling {
    since: f32,
    axis: Vec3,
    landed: bool,
}
gizmo::core::impl_component!(Falling);

/// A stump, taken away at simulation step `until`.
#[derive(Clone, Copy, Debug)]
struct Stump {
    until: u64,
}
gizmo::core::impl_component!(Stump);

/// Marks a new node's view (its root) to show what is taken from it.
pub(super) fn attach(world: &mut World, root: Entity, r: &SimResource) {
    let amount = world
        .get_resource::<crate::data::GameData>()
        .and_then(|d| d.resources.get(&r.kind).map(|def| def.amount))
        .unwrap_or(0);
    let full = (u64::from(amount) * MICRO).max(r.remaining).max(1);
    if let Some(root) = world.live(root) {
        world.add_component(
            root,
            Node {
                wears: wears(&r.kind),
                full,
                down: 0.0,
            },
        );
    }
}

/// Node view `view`, standing on the ground at `at`, as `r` stands now. `dt` in seconds.
pub(super) fn show(world: &mut World, view: Entity, r: &SimResource, at: Vec3, dt: f32) {
    let Some(mut node) = world.query::<&Node>().get(view).copied() else {
        return;
    };
    node.full = node.full.max(r.remaining);
    let left = r.remaining as f32 / node.full as f32;
    if node.wears == Wears::LiesDown && left < 1.0 {
        node.down = (node.down + dt / LIE_DOWN_SECONDS).min(1.0);
    }
    let (scale, rotation, lift) = look(node.wears, left, node.down);
    if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(view) {
        t.scale = scale;
        t.rotation = rotation;
        t.position = at + Vec3::Y * lift;
    }
    if let Some(mut n) = world.query_mut::<&mut Node>().get_mut(view) {
        *n = node;
    }
}

/// The size, turn and lift of a node of `wears` with `left` of it (0 to 1) and lain `down` (0 to 1).
fn look(wears: Wears, left: f32, down: f32) -> (Vec3, Quat, f32) {
    let left = left.clamp(0.0, 1.0);
    match wears {
        Wears::Shrinks { least } => (
            Vec3::splat(least + (1.0 - least) * left.sqrt()),
            Quat::IDENTITY,
            0.0,
        ),
        Wears::Lowers { least } => (
            Vec3::new(1.0, least + (1.0 - least) * left, 1.0),
            Quat::IDENTITY,
            0.0,
        ),
        Wears::LiesDown => {
            // Over on its side, its back raised off the ground it would otherwise sink into.
            let eased = 1.0 - (1.0 - down) * (1.0 - down);
            (
                Vec3::splat(0.5 + 0.5 * left),
                Quat::from_rotation_z(eased * std::f32::consts::FRAC_PI_2),
                0.25 * eased,
            )
        }
        Wears::Stands => (Vec3::ONE, Quat::IDENTITY, 0.0),
    }
}

/// Whether node view `view` falls when it goes (a tree), rather than just going.
pub(super) fn falls(world: &World, view: Entity) -> bool {
    world
        .query::<&super::models::ModelKind>()
        .get(view)
        .is_some_and(|k| k.name().starts_with("tree"))
}

/// Tree view `view` (its simulation object gone) begins to fall, sideways across the screen, and
/// a stump is left where it stood. `id` spreads which way.
pub(super) fn fell(world: &mut World, view: Entity, id: u32) {
    let side = if id.is_multiple_of(2) { 1.0 } else { -1.0 };
    let spread = ((id.wrapping_mul(0x9E37_79B9) >> 8) as f32 / (1u32 << 24) as f32 - 0.5)
        * 2.0
        * FALL_SPREAD;
    // Falling toward +x turns it about -z; the spread swings that axis about the vertical.
    let axis = Quat::from_rotation_y(spread) * Vec3::new(0.0, 0.0, -side);
    world.remove_component::<gizmo::rts::Selectable>(view);
    world.remove_component::<super::SimView>(view);
    world.add_component(
        view,
        Falling {
            since: 0.0,
            axis,
            landed: false,
        },
    );
    let at = world.query::<&Transform>().get(view).map(|t| t.position);
    if let Some(at) = at {
        stump(world, at);
    }
}

/// A stump at `at` (on the ground).
fn stump(world: &mut World, at: Vec3) {
    let colour = world
        .get_resource::<crate::data::GameData>()
        .and_then(|d| {
            d.palette
                .materials
                .iter()
                .find(|s| s.name == "dark_timber")
                .map(|s| super::albedo(s.colour))
        })
        .unwrap_or(Vec4::new(0.1, 0.05, 0.02, 1.0));
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    world.spawn_bundle((
        Transform::new(at + Vec3::Y * STUMP_HEIGHT * 0.5).with_scale(Vec3::new(
            STUMP_RADIUS,
            STUMP_HEIGHT * 0.5,
            STUMP_RADIUS,
        )),
        GlobalTransform::default(),
        MeshSource("cylinder".into()),
        MaterialDesc::new().with_pbr(colour, 0.9, 0.0),
        MeshRenderer::new(),
        Stump {
            until: now + STUMP_SECONDS * u64::from(HZ),
        },
    ));
}

/// Falling trees fall on, lie and sink, and are taken away; old stumps go. `dt` in seconds.
pub(super) fn update(world: &mut World, dt: f32) {
    let falling: Vec<(Entity, Falling)> = world
        .query::<(Entity, &Falling)>()
        .iter()
        .map(|(e, f)| (e, *f))
        .collect();
    for (e, mut f) in falling {
        f.since += dt;
        let (angle, sink) = fall(f.since);
        if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(e) {
            t.rotation = Quat::from_axis_angle(f.axis, angle);
            t.position.y -= sink * dt;
        }
        if !f.landed && f.since >= FALL_SECONDS {
            f.landed = true;
            let at = world.query::<&Transform>().get(e).map(|t| t.position);
            if let Some(at) = at {
                // Where the crown came down: the foot, a tree's length along the way it fell.
                let toward = f.axis.cross(Vec3::Y).normalize_or_zero();
                super::effects::burst(
                    world,
                    at.with_y(at.y.max(0.0)) + toward * CROWN,
                    super::effects::Burst::Fell,
                );
            }
        }
        if f.since >= FALL_SECONDS + LIE_SECONDS + SINK_SECONDS {
            world.despawn_recursive(e);
        } else if let Some(mut c) = world.query_mut::<&mut Falling>().get_mut(e) {
            *c = f;
        }
    }
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let old: Vec<Entity> = world
        .query::<(Entity, &Stump)>()
        .iter()
        .filter(|(_, s)| s.until <= now)
        .map(|(e, _)| e)
        .collect();
    for e in old {
        world.despawn(e);
    }
}

/// A falling tree `since` seconds after it began: how far over it is, radians, and how fast it
/// sinks, metres a second.
fn fall(since: f32) -> (f32, f32) {
    let right = std::f32::consts::FRAC_PI_2;
    if since < FALL_SECONDS {
        // Slowly at first, then fast: as a weight tipping over.
        let k = since / FALL_SECONDS;
        return (right * k * k, 0.0);
    }
    let after = since - FALL_SECONDS;
    // A bounce as it lands, then lying, then sinking.
    let bounce = (after / 0.3).min(1.0);
    let angle = right - 0.07 * (std::f32::consts::PI * bounce).sin();
    let sink = if after > LIE_SECONDS {
        SINK_DEPTH / SINK_SECONDS
    } else {
        0.0
    };
    (angle, sink)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_taken_from_a_node_shows_and_a_field_grows_back() {
        let mine = wears("gold_mine");
        let (whole, _, _) = look(mine, 1.0, 0.0);
        let (half, _, _) = look(mine, 0.5, 0.0);
        let (out, _, _) = look(mine, 0.0, 0.0);
        assert_eq!(whole, Vec3::ONE);
        assert!(
            half.x < 1.0 && half.x > out.x && (out.x - 0.4).abs() < 1e-5,
            "{half} {out}"
        );
        let (crop, _, _) = look(wears("farm_field"), 0.5, 0.0);
        assert!(
            crop.y < 1.0 && crop.x == 1.0,
            "a field stands lower, as wide: {crop}"
        );
        let (deer, turned, lift) = look(Wears::LiesDown, 0.9, 1.0);
        assert!(
            deer.x < 1.0 && turned.angle_between(Quat::IDENTITY) > 1.5 && lift > 0.0,
            "a deer cut up lies on its side"
        );
        assert_eq!(
            look(wears("tree"), 0.1, 0.0).0,
            Vec3::ONE,
            "a tree stands until it falls"
        );
    }

    #[test]
    fn a_tree_tips_slowly_then_fast_lands_with_a_bounce_lies_and_sinks() {
        let (start, _) = fall(0.0);
        let (early, _) = fall(FALL_SECONDS * 0.3);
        let (late, _) = fall(FALL_SECONDS * 0.9);
        assert!(start == 0.0 && early < 0.15 && late > 1.2, "{early} {late}");
        let (bounced, lying_sink) = fall(FALL_SECONDS + 0.15);
        assert!(bounced < std::f32::consts::FRAC_PI_2 && lying_sink == 0.0);
        let (down, sink) = fall(FALL_SECONDS + LIE_SECONDS + 0.5);
        assert!((down - std::f32::consts::FRAC_PI_2).abs() < 1e-4 && sink > 0.0);
    }
}
