//! The controls, on F1: a panel listing every key and click the game answers to, opened and closed
//! with F1. A hint along the top says it is there.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::renderer::text::FontId;

use super::{label, node, place, set_text, WOOD};

const KEY: &str = "f1";
const WIDTH: f32 = 700.0;
const HEIGHT: f32 = 340.0;

/// What the panel says: the bindings of `view::camera`, `gizmo::rts` and `control`.
const CONTROLS: &str = "\
Camera: W A S D or the arrow keys, the screen's edge, middle-button drag; wheel to zoom

Select: click, or drag a box; double-click selects that kind on screen; Shift adds
Order: right-click the ground to move, a tree or bush to gather, a foundation to build,
           an enemy to attack; Shift queues the order
           (the icon beside the pointer says what a right click there will do)
Groups: Ctrl + 1–9 stores the selection, 1–9 brings it back
Idle villager: . (full stop) selects the next one
Logistics: L shows ox cart routes, which depots feed the main stock, and how full stores are
Ox carts, transports, wagons: right-click one of your stores to haul from it, Shift +
           right-click the one to unload at; drag a road or rails from end to end, a bridge
           from bank to bank; a wagon loads at a station with rails beside it

Command grid (bottom right), by its keys:
   R T Y U    build: house, barracks, lumber camp, town center
                     train (a building: Shift trains five)
   F G H J    stop; G repeats training
   V B N M    stance: aggressive, defensive, stand ground, passive

The raids come at the times along the top. Lose every town center, castle and
soldier and you lose; F10 surrenders.

F1 closes this.";

pub(super) struct Help {
    hint: Entity,
    panel: Entity,
    text: Entity,
    open: bool,
}

impl Help {
    pub(super) fn spawn(world: &mut World, font: FontId) -> Self {
        let hint = label(world, font, 15.0, TextAnchor::CenterRight);
        set_text(world, hint, "F1 — controls");
        let panel = node(world, WOOD, 2.0);
        let text = label(world, font, 16.0, TextAnchor::TopLeft);
        set_text(world, text, CONTROLS);
        Self { hint, panel, text, open: false }
    }

    pub(super) fn update(&mut self, world: &mut World, window: Vec2) {
        let pressed = world.get_resource::<Input>().is_some_and(|i| code_from_name(KEY).is_some_and(|k| i.is_key_just_pressed(k)));
        if pressed {
            self.open = !self.open;
            tracing::debug!(open = self.open, "controls panel");
        }
        place(world, self.hint, Vec2::new(window.x - 216.0, 48.0), Vec2::new(200.0, 24.0), !self.open);
        let at = Vec2::new((window.x - WIDTH) / 2.0, (window.y - HEIGHT) / 2.0);
        place(world, self.panel, at, Vec2::new(WIDTH, HEIGHT), self.open);
        place(world, self.text, at + Vec2::new(20.0, 18.0), Vec2::new(WIDTH - 40.0, HEIGHT - 36.0), self.open);
    }
}
