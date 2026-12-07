//! The controls, on F1: a panel listing every key and click the game answers to, opened and closed
//! with F1. A hint in the strip, beside the age, says it is there.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{label, panel, place, raise, set_text, Fittings, OVER};

const KEY: &str = "f1";
const WIDTH: f32 = 700.0;
/// A line of the 16 px face, and the room above and below the text, pixels.
const LINE: f32 = 16.5;
const PAD: f32 = 18.0;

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
    fittings: Fittings,
    text: Entity,
    open: bool,
}

impl Help {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let hint = label(world, fonts.body, 15.0, TextAnchor::CenterRight);
        set_text(world, hint, "F1  Controls");
        let panel = panel(world, 2.0);
        let text = label(world, fonts.body, 16.0, TextAnchor::TopLeft);
        set_text(world, text, CONTROLS);
        raise(world, &[panel, text], OVER);
        Self { hint, panel, fittings: Fittings::spawn(world, true), text, open: false }
    }

    pub(super) fn update(&mut self, world: &mut World, window: Vec2) {
        let pressed = world.get_resource::<Input>().is_some_and(|i| code_from_name(KEY).is_some_and(|k| i.is_key_just_pressed(k)));
        if pressed {
            self.open = !self.open;
            tracing::debug!(open = self.open, "controls panel");
        }
        let (hint_at, hint_size) = super::strip::hint_box(window);
        // (a key's hint, so not on a touch screen)
        place(world, self.hint, hint_at, hint_size, !super::touch_first(world));
        // As tall as its lines.
        let size = Vec2::new(WIDTH, CONTROLS.lines().count() as f32 * LINE + 2.0 * PAD);
        let at = ((window - size) / 2.0).max(Vec2::ZERO);
        place(world, self.panel, at, size, self.open);
        self.fittings.place(world, at, size, self.open);
        place(world, self.text, at + Vec2::new(20.0, PAD), size - Vec2::new(40.0, 2.0 * PAD), self.open);
    }
}
