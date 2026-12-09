//! The match's record, at its end (roadmap, phase 7: "maç sonu istatistik ekranı"), opened from the
//! banner: a column for each player — their nation's banner motif in their colour, who they are to
//! the viewer, their nation, how their match went — and a row for each thing the simulation
//! counted ([`crate::sim::stats`]): the sovereignty points, each age played into and when it was
//! reached, the units trained, killed and lost, the buildings built, destroyed and lost, what was
//! gathered, and the gold trade and taxes brought. Every player's, the rivals' too: the match is
//! over, and nothing is hidden any more.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, TextAnchor};

use super::{
    button, clicked, label, node, place, pointed_at, raise, set_fill, set_icon, set_text,
    thick_panel, Button, Fonts, BUTTON_FILL, HOVER, OVER,
};
use crate::data::{Age, GameData, Resource};
use crate::lang::{self, Kind};
use crate::sim::economy::MICRO;
use crate::sim::settings::MatchSettings;
use crate::sim::sovereignty::Sovereignty;
use crate::sim::stats::{Record, Records};
use crate::sim::{Nations, Outcome, PlayerId, HZ};
use crate::view::Viewer;

/// The most players a match has, and the most rows the record has.
const MOST_PLAYERS: usize = 4;
const MOST_ROWS: usize = 18;
/// The row names' column, each player's, the padding, the title's band, the players' heads, a
/// row's height at most and at least, the buttons' row with a mouse and with a finger.
const NAMES: f32 = 250.0;
const COLUMN: f32 = 136.0;
const PAD: f32 = 18.0;
const TITLE: f32 = 54.0;
const HEAD: f32 = 86.0;
const ROW: (f32, f32) = (24.0, 16.0);
const BUTTONS: (f32, f32) = (44.0, 64.0);
const BUTTON: f32 = 200.0;
const MOTIF: f32 = 40.0;
/// Every other row, a little lighter.
const STRIPE: Vec4 = Vec4::new(1.0, 1.0, 1.0, 0.04);
const SHUT_KEY: &str = "escape";

/// A row of the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Result,
    Points,
    /// When the age was reached.
    Age(Age),
    Trained,
    Killed,
    Lost,
    Built,
    Razed,
    Fallen,
    Gathered(Resource),
    Hauled,
    Earned,
}

impl Row {
    /// The rows of a match on `data`, started in `start`: the ages after it that the data has.
    fn all(data: &GameData, start: Age) -> Vec<Row> {
        let mut ages: Vec<Age> = data
            .ages
            .values()
            .map(|a| a.age)
            .filter(|a| *a > start)
            .collect();
        ages.sort();
        let mut rows = vec![Row::Result, Row::Points];
        rows.extend(ages.into_iter().map(Row::Age));
        rows.extend([
            Row::Trained,
            Row::Killed,
            Row::Lost,
            Row::Built,
            Row::Razed,
            Row::Fallen,
        ]);
        rows.extend([Resource::Food, Resource::Wood, Resource::Gold].map(Row::Gathered));
        rows.extend([Row::Hauled, Row::Earned]);
        rows
    }

    /// The row's name, in `world`'s language.
    fn name(self, world: &World) -> String {
        let key = match self {
            Row::Result => "stats.result",
            Row::Points => "stats.points",
            Row::Age(age) => return lang::age(world, age),
            Row::Trained => "stats.trained",
            Row::Killed => "stats.killed",
            Row::Lost => "stats.lost",
            Row::Built => "stats.built",
            Row::Razed => "stats.razed",
            Row::Fallen => "stats.fallen",
            Row::Gathered(Resource::Food) => "stats.food",
            Row::Gathered(Resource::Wood) => "stats.wood",
            Row::Gathered(Resource::Gold) => "stats.gold",
            Row::Hauled => "stats.hauled",
            Row::Earned => "stats.earned",
        };
        lang::text(world, key)
    }

    /// `player`'s value in the row.
    fn value(self, world: &World, player: PlayerId, record: &Record) -> String {
        let n = |n: u64| lang::thousands(world, n);
        match self {
            Row::Result => result(world, player),
            Row::Points => n(world
                .get_resource::<Sovereignty>()
                .map_or(0.0, |s| s.of(player))
                .max(0.0) as u64),
            Row::Age(age) => record
                .ages
                .iter()
                .find(|(a, _)| *a == age)
                .map_or_else(|| "—".to_string(), |(_, step)| clock(*step)),
            Row::Trained => n(record.trained.into()),
            Row::Killed => n(record.killed.into()),
            Row::Lost => n(record.lost.into()),
            Row::Built => n(record.built.into()),
            Row::Razed => n(record.razed.into()),
            Row::Fallen => n(record.fallen.into()),
            Row::Gathered(r) => n(record.gathered.get(r) / MICRO),
            Row::Hauled => n(record.hauled / MICRO),
            Row::Earned => n(record.earned / MICRO),
        }
    }
}

/// How `player`'s match went.
fn result(world: &World, player: PlayerId) -> String {
    let Some(outcome) = world.get_resource::<Outcome>() else {
        return String::new();
    };
    let key = if outcome.winner == Some(player) {
        "stats.won"
    } else if outcome.surrendered.contains(&player) {
        "stats.surrendered"
    } else if outcome.defeated.contains(&player) {
        "stats.defeated"
    } else if outcome.winner.is_some() {
        "stats.beaten"
    } else {
        "stats.playing"
    };
    lang::text(world, key)
}

/// A step as the match's time: `12:05`.
fn clock(step: u64) -> String {
    let seconds = step / u64::from(HZ);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// What the panel's buttons ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    Close,
    Leave,
}

/// A player's column's head: their motif, who they are, their nation.
struct Head {
    motif: Entity,
    who: Entity,
    nation: Entity,
}

pub(super) struct StatsPanel {
    panel: Entity,
    title: Entity,
    stripes: Vec<Entity>,
    names: Vec<Entity>,
    heads: Vec<Head>,
    /// Per player, per row.
    cells: Vec<Vec<Entity>>,
    close: Button,
    leave: Button,
    pub(super) open: bool,
}

impl StatsPanel {
    pub(super) fn spawn(world: &mut World, fonts: Fonts) -> Self {
        let panel = thick_panel(world);
        let title = label(world, fonts.heading, 26.0, TextAnchor::Center);
        let stripes: Vec<Entity> = (0..MOST_ROWS).map(|_| node(world, STRIPE, 0.0)).collect();
        let names: Vec<Entity> = (0..MOST_ROWS)
            .map(|_| label(world, fonts.body, 15.0, TextAnchor::CenterLeft))
            .collect();
        let heads: Vec<Head> = (0..MOST_PLAYERS)
            .map(|_| Head {
                motif: node(world, Vec4::ZERO, 0.0),
                who: label(world, fonts.heading, 17.0, TextAnchor::Center),
                nation: label(world, fonts.body, 14.0, TextAnchor::Center),
            })
            .collect();
        let cells: Vec<Vec<Entity>> = (0..MOST_PLAYERS)
            .map(|_| {
                (0..MOST_ROWS)
                    .map(|_| label(world, fonts.body, 15.0, TextAnchor::Center))
                    .collect()
            })
            .collect();
        let close = button(world, fonts.body, 18.0);
        let leave = button(world, fonts.body, 18.0);
        let mut nodes = vec![panel, title, close.0, close.1, leave.0, leave.1];
        nodes.extend(&stripes);
        nodes.extend(&names);
        nodes.extend(heads.iter().flat_map(|h| [h.motif, h.who, h.nation]));
        nodes.extend(cells.iter().flatten());
        raise(world, &nodes, OVER);
        Self {
            panel,
            title,
            stripes,
            names,
            heads,
            cells,
            close,
            leave,
            open: false,
        }
    }

    /// Lays the record out over the match while open; what its buttons asked.
    pub(super) fn update(&mut self, world: &mut World, window: Vec2) -> Option<Asked> {
        let data = world.get_resource::<GameData>().map(|d| d.clone());
        let records = world
            .get_resource::<Records>()
            .map(|r| r.0.clone())
            .unwrap_or_default();
        let shown = self.open && data.is_some();
        let start = world
            .get_resource::<MatchSettings>()
            .map_or(Age::Tribal, |s| s.start_age);
        let rows = data
            .as_ref()
            .map(|d| Row::all(d, start))
            .unwrap_or_default();
        let rows = &rows[..rows.len().min(MOST_ROWS)];
        let players: Vec<(PlayerId, Record)> = records.into_iter().take(MOST_PLAYERS).collect();
        let touch = super::touch_first(world);
        let buttons = if touch { BUTTONS.1 } else { BUTTONS.0 };

        // As tall as the rows at their tallest, less if the window is lower.
        let fixed = TITLE + HEAD + 3.0 * PAD + buttons;
        let row = ((window.y - 16.0 - fixed) / rows.len().max(1) as f32).clamp(ROW.1, ROW.0);
        let size = Vec2::new(
            2.0 * PAD + NAMES + players.len() as f32 * COLUMN,
            fixed + rows.len() as f32 * row,
        );
        let at = ((window - size) / 2.0).max(Vec2::ZERO);
        place(world, self.panel, at, size, shown);
        place(world, self.title, at, Vec2::new(size.x, TITLE), shown);
        let words = lang::text(world, "stats.title");
        set_text(world, self.title, &words);

        let viewer = world.get_resource::<Viewer>().map(|v| v.player);
        let colours: Vec<Vec4> = data
            .as_ref()
            .map(|d| {
                d.palette
                    .players
                    .iter()
                    .map(|p| p.colour.linear())
                    .map(|[r, g, b]| Vec4::new(r, g, b, 1.0))
                    .collect()
            })
            .unwrap_or_default();
        let nations = world
            .get_resource::<Nations>()
            .map(|n| n.0.clone())
            .unwrap_or_default();
        let top = at.y + TITLE + HEAD;
        for (i, (head, column)) in self.heads.iter().zip(&self.cells).enumerate() {
            let player = players.get(i).filter(|_| shown);
            let x = at.x + PAD + NAMES + i as f32 * COLUMN;
            place(
                world,
                head.motif,
                Vec2::new(x + (COLUMN - MOTIF) / 2.0, at.y + TITLE),
                Vec2::splat(MOTIF),
                player.is_some(),
            );
            place(
                world,
                head.who,
                Vec2::new(x, at.y + TITLE + MOTIF + 4.0),
                Vec2::new(COLUMN, 22.0),
                player.is_some(),
            );
            place(
                world,
                head.nation,
                Vec2::new(x, at.y + TITLE + MOTIF + 24.0),
                Vec2::new(COLUMN, 18.0),
                player.is_some(),
            );
            for (r, &cell) in column.iter().enumerate() {
                place(
                    world,
                    cell,
                    Vec2::new(x, top + r as f32 * row),
                    Vec2::new(COLUMN, row),
                    player.is_some() && r < rows.len(),
                );
            }
            let Some((id, record)) = player else { continue };
            let nation = nations.get(id).cloned().unwrap_or_default();
            set_icon(world, head.motif, Some(&nation));
            if let (Some(mut s), Some(&colour)) = (
                world.query_mut::<&mut Sprite>().get_mut(head.motif),
                colours.get(usize::from(id.0)),
            ) {
                s.color = colour;
            }
            let who = super::notice::player_name(world, *id, viewer);
            set_text(world, head.who, &who);
            let named = data
                .as_ref()
                .and_then(|d| d.nations.get(&nation))
                .map_or(nation.clone(), |n| {
                    lang::name(world, Kind::Nation, &nation, &n.name)
                });
            set_text(world, head.nation, &named);
            for (r, &kind) in rows.iter().enumerate() {
                let value = kind.value(world, *id, record);
                set_text(world, column[r], &value);
            }
        }
        for (r, (&stripe, &name)) in self.stripes.iter().zip(&self.names).enumerate() {
            let here = shown && r < rows.len();
            let y = top + r as f32 * row;
            place(
                world,
                stripe,
                Vec2::new(at.x + PAD / 2.0, y),
                Vec2::new(size.x - PAD, row),
                here && r % 2 == 1,
            );
            place(
                world,
                name,
                Vec2::new(at.x + PAD, y),
                Vec2::new(NAMES, row),
                here,
            );
            if let Some(kind) = rows.get(r).filter(|_| here) {
                let words = kind.name(world);
                set_text(world, name, &words);
            }
        }

        // Close and Main menu, side by side at the bottom.
        let y = at.y + size.y - PAD - buttons;
        let left = at.x + (size.x - 2.0 * BUTTON - PAD) / 2.0;
        let mut asked = None;
        for ((b, text), x, key, what) in [
            (self.close, left, "stats.close", Asked::Close),
            (
                self.leave,
                left + BUTTON + PAD,
                "menu.main_menu",
                Asked::Leave,
            ),
        ] {
            place(world, b, Vec2::new(x, y), Vec2::new(BUTTON, buttons), shown);
            place(
                world,
                text,
                Vec2::new(x, y),
                Vec2::new(BUTTON, buttons),
                shown,
            );
            set_fill(
                world,
                b,
                if pointed_at(world, b) {
                    HOVER
                } else {
                    BUTTON_FILL
                },
            );
            let words = lang::text(world, key);
            set_text(world, text, &words);
            if shown && clicked(world, b) {
                asked = Some(what);
            }
        }
        let shut = world
            .get_resource::<Input>()
            .is_some_and(|i| code_from_name(SHUT_KEY).is_some_and(|k| i.is_key_just_pressed(k)));
        if shown && shut && !super::settings::is_open(world) {
            asked = Some(Asked::Close);
        }
        asked
    }

    /// The record as the panel shows it, a line a row: its name, then each player's value (for
    /// `--test`).
    pub(super) fn shown(&self, world: &World) -> Vec<String> {
        if !self.open {
            return Vec::new();
        }
        let text = |e: Entity| {
            world
                .query::<&gizmo::renderer::components::Text>()
                .get(e)
                .map(|t| t.content.clone())
                .unwrap_or_default()
        };
        let visible = |e: Entity| {
            world
                .query::<&gizmo::ui::Style>()
                .get(e)
                .is_some_and(|s| s.display != gizmo::ui::Display::None)
        };
        self.names
            .iter()
            .enumerate()
            .filter(|(_, &n)| visible(n))
            .map(|(r, &n)| {
                let mut line = vec![text(n)];
                line.extend(
                    self.cells
                        .iter()
                        .map(|c| c[r])
                        .filter(|&c| visible(c))
                        .map(text),
                );
                line.join(" | ")
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_has_a_row_for_each_age_after_the_start_and_fits_its_most() {
        let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        let rows = Row::all(&data, Age::Tribal);
        let ages: Vec<Age> = rows
            .iter()
            .filter_map(|r| if let Row::Age(a) = r { Some(*a) } else { None })
            .collect();
        assert!(
            !ages.contains(&Age::Tribal),
            "the age everyone starts in has no time to show"
        );
        assert!(ages.windows(2).all(|w| w[0] < w[1]), "the ages in order");
        assert!(
            rows.len() <= MOST_ROWS,
            "{} rows, room for {MOST_ROWS}",
            rows.len()
        );
        let later = Row::all(&data, Age::Empire);
        assert!(
            later
                .iter()
                .all(|r| !matches!(r, Row::Age(a) if *a <= Age::Empire)),
            "a match started in the Empire age lists only the ages after it"
        );
    }

    #[test]
    fn a_step_reads_as_the_matchs_time() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(u64::from(HZ) * 725), "12:05");
    }
}
