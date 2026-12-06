//! Choosing the nations before a match (temporary, roadmap 04): the player's on the left, the
//! opponent's on the right, a button for each nation in the data and below it what that nation
//! does ([`super::describe::nation`]), and Start. Until a lobby exists (phase 7) this is the whole
//! of it.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::renderer::text::FontId;
use gizmo::ui::{BackgroundColor, BorderColor, BorderRadius, ButtonBundle, Clicked, Interaction, PositionType, Style, UiRect, Val};

use super::{describe, ink_label, label, panel, parchment, place, set_fill, set_text, Fittings, BRASS, INK};
use crate::data::GameData;

/// The panel's size at most; it shrinks to the window, leaving [`MARGIN`] round it.
const WIDTH: f32 = 900.0;
const HEIGHT: f32 = 600.0;
const MARGIN: f32 = 8.0;
const PAD: f32 = 24.0;
const BUTTON: f32 = 40.0;
const GAP: f32 = 8.0;
const START: Vec2 = Vec2::new(200.0, 48.0);
const HOVER: Vec4 = Vec4::new(0.0742, 0.0467, 0.0242, 1.0);
/// The fill of the nation picked.
const PICKED: Vec4 = Vec4::new(0.1714, 0.1070, 0.0331, 1.0);
/// How many characters of the 16 px font fit across a column of the widest panel, about.
const CHARS: usize = 56;
/// The nation buttons of a side are laid two to a row.
const ACROSS: usize = 2;

/// The two columns' titles.
const SIDES: [&str; 2] = ["You", "Opponent"];

/// A button and the label over it.
type Button = (Entity, Entity);

/// The panel (a resource while it is shown).
pub struct NationChoice {
    panel: Entity,
    fittings: Fittings,
    title: Entity,
    /// Per side: its title, a button per nation, what the picked nation does on parchment.
    sides: [(Entity, Vec<Button>, Entity, Entity); 2],
    start: Button,
    /// The nations in the data's order: id, name, and what it does, in lines that fit a column.
    nations: Vec<(String, String, String)>,
    /// Per side, the index of the nation picked.
    picked: [usize; 2],
}

impl NationChoice {
    /// The button picking nation `id` for `side` (0 the player, 1 the opponent).
    pub fn button(&self, side: usize, id: &str) -> Option<Entity> {
        let i = self.nations.iter().position(|n| n.0 == id)?;
        self.sides.get(side).and_then(|s| s.1.get(i)).map(|b| b.0)
    }

    /// The Start button.
    pub fn start(&self) -> Entity {
        self.start.0
    }
}

fn button(world: &mut World, font: FontId, size: f32) -> Button {
    let b = world.spawn_bundle(ButtonBundle {
        style: Style { position_type: PositionType::Absolute, border: UiRect::all(Val::Px(1.5)), ..Default::default() },
        background_color: BackgroundColor(INK),
        ..Default::default()
    });
    world.add_component(b, BorderColor(BRASS));
    world.add_component(b, BorderRadius::all(3.0));
    (b, label(world, font, size, TextAnchor::Center))
}

/// Shows the panel over the empty world: every nation of `data`, the player on the first, the
/// opponent on the second.
pub fn spawn(world: &mut World, fonts: super::Fonts, data: &GameData) {
    let font = fonts.body;
    let nations: Vec<(String, String, String)> = data
        .nations
        .values()
        .map(|n| {
            let about = describe::nation(data, &n.id).iter().flat_map(|l| super::command_grid::wrap(l, CHARS)).collect::<Vec<_>>().join("\n");
            (n.id.clone(), n.name.clone(), about)
        })
        .collect();
    let panel = panel(world, 3.0);
    let title = label(world, fonts.heading, 34.0, TextAnchor::Center);
    set_text(world, title, "Choose the nations");
    let sides = [0, 1].map(|_| {
        let heading = label(world, fonts.heading, 22.0, TextAnchor::TopLeft);
        let buttons = nations.iter().map(|_| button(world, font, 18.0)).collect();
        let sheet = parchment(world);
        let about = ink_label(world, font, 16.0, TextAnchor::TopLeft);
        (heading, buttons, sheet, about)
    });
    let fittings = Fittings::spawn(world, false);
    let start = button(world, font, 22.0);
    set_text(world, start.1, "Start");
    // The player starts on the nation every test plays, the opponent on the next one.
    let first = nations.iter().position(|n| n.0 == crate::sim::Scenario::NATION).unwrap_or(0);
    let picked = [first, (first + 1) % nations.len().max(1)];
    tracing::info!(nations = nations.len(), "choosing the nations");
    world.insert_resource(NationChoice { panel, fittings, title, sides, start, nations, picked });
}

/// Brings the panel up to date and acts on its buttons: the nations picked, the player's first,
/// once Start is pressed — the panel is gone then; `None` until then, or without a panel.
pub fn update(world: &mut World, window: Vec2) -> Option<[String; 2]> {
    let mut choice = world.remove_resource::<NationChoice>()?;
    let size = Vec2::new(WIDTH, HEIGHT).min(window - Vec2::splat(2.0 * MARGIN)).max(Vec2::ZERO);
    let at = ((window - size) / 2.0).max(Vec2::ZERO);
    let column = (size.x - 3.0 * PAD) / 2.0;
    let cell = (column - (ACROSS - 1) as f32 * GAP) / ACROSS as f32;
    place(world, choice.panel, at, size, true);
    choice.fittings.place(world, at, size, true);
    place(world, choice.title, at + Vec2::new(0.0, 14.0), Vec2::new(size.x, 44.0), true);
    for (side, (heading, buttons, sheet, about)) in choice.sides.iter().enumerate() {
        let x = at.x + PAD + side as f32 * (column + PAD);
        let mut y = at.y + 72.0;
        place(world, *heading, Vec2::new(x, y), Vec2::new(column, 28.0), true);
        set_text(world, *heading, SIDES[side]);
        y += 34.0;
        for (i, (b, text)) in buttons.iter().enumerate() {
            let (row, col) = (i / ACROSS, i % ACROSS);
            let b_at = Vec2::new(x + col as f32 * (cell + GAP), y + row as f32 * (BUTTON + GAP));
            place(world, *b, b_at, Vec2::new(cell, BUTTON), true);
            place(world, *text, b_at, Vec2::new(cell, BUTTON), true);
            set_text(world, *text, &choice.nations[i].1);
            let hovered = world.query::<&Interaction>().get(*b).is_some_and(|i| *i != Interaction::None);
            set_fill(world, *b, if choice.picked[side] == i { PICKED } else if hovered { HOVER } else { INK });
            if world.query::<&Clicked>().get(*b).is_some_and(|c| c.0) {
                choice.picked[side] = i;
            }
        }
        y += buttons.len().div_ceil(ACROSS) as f32 * (BUTTON + GAP) + 8.0;
        let text = choice.nations.get(choice.picked[side]).map_or(String::new(), |n| n.2.clone());
        let room = Vec2::new(column, (at.y + size.y - START.y - 2.0 * PAD - y).max(0.0));
        place(world, *sheet, Vec2::new(x, y), room, true);
        place(world, *about, Vec2::new(x + 10.0, y + 8.0), (room - Vec2::new(20.0, 16.0)).max(Vec2::ZERO), true);
        set_text(world, *about, &text);
    }
    let (b, text) = choice.start;
    let s_at = at + Vec2::new((size.x - START.x) / 2.0, size.y - START.y - PAD);
    place(world, b, s_at, START, true);
    place(world, text, s_at, START, true);
    let hovered = world.query::<&Interaction>().get(b).is_some_and(|i| *i != Interaction::None);
    set_fill(world, b, if hovered { HOVER } else { INK });
    if !world.query::<&Clicked>().get(b).is_some_and(|c| c.0) || choice.nations.is_empty() {
        world.insert_resource(choice);
        return None;
    }
    let picks = choice.picked.map(|i| choice.nations[i].0.clone());
    tracing::info!(player = %picks[0], opponent = %picks[1], "nations chosen");
    let mut nodes = vec![choice.panel, choice.title, b, text];
    nodes.extend(choice.fittings.0);
    for (heading, buttons, sheet, about) in choice.sides {
        nodes.extend([heading, sheet, about]);
        nodes.extend(buttons.into_iter().flat_map(|(b, t)| [b, t]));
    }
    for e in nodes {
        world.despawn(e);
    }
    Some(picks)
}
