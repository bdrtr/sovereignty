//! Stand-in shapes until the models are drawn in the game (phase 2): every object is a few
//! primitives sized by what it is, in palette colours.

use gizmo::prelude::*;

/// One primitive of a placeholder body, relative to the view's root on the ground.
pub struct Part {
    pub transform: Transform,
    /// A built-in mesh: `standard_cube`, `cylinder`, `cone`, `sphere` (each spans -1..1).
    pub mesh: &'static str,
    pub colour: Vec4,
}

fn part(at: Vec3, half: Vec3, mesh: &'static str, colour: Vec4) -> Part {
    Part {
        transform: Transform::new(at).with_scale(half),
        mesh,
        colour,
    }
}

/// Half extents of a foot soldier's box: about 2.3 m tall (design document, section 10: units at
/// 1.3× real scale).
pub const INFANTRY_HALF_EXTENTS: Vec3 = Vec3::new(0.35, 1.15, 0.35);
/// A rider and horse, longer than tall.
const CAVALRY_HALF_EXTENTS: Vec3 = Vec3::new(0.45, 1.3, 1.0);

/// A hull, long and low, until the ships are drawn.
const SHIP_HALF_EXTENTS: Vec3 = Vec3::new(0.9, 0.8, 2.2);

/// A carrier — a wagon — low and square from above, until it is drawn: a placeholder does not turn
/// to face its way, and a long box would lie across the rails half the time.
const CART_HALF_EXTENTS: Vec3 = Vec3::new(0.8, 0.7, 0.8);

pub fn half_extents(tags: &[String]) -> Vec3 {
    if tags.iter().any(|t| t == "ship") {
        SHIP_HALF_EXTENTS
    } else if tags.iter().any(|t| t == "cavalry") {
        CAVALRY_HALF_EXTENTS
    } else if tags.iter().any(|t| t == "carrier") {
        CART_HALF_EXTENTS
    } else {
        INFANTRY_HALF_EXTENTS
    }
}

/// A unit: one box in its owner's colour.
pub fn unit_body(half: Vec3, owner: Vec4) -> Vec<Part> {
    vec![part(Vec3::Y * half.y, half, "standard_cube", owner)]
}

/// How tall a building's box stands, metres: bigger footprints stand taller.
pub fn building_height(footprint: Vec2) -> f32 {
    2.5 + 0.3 * footprint.max_element()
}

/// A building: a timber box over its footprint (a little inside it, so neighbours read apart) and
/// a band of its owner's colour on top.
pub fn building_body(footprint: Vec2, timber: Vec4, owner: Vec4) -> Vec<Part> {
    let h = building_height(footprint);
    let half = Vec3::new(footprint.x * 0.45, h * 0.5, footprint.y * 0.45);
    vec![
        part(Vec3::Y * half.y, half, "standard_cube", timber),
        part(
            Vec3::Y * (h + 0.15),
            Vec3::new(half.x * 0.6, 0.15, half.z * 0.6),
            "standard_cube",
            owner,
        ),
    ]
}

/// How high a bridge's deck lies, metres: its top.
pub const DECK_HEIGHT: f32 = 0.7;

/// A bridge: a timber deck the length of its footprint and a little narrower, over the water, a
/// low rail along each long side, and its owner's colour on the rails' four ends.
pub fn deck_body(footprint: Vec2, timber: Vec4, owner: Vec4) -> Vec<Part> {
    let along_x = footprint.x >= footprint.y;
    let (length, width) = if along_x {
        (footprint.x, footprint.y)
    } else {
        (footprint.y, footprint.x)
    };
    // Lengthwise, up and crosswise, back into x, y and z: for a place and for a half extent alike.
    let at = |l: f32, y: f32, w: f32| {
        if along_x {
            Vec3::new(l, y, w)
        } else {
            Vec3::new(w, y, l)
        }
    };
    let (deck, rail) = (0.15, 0.3);
    let side = width * 0.45 - 0.1;
    let mut parts = vec![part(
        at(0.0, DECK_HEIGHT - deck, 0.0),
        at(length * 0.5, deck, width * 0.45),
        "standard_cube",
        timber,
    )];
    for w in [-side, side] {
        parts.push(part(
            at(0.0, DECK_HEIGHT + rail, w),
            at(length * 0.5, rail, 0.1),
            "standard_cube",
            timber,
        ));
        for l in [-1.0, 1.0] {
            parts.push(part(
                at(l * (length * 0.5 - 0.2), DECK_HEIGHT + 2.0 * rail + 0.1, w),
                Vec3::splat(0.2),
                "standard_cube",
                owner,
            ));
        }
    }
    parts
}

/// The colours a resource node is drawn in.
pub struct NodeColours {
    pub wood: Vec4,
    pub leaf: Vec4,
    pub leaf_dark: Vec4,
    pub berry: Vec4,
    pub coat: Vec4,
}

/// An arrow: a thin shaft along +Z.
pub fn arrow_body(wood: Vec4) -> Vec<Part> {
    // Thicker than a real shaft, so it can be seen from the game camera's 30 m.
    vec![part(
        Vec3::ZERO,
        Vec3::new(0.06, 0.06, 0.55),
        "standard_cube",
        wood,
    )]
}

/// A ball in flight, or a stone: `radius` metres, larger than a real one so it is seen.
pub fn ball_body(colour: Vec4, radius: f32) -> Vec<Part> {
    vec![part(Vec3::ZERO, Vec3::splat(radius), "sphere", colour)]
}

/// A resource node by its kind; an unknown kind is a plain grey block.
pub fn node_body(kind: &str, c: &NodeColours) -> Vec<Part> {
    match kind {
        "tree" => vec![
            part(Vec3::Y * 1.2, Vec3::new(0.3, 1.2, 0.3), "cylinder", c.wood),
            part(Vec3::Y * 3.4, Vec3::new(1.7, 1.4, 1.7), "cone", c.leaf_dark),
            part(Vec3::Y * 5.0, Vec3::new(1.2, 1.2, 1.2), "cone", c.leaf),
        ],
        "berry_bush" => vec![
            part(Vec3::Y * 0.7, Vec3::splat(0.75), "sphere", c.leaf),
            // Berries sit on the bush's surface (0.74 m from its centre), on the top half, so they
            // are what tells a bush from a tree top from the game camera.
            part(
                Vec3::new(0.37, 1.2, 0.37),
                Vec3::splat(0.16),
                "sphere",
                c.berry,
            ),
            part(
                Vec3::new(-0.49, 1.2, 0.25),
                Vec3::splat(0.16),
                "sphere",
                c.berry,
            ),
            part(
                Vec3::new(0.074, 1.3, -0.44),
                Vec3::splat(0.16),
                "sphere",
                c.berry,
            ),
            part(
                Vec3::new(0.6, 1.0, -0.26),
                Vec3::splat(0.16),
                "sphere",
                c.berry,
            ),
            part(
                Vec3::new(-0.29, 1.3, -0.22),
                Vec3::splat(0.16),
                "sphere",
                c.berry,
            ),
            part(
                Vec3::new(-0.075, 1.1, 0.63),
                Vec3::splat(0.16),
                "sphere",
                c.berry,
            ),
        ],
        "deer" => vec![
            part(
                Vec3::Y * 1.25,
                Vec3::new(0.2, 0.28, 0.65),
                "standard_cube",
                c.coat,
            ),
            part(
                Vec3::new(0.0, 1.8, -0.7),
                Vec3::new(0.12, 0.25, 0.15),
                "standard_cube",
                c.coat,
            ),
        ],
        _ => vec![part(
            Vec3::Y * 0.5,
            Vec3::splat(0.5),
            "standard_cube",
            Vec4::new(0.5, 0.5, 0.5, 1.0),
        )],
    }
}
