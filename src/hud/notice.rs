//! The simulation's last word to the viewer (`sim::Notices`), for a few seconds above the selection
//! panel: why the order they gave did not happen — "Not enough food: 25 more" — or that a unit waits
//! for a house.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{ink_label, parchment, place, raise, set_text, OVER};
use crate::data::{Age, GameData};
use crate::sim::economy::Shortfall;
use crate::sim::{NoticeKind, Notices, PlayerId, SimClock, HZ};
use crate::view::Viewer;

/// How long a notice stays, seconds.
const SHOWN_S: u64 = 3;
const WIDTH: f32 = 560.0;
const HEIGHT: f32 = 34.0;
/// Its bottom edge, pixels above the window's (over the selection panel).
const ABOVE: f32 = 190.0;

pub(super) struct NoticeLine {
    panel: Entity,
    text: Entity,
}

impl NoticeLine {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        // On parchment: it explains something.
        let (panel, text) = (parchment(world), ink_label(world, fonts.body, 17.0, TextAnchor::Center));
        raise(world, &[panel, text], OVER);
        Self { panel, text }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
        let viewer = world.get_resource::<Viewer>().map(|v| v.player);
        let shown = viewer
            .and_then(|v| world.get_resource::<Notices>()?.latest(v))
            .filter(|n| now < n.step + SHOWN_S * u64::from(HZ))
            .map(|n| words(n.kind, viewer, world.get_resource::<GameData>().as_deref()));
        // Over the selection panel, placed by the same rule: centred, but never over the grid.
        let x = ((window.x - WIDTH) / 2.0).min(window.x - super::command_grid::WIDTH - WIDTH - 12.0).max(0.0);
        let at = Vec2::new(x, window.y - ABOVE - HEIGHT);
        place(world, self.panel, at, Vec2::new(WIDTH, HEIGHT), shown.is_some());
        place(world, self.text, at, Vec2::new(WIDTH, HEIGHT), shown.is_some());
        set_text(world, self.text, &shown.unwrap_or_default());
    }
}

/// A notice in plain words, for `viewer` (a player is "You" to themselves, their colour's name to
/// the others).
fn words(kind: NoticeKind, viewer: Option<PlayerId>, data: Option<&GameData>) -> String {
    match kind {
        NoticeKind::CannotAfford(short) => format!("Not enough {}", lacking(short)),
        NoticeKind::QueueFull => "The queue is full".into(),
        NoticeKind::AtLimit { limit } => format!("You may have no more than {} of these", number(limit)),
        NoticeKind::NotBuilt => "Not built yet".into(),
        NoticeKind::PlaceTaken => "Something is in the way".into(),
        NoticeKind::NeedsHouse => "Population limit reached: build a house".into(),
        NoticeKind::NeedsRail => "Lay rails up to the station: the wagon waits for them".into(),
        NoticeKind::NeedsKindsOf { age, count } => format!("Advancing needs {} different kinds of {} buildings", number(count), age_name(age)),
        NoticeKind::NeedsNamed { age } => format!("The {} needs {}", age_name(age), data.map_or_else(|| "more first".into(), |d| named(d, age))),
        NoticeKind::Advanced { who, age } => format!("{} advanced to the {}", player_name(who, viewer, data), age_name(age)),
        NoticeKind::RegionTaken { who } => format!("{} took a region", player_name(who, viewer, data)),
        NoticeKind::RegionLost => "A region of yours was neutralised".into(),
        NoticeKind::NearSovereignty { who } => {
            let share = data.map_or(75.0, |d| d.rules.sovereignty.warn_at * 100.0);
            let has = if Some(who) == viewer { "have" } else { "has" };
            format!("{} {has} {share}% of the sovereignty to win", player_name(who, viewer, data))
        }
        NoticeKind::Surrendered { who } => format!("{} surrendered", player_name(who, viewer, data)),
        NoticeKind::WonderStanding { who } => {
            let minutes = data.map_or(5.0, |d| d.rules.victory.wonder_hold / 60.0);
            format!("{} finished a wonder: standing {minutes} minutes, it wins", player_name(who, viewer, data))
        }
    }
}

/// "You" to themselves, their colour's name to the others.
pub(super) fn player_name(who: PlayerId, viewer: Option<PlayerId>, data: Option<&GameData>) -> String {
    if Some(who) == viewer {
        "You".to_string()
    } else {
        data.and_then(|d| d.palette.players.get(usize::from(who.0))).map_or(format!("Player {}", who.0 + 1), |p| p.name.clone())
    }
}

/// What advancing into `age` names, in words: "a Castle and a University".
fn named(data: &GameData, age: Age) -> String {
    let Some(def) = data.ages.values().find(|a| a.age == age) else { return "more first".into() };
    let names: Vec<String> = def
        .requires
        .iter()
        .flat_map(|r| match r {
            crate::data::AgeRequirement::Buildings(ids) => ids.iter().map(|id| data.buildings.get(id).map_or(id.clone(), |b| format!("a {}", b.name))).collect(),
            crate::data::AgeRequirement::Tech(id) => vec![data.techs.get(id).map_or(id.clone(), |t| t.name.clone())],
            crate::data::AgeRequirement::KindsOf { .. } => Vec::new(),
        })
        .collect();
    match names.as_slice() {
        [] => "more first".into(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// "Kingdom Age".
pub(super) fn age_name(age: Age) -> String {
    format!("{age:?} Age")
}

/// Small counts in words.
fn number(n: u32) -> String {
    match n {
        1 => "one".into(),
        2 => "two".into(),
        3 => "three".into(),
        n => n.to_string(),
    }
}

/// "food: 25 more", "food and gold: 25 and 10 more".
fn lacking(short: Shortfall) -> String {
    let parts: Vec<(&str, u64)> = [("food", short.food), ("wood", short.wood), ("gold", short.gold)].into_iter().filter(|(_, n)| *n > 0).collect();
    let names: Vec<&str> = parts.iter().map(|(name, _)| *name).collect();
    let amounts: Vec<String> = parts.iter().map(|(_, n)| n.to_string()).collect();
    format!("{}: {} more", names.join(" and "), amounts.join(" and "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortfall_reads_as_what_and_how_much() {
        assert_eq!(words(NoticeKind::CannotAfford(Shortfall { food: 25, wood: 0, gold: 0 }), None, None), "Not enough food: 25 more");
        assert_eq!(words(NoticeKind::CannotAfford(Shortfall { food: 25, wood: 0, gold: 10 }), None, None), "Not enough food and gold: 25 and 10 more");
    }

    #[test]
    fn an_age_says_what_it_needs_by_name() {
        let data = GameData::load(&crate::data::default_dir()).unwrap();
        assert_eq!(words(NoticeKind::NeedsNamed { age: Age::Sovereignty }, None, Some(&data)), "The Sovereignty Age needs a Castle and a University");
    }
}
