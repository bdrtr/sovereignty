//! The strategy camera (design document, section 10): perspective, 55° tilt, 35° field of view,
//! north always up.
//!
//! The camera looks at a focus point on the ground from 18–45 m up. The focus pans with WASD or
//! the arrow keys, the screen edge and a middle-button drag, and stops at the map's edge. On a
//! touch screen one finger or two drag the ground with them and a pinch zooms ([`RtsCamera::touch`]);
//! the screen's edge, where a finger rests, pans nothing there.

use gizmo::core::input::{mouse, Input};
use gizmo::prelude::*;

/// Tilt below the horizon, degrees.
pub const TILT_DEG: f32 = 55.0;
/// Vertical field of view, degrees.
pub const FOV_DEG: f32 = 35.0;
pub const MIN_HEIGHT: f32 = 18.0;
pub const MAX_HEIGHT: f32 = 45.0;
/// Opening height on PC; phones open at 26 m (phase 5).
pub const START_HEIGHT: f32 = 30.0;
/// The view pans when the pointer is this close to the window's edge, pixels.
const EDGE_PX: f32 = 8.0;
/// Pan speed per metre of height, per second: as quick across the screen from any height.
const PAN_PER_HEIGHT: f32 = 1.1;
/// Height change per wheel line, metres.
const ZOOM_PER_LINE: f32 = 2.0;

/// The camera's state (a resource).
#[derive(Clone, Debug)]
pub struct RtsCamera {
    /// The ground point looked at, world `(x, z)`.
    pub focus: Vec2,
    pub height: f32,
    /// Where the focus may go: `(min, max)`.
    pub bounds: (Vec2, Vec2),
    /// The pointer's last position during a middle-button drag.
    drag_from: Option<Vec2>,
}

impl RtsCamera {
    /// A camera over `focus`, kept within a square of `half_extent` around the origin.
    pub fn new(focus: Vec2, half_extent: f32) -> Self {
        let bounds = (Vec2::splat(-half_extent), Vec2::splat(half_extent));
        Self {
            focus: focus.clamp(bounds.0, bounds.1),
            height: START_HEIGHT,
            bounds,
            drag_from: None,
        }
    }

    /// Centres the view on `at`, as far as the map's edge allows.
    pub fn look_at(&mut self, at: Vec2) {
        self.focus = at.clamp(self.bounds.0, self.bounds.1);
    }

    /// Where the eye is: south of the focus, as far back as the tilt needs.
    pub fn eye(&self) -> Vec3 {
        let back = self.height / TILT_DEG.to_radians().tan();
        Vec3::new(self.focus.x, self.height, self.focus.y + back)
    }

    /// Facing north (−Z), tilted down.
    pub fn rotation() -> Quat {
        Quat::from_rotation_x(-TILT_DEG.to_radians())
    }

    /// One frame of input. `window` is the window's size in pixels; `edges`, whether the pointer at
    /// the screen's edge pans (not under a finger, and not if the player has turned it off);
    /// `speed`, how fast the keys and the edge pan, × the usual (the player's setting).
    pub fn update(&mut self, input: &Input, window: Vec2, dt: f32, edges: bool, speed: f32) {
        let (ax, ay) = input.move_axis();
        let mut pan = Vec2::new(ax, -ay);
        let (mx, my) = input.mouse_position();
        let pointer = Vec2::new(mx, my);
        if edges && self.drag_from.is_none() && input.cursor_inside() && input.is_focused() {
            pan += edge_pan(pointer, window);
        }
        self.focus += pan.clamp_length_max(1.0) * self.height * PAN_PER_HEIGHT * speed * dt;

        // Middle-button drag: the ground under the pointer moves with it.
        if input.is_mouse_button_pressed(mouse::MIDDLE) {
            if let Some(from) = self.drag_from {
                self.focus -= self.ground_moved(pointer - from, window);
            }
            self.drag_from = Some(pointer);
        } else {
            self.drag_from = None;
        }

        self.height =
            (self.height - input.mouse_scroll() * ZOOM_PER_LINE).clamp(MIN_HEIGHT, MAX_HEIGHT);
        self.focus = self.focus.clamp(self.bounds.0, self.bounds.1);
    }

    /// One frame of fingers on a touch screen: the ground under one finger or two moves with them, and
    /// two fingers spreading come closer (by the ratio they spread), pinching go back.
    pub fn touch(&mut self, touch: &gizmo::rts::TouchFrame, window: Vec2) {
        self.focus -= self.ground_moved(touch.pan + touch.two_pan, window);
        if touch.pinch.is_finite() && touch.pinch > 0.0 {
            self.height = (self.height / touch.pinch).clamp(MIN_HEIGHT, MAX_HEIGHT);
        }
        self.focus = self.focus.clamp(self.bounds.0, self.bounds.1);
    }

    /// How far the ground at the middle of the view moves for a drag of `px` window pixels: a pixel
    /// is as many metres across as the view is high over its height, and more along, the ground
    /// seen at a slant.
    fn ground_moved(&self, px: Vec2, window: Vec2) -> Vec2 {
        let distance = self.height / TILT_DEG.to_radians().sin();
        let metres_per_px = 2.0 * distance * (FOV_DEG.to_radians() * 0.5).tan() / window.y.max(1.0);
        Vec2::new(px.x, px.y / TILT_DEG.to_radians().sin()) * metres_per_px
    }

    /// Moves the world's primary camera to this state.
    pub fn apply(&self, world: &mut World) {
        let Some(camera) = world
            .query::<(Entity, &Camera)>()
            .iter()
            .find(|(_, c)| c.primary)
            .map(|(e, _)| e)
        else {
            tracing::warn!("no primary camera to move");
            return;
        };
        if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(camera) {
            t.position = self.eye();
            t.rotation = Self::rotation();
        }
    }
}

/// −1, 0 or 1 on each axis, by how close the pointer is to the window's edges.
fn edge_pan(pointer: Vec2, window: Vec2) -> Vec2 {
    let axis = |p: f32, size: f32| {
        if p <= EDGE_PX {
            -1.0
        } else if p >= size - EDGE_PX {
            1.0
        } else {
            0.0
        }
    };
    Vec2::new(axis(pointer.x, window.x), axis(pointer.y, window.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_eye_looks_at_the_focus() {
        let cam = RtsCamera::new(Vec2::new(10.0, -20.0), 80.0);
        let eye = cam.eye();
        let forward = RtsCamera::rotation() * Vec3::NEG_Z;
        let ground = eye + forward * (-eye.y / forward.y);
        assert!(
            ground.distance(Vec3::new(10.0, 0.0, -20.0)) < 1e-3,
            "{ground:?}"
        );
    }

    #[test]
    fn fingers_drag_the_ground_and_a_pinch_zooms() {
        let window = Vec2::new(1280.0, 720.0);
        let mut cam = RtsCamera::new(Vec2::ZERO, 80.0);
        // The ground point under the middle of the view follows a finger dragged from it.
        let drag = gizmo::rts::TouchFrame {
            pan: Vec2::new(100.0, 0.0),
            ..Default::default()
        };
        cam.touch(&drag, window);
        assert!(cam.focus.x < 0.0 && cam.focus.y == 0.0, "{:?}", cam.focus);
        let up = gizmo::rts::TouchFrame {
            pan: Vec2::new(0.0, -100.0),
            ..Default::default()
        };
        let before = cam.focus;
        cam.touch(&up, window);
        assert!(
            cam.focus.y > before.y,
            "dragging up looks further south: {:?}",
            cam.focus
        );
        let spread = gizmo::rts::TouchFrame {
            pinch: 1.5,
            ..Default::default()
        };
        cam.touch(&spread, window);
        assert_eq!(cam.height, START_HEIGHT / 1.5);
        let pinch = gizmo::rts::TouchFrame {
            pinch: 0.1,
            ..Default::default()
        };
        cam.touch(&pinch, window);
        assert_eq!(cam.height, MAX_HEIGHT);
    }

    #[test]
    fn the_focus_stays_on_the_map() {
        let cam = RtsCamera::new(Vec2::new(500.0, -500.0), 80.0);
        assert_eq!(cam.focus, Vec2::new(80.0, -80.0));
    }

    #[test]
    fn the_edges_pan_outward() {
        let window = Vec2::new(1280.0, 720.0);
        assert_eq!(
            edge_pan(Vec2::new(2.0, 360.0), window),
            Vec2::new(-1.0, 0.0)
        );
        assert_eq!(
            edge_pan(Vec2::new(640.0, 719.0), window),
            Vec2::new(0.0, 1.0)
        );
        assert_eq!(edge_pan(Vec2::new(640.0, 360.0), window), Vec2::ZERO);
    }
}
