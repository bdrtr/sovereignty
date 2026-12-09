//! The simulation's last word to the viewer (`sim::Notices`), for a few seconds above the selection
//! panel: why the order they gave did not happen — "Not enough food: 25 more" — or that a unit waits
//! for a house.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;

use super::{label, place, raise, set_text, thick_panel, OVER};
use crate::data::{Age, GameData};
use crate::lang;
use crate::sim::economy::Shortfall;
use crate::sim::{NoticeKind, Notices, PlayerId, SimClock, HZ};
use crate::sound::Cue;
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
    /// The latest notice heard, so each is heard once.
    heard: Option<(u64, NoticeKind)>,
}

impl NoticeLine {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        // On thick glass: it explains something.
        let (panel, text) = (
            thick_panel(world),
            label(world, fonts.body, 17.0, TextAnchor::Center),
        );
        raise(world, &[panel, text], OVER);
        Self {
            panel,
            text,
            heard: None,
        }
    }

    pub(super) fn update(&mut self, world: &mut World, window: Vec2) {
        let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
        let viewer = world.get_resource::<Viewer>().map(|v| v.player);
        let latest = viewer
            .and_then(|v| world.get_resource::<Notices>()?.latest(v))
            .map(|n| (n.step, n.kind));
        if latest.is_some() && latest != self.heard {
            self.heard = latest;
            if let Some(cue) = latest.and_then(|(_, kind)| heard_as(kind, viewer)) {
                crate::sound::cue(world, cue);
            }
        }
        let shown = viewer
            .and_then(|v| world.get_resource::<Notices>()?.latest(v))
            .filter(|n| now < n.step + SHOWN_S * u64::from(HZ))
            .map(|n| words(world, n.kind, viewer));
        // Over the selection panel, placed by the same rule: centred, but never over the grid.
        let x = ((window.x - WIDTH) / 2.0)
            .min(window.x - super::command_grid::WIDTH - WIDTH - 12.0)
            .max(0.0);
        let at = Vec2::new(x, window.y - ABOVE - HEIGHT);
        place(
            world,
            self.panel,
            at,
            Vec2::new(WIDTH, HEIGHT),
            shown.is_some(),
        );
        place(
            world,
            self.text,
            at,
            Vec2::new(WIDTH, HEIGHT),
            shown.is_some(),
        );
        set_text(world, self.text, &shown.unwrap_or_default());
    }
}

/// How a notice for `viewer` sounds: a refusal as one, news for them as good or bad; news of
/// others (another's new age, a region someone else took) not at all.
fn heard_as(kind: NoticeKind, viewer: Option<PlayerId>) -> Option<Cue> {
    let mine = |who: PlayerId| Some(who) == viewer;
    match kind {
        NoticeKind::CannotAfford(_)
        | NoticeKind::QueueFull
        | NoticeKind::NotBuilt
        | NoticeKind::PlaceTaken
        | NoticeKind::AtLimit { .. }
        | NoticeKind::NeedsHouse
        | NoticeKind::NeedsRail
        | NoticeKind::NeedsKindsOf { .. }
        | NoticeKind::NeedsNamed { .. } => Some(Cue::Refuse),
        NoticeKind::Advanced { who, .. } => mine(who).then_some(Cue::Fanfare),
        NoticeKind::RegionTaken { who } => mine(who).then_some(Cue::Chime),
        NoticeKind::RegionLost => Some(Cue::Warn),
        NoticeKind::WonderStanding { who } | NoticeKind::NearSovereignty { who } => {
            (!mine(who)).then_some(Cue::Warn)
        }
        NoticeKind::Surrendered { .. } => None,
    }
}

/// A notice in plain words, for `viewer` (a player is "You" to themselves, their colour's name to
/// the others).
fn words(world: &World, kind: NoticeKind, viewer: Option<PlayerId>) -> String {
    let data = world.get_resource::<GameData>();
    let data = data.as_deref();
    let t = |key: &str| lang::text(world, key);
    let by = |key: &str, who: PlayerId, args: &[(&str, &str)]| about(world, key, who, viewer, args);
    match kind {
        NoticeKind::CannotAfford(short) => lacking(world, short),
        NoticeKind::QueueFull => t("notice.queue_full"),
        NoticeKind::AtLimit { limit } => {
            lang::text_with(world, "notice.at_limit", &[("n", &number(world, limit))])
        }
        NoticeKind::NotBuilt => t("notice.not_built"),
        NoticeKind::PlaceTaken => t("notice.place_taken"),
        NoticeKind::NeedsHouse => t("notice.needs_house"),
        NoticeKind::NeedsRail => t("notice.needs_rail"),
        NoticeKind::NeedsKindsOf { age, count } => lang::text_with(
            world,
            "notice.needs_kinds",
            &[
                ("n", &number(world, count)),
                ("age", &lang::age(world, age)),
            ],
        ),
        NoticeKind::NeedsNamed { age } => {
            let what = data.map_or_else(|| t("notice.more_first"), |d| named(world, d, age));
            lang::text_with(
                world,
                "notice.needs_named",
                &[("age", &lang::age(world, age)), ("what", &what)],
            )
        }
        NoticeKind::Advanced { who, age } => {
            by("notice.advanced", who, &[("age", &lang::age(world, age))])
        }
        NoticeKind::RegionTaken { who } => by("notice.region_taken", who, &[]),
        NoticeKind::RegionLost => t("notice.region_lost"),
        NoticeKind::NearSovereignty { who } => {
            let share = data.map_or(75.0, |d| d.rules.sovereignty.warn_at * 100.0);
            by(
                "notice.near_sovereignty",
                who,
                &[("share", &share.to_string())],
            )
        }
        NoticeKind::Surrendered { who } => by("notice.surrendered", who, &[]),
        NoticeKind::WonderStanding { who } => {
            let minutes = data.map_or(5.0, |d| d.rules.victory.wonder_hold / 60.0);
            by(
                "notice.wonder_standing",
                who,
                &[("minutes", &minutes.to_string())],
            )
        }
    }
}

/// The string `key.you` when `who` is the viewer, else `key.other` with `{who}` their name: the two
/// differ by more than the name in Turkish (the verb takes the person).
pub(super) fn about(
    world: &World,
    key: &str,
    who: PlayerId,
    viewer: Option<PlayerId>,
    args: &[(&str, &str)],
) -> String {
    if Some(who) == viewer {
        lang::text_with(world, &format!("{key}.you"), args)
    } else {
        let name = player_name(world, who, viewer);
        let args: Vec<(&str, &str)> = args
            .iter()
            .copied()
            .chain([("who", name.as_str())])
            .collect();
        lang::text_with(world, &format!("{key}.other"), &args)
    }
}

/// "You" to themselves, their colour's name to the others.
pub(super) fn player_name(world: &World, who: PlayerId, viewer: Option<PlayerId>) -> String {
    if Some(who) == viewer {
        return lang::text(world, "player.you");
    }
    let data = world.get_resource::<GameData>();
    match data
        .as_deref()
        .and_then(|d| d.palette.players.get(usize::from(who.0)))
    {
        Some(p) => lang::name(world, lang::Kind::Colour, &p.name.to_lowercase(), &p.name),
        None => lang::text_with(world, "player.numbered", &[("n", &(who.0 + 1).to_string())]),
    }
}

/// What advancing into `age` names, in words: "a Castle and a University".
fn named(world: &World, data: &GameData, age: Age) -> String {
    let Some(def) = data.ages.values().find(|a| a.age == age) else {
        return lang::text(world, "notice.more_first");
    };
    let names: Vec<String> = def
        .requires
        .iter()
        .flat_map(|r| match r {
            crate::data::AgeRequirement::Buildings(ids) => ids
                .iter()
                .map(|id| {
                    let name = data.buildings.get(id).map_or(id.clone(), |b| {
                        lang::name(world, lang::Kind::Building, id, &b.name)
                    });
                    lang::text_with(world, "notice.a_building", &[("name", &name)])
                })
                .collect(),
            crate::data::AgeRequirement::Tech(id) => {
                vec![data.techs.get(id).map_or(id.clone(), |t| {
                    lang::name(world, lang::Kind::Tech, id, &t.name)
                })]
            }
            crate::data::AgeRequirement::KindsOf { .. } => Vec::new(),
        })
        .collect();
    if names.is_empty() {
        return lang::text(world, "notice.more_first");
    }
    lang::list(world, &names)
}

/// Small counts in words.
fn number(world: &World, n: u32) -> String {
    match n {
        1..=3 => lang::text(world, &format!("number.{n}")),
        n => n.to_string(),
    }
}

/// "Not enough food: 25 more", "Not enough food and gold: 25 and 10 more".
fn lacking(world: &World, short: Shortfall) -> String {
    let parts: Vec<(&str, u64)> = [
        ("food", short.food),
        ("wood", short.wood),
        ("gold", short.gold),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .collect();
    let names: Vec<String> = parts
        .iter()
        .map(|(name, _)| lang::text(world, &format!("stock.{name}")))
        .collect();
    let amounts: Vec<String> = parts.iter().map(|(_, n)| n.to_string()).collect();
    lang::text_with(
        world,
        "notice.cannot_afford",
        &[
            ("what", &lang::list(world, &names)),
            ("amounts", &lang::list(world, &amounts)),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_is_heard_as_one_and_news_as_good_or_bad_for_the_viewer_alone() {
        let (me, them) = (Some(PlayerId(0)), PlayerId(1));
        assert_eq!(heard_as(NoticeKind::NeedsHouse, me), Some(Cue::Refuse));
        assert_eq!(
            heard_as(
                NoticeKind::Advanced {
                    who: PlayerId(0),
                    age: Age::Kingdom
                },
                me
            ),
            Some(Cue::Fanfare)
        );
        assert_eq!(
            heard_as(
                NoticeKind::Advanced {
                    who: them,
                    age: Age::Kingdom
                },
                me
            ),
            None,
            "another's new age is only read"
        );
        assert_eq!(
            heard_as(NoticeKind::RegionTaken { who: PlayerId(0) }, me),
            Some(Cue::Chime)
        );
        assert_eq!(heard_as(NoticeKind::RegionTaken { who: them }, me), None);
        assert_eq!(heard_as(NoticeKind::RegionLost, me), Some(Cue::Warn));
        assert_eq!(
            heard_as(NoticeKind::NearSovereignty { who: them }, me),
            Some(Cue::Warn)
        );
        assert_eq!(
            heard_as(NoticeKind::NearSovereignty { who: PlayerId(0) }, me),
            None,
            "one's own lead is no bad news"
        );
    }

    #[test]
    fn a_shortfall_reads_as_what_and_how_much() {
        let world = World::new();
        assert_eq!(
            words(
                &world,
                NoticeKind::CannotAfford(Shortfall {
                    food: 25,
                    wood: 0,
                    gold: 0
                }),
                None
            ),
            "Not enough food: 25 more"
        );
        assert_eq!(
            words(
                &world,
                NoticeKind::CannotAfford(Shortfall {
                    food: 25,
                    wood: 0,
                    gold: 10
                }),
                None
            ),
            "Not enough food and gold: 25 and 10 more"
        );
        let mut world = World::new();
        world.insert_resource(lang::locale("tr"));
        assert_eq!(
            words(
                &world,
                NoticeKind::CannotAfford(Shortfall {
                    food: 25,
                    wood: 0,
                    gold: 10
                }),
                None
            ),
            "Yeterli yiyecek ve altın yok: 25 ve 10 daha gerek"
        );
    }

    #[test]
    fn an_age_says_what_it_needs_by_name() {
        let mut world = World::new();
        world.insert_resource(GameData::load(&crate::data::default_dir()).unwrap());
        assert_eq!(
            words(
                &world,
                NoticeKind::NeedsNamed {
                    age: Age::Sovereignty
                },
                None
            ),
            "The Sovereignty Age needs a Castle and a University"
        );
    }

    #[test]
    fn a_player_is_you_to_themselves_and_the_verb_follows_in_turkish() {
        let mut world = World::new();
        world.insert_resource(GameData::load(&crate::data::default_dir()).unwrap());
        world.insert_resource(lang::locale("tr"));
        let me = Some(PlayerId(0));
        assert_eq!(
            words(&world, NoticeKind::Surrendered { who: PlayerId(0) }, me),
            "Teslim oldun"
        );
        assert_eq!(
            words(&world, NoticeKind::Surrendered { who: PlayerId(1) }, me),
            "Kırmızı teslim oldu"
        );
    }
}
