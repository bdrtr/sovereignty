//! Giving up the match (design document, section 8: "oyuncu istediği an teslim olabilir"): F10
//! asks, Enter gives up, F10 again thinks better of it. Asked only while the match goes on.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{label, panel, place, raise, set_text, Fittings, OVER};
use crate::sim::Outcome;

const ASK: &str = "f10";
const YES: &str = "enter";
const WIDTH: f32 = 420.0;
const HEIGHT: f32 = 110.0;

pub(super) struct Surrender {
    panel: Entity,
    fittings: Fittings,
    text: Entity,
    asking: bool,
}

impl Surrender {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let panel = panel(world, 2.0);
        let text = label(world, fonts.body, 18.0, TextAnchor::Center);
        raise(world, &[panel, text], OVER);
        Self { panel, fittings: Fittings::spawn(world, true), text, asking: false }
    }

    pub(super) fn update(&mut self, world: &mut World, window: Vec2) {
        let just = |name: &str| world.get_resource::<Input>().is_some_and(|i| code_from_name(name).is_some_and(|k| i.is_key_just_pressed(k)));
        let (ask, yes) = (just(ASK), just(YES));
        let viewer = world.get_resource::<crate::view::Viewer>().map(|v| v.player);
        let over = world.get_resource::<Outcome>().is_none_or(|o| o.winner.is_some() || viewer.is_some_and(|p| o.defeated.contains(&p)));
        if over {
            self.asking = false;
        } else if ask {
            self.asking = !self.asking;
        } else if self.asking && yes {
            self.asking = false;
            crate::control::surrender(world);
        }
        let at = Vec2::new((window.x - WIDTH) / 2.0, (window.y - HEIGHT) / 2.0);
        place(world, self.panel, at, Vec2::new(WIDTH, HEIGHT), self.asking);
        self.fittings.place(world, at, Vec2::new(WIDTH, HEIGHT), self.asking);
        place(world, self.text, at, Vec2::new(WIDTH, HEIGHT), self.asking);
        if self.asking {
            let words = crate::lang::text(world, "surrender.ask");
            set_text(world, self.text, &words);
        }
    }
}
