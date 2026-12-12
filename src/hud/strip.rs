//! The resource strip along the top: food, wood, gold, population (used / cap), idle villagers;
//! when the next raid comes; at the right the age, in the heading face, and the controls' hint;
//! at the far right, room for the settings' button ([`menu_box`], `super::settings`'s), the
//! technology page's left of it ([`techs_box`]) and the pause's left of that ([`pause_box`]).
//! Wood with a brass line along its foot. In a window too narrow for all of it the items close up,
//! then the raid's time and the age go under the strip, each on a small plaque.
//!
//! A resource the player lacks for what they are about to do is written in red: for the command
//! grid's button the pointer is on, for the building being placed, and for a few seconds after an
//! order was refused for want of it — so the eye finds at once what is short.

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::ui::{BorderRadius, UiRect, Val};

use super::{label, panel, place, set_icon, set_text};
use crate::data::{Cost, GameData, Resource};
use crate::sim::economy::Stock;
use crate::sim::{population, worker, NoticeKind, Notices, PlayerId, SimClock, Stocks, HZ};
use crate::view::Viewer;

/// The strip's height, pixels (`tools/ui/wireframe.py`).
pub(super) const HEIGHT: f32 = 44.0;
/// Each item's width at the most and at the least: a 32 px icon and its number.
const ITEM: f32 = 150.0;
const ITEM_LEAST: f32 = 112.0;
const ICON: f32 = 32.0;
/// What the strip shows, in order, by icon.
const ITEMS: [&str; 5] = ["food", "wood", "gold", "population", "idle_villager"];
/// The room at the right: the age, then the controls' hint left of it; and the raid's.
const AGE: f32 = 180.0;
const HINT: f32 = 120.0;
const RAID: f32 = 150.0;
const EDGE: f32 = 16.0;
/// The room the settings' button, the technology page's and the pause's take at the strip's right
/// end, before the edge: as large as a finger's.
const MENU_ROOM: f32 = 3.0 * MENU_TOUCH + 4.0 * MENU_EDGE;
/// The settings' button: across, with a mouse and with a finger (48 dp at the touch screen's
/// least scale, hanging below the strip); and its gap from the window's edge.
const MENU: f32 = 40.0;
const MENU_TOUCH: f32 = 56.0;
const MENU_EDGE: f32 = 6.0;
/// A number the player lacks: a full red, to be seen at a glance on the wood.
const SHORT: Vec4 = Vec4::new(1.0, 0.10, 0.06, 1.0);
/// How long a refusal for want of a resource keeps it red, seconds (as long as its notice shows).
const REFUSED_S: u64 = 3;

/// The price of the command grid's button under the pointer, last frame (a resource the grid
/// writes).
#[derive(Default)]
pub(super) struct Asking(pub(super) Option<Cost>);

/// A plaque under the strip: its height, and the gap above it.
const PLAQUE: f32 = 28.0;
const BELOW: f32 = 6.0;

pub(super) struct Strip {
    panel: Entity,
    items: Vec<(Entity, Entity)>,
    raid: Entity,
    raid_plaque: Entity,
    age: Entity,
    age_plaque: Entity,
}

impl Strip {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let strip = panel(world);
        if let Some(mut s) = world.query_mut::<&mut gizmo::ui::Style>().get_mut(strip) {
            s.border = UiRect {
                bottom: Val::Px(2.0),
                ..UiRect::all(Val::Px(0.0))
            };
        }
        world.add_component(strip, gizmo::ui::BorderColor(super::EDGE));
        world.add_component(strip, BorderRadius::all(0.0));
        let items = ITEMS
            .iter()
            .map(|name| {
                let icon = super::node(world, Vec4::ZERO, 0.0);
                set_icon(world, icon, Some(name));
                (icon, label(world, fonts.body, 18.0, TextAnchor::CenterLeft))
            })
            .collect();
        let raid_plaque = panel(world);
        let raid = label(world, fonts.body, 17.0, TextAnchor::Center);
        let age_plaque = panel(world);
        let age = label(world, fonts.heading, 19.0, TextAnchor::CenterRight);
        Self {
            panel: strip,
            items,
            raid,
            raid_plaque,
            age,
            age_plaque,
        }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        place(
            world,
            self.panel,
            Vec2::ZERO,
            Vec2::new(window.x, HEIGHT),
            true,
        );
        let layout = Layout::of(window);
        let Some(player) = world.get_resource::<Viewer>().map(|v| v.player) else {
            return;
        };
        let stock = world
            .get_resource::<Stocks>()
            .and_then(|s| s.0.get(&player).copied())
            .unwrap_or_default();
        let pop = population(world, player);
        let idle = worker::idle_count(world, player);
        let short = lacking(world, player, &stock);
        let values = [
            stock.whole(Resource::Food).to_string(),
            stock.whole(Resource::Wood).to_string(),
            stock.whole(Resource::Gold).to_string(),
            format!("{}/{}", pop.used, pop.cap),
            idle.to_string(),
        ];
        for (i, ((icon, text), value)) in self.items.iter().zip(values).enumerate() {
            let x = EDGE + i as f32 * layout.item;
            place(
                world,
                *icon,
                Vec2::new(x, (HEIGHT - ICON) / 2.0),
                Vec2::splat(ICON),
                true,
            );
            place(
                world,
                *text,
                Vec2::new(x + ICON + 8.0, 0.0),
                Vec2::new(layout.item - ICON - 12.0, HEIGHT),
                true,
            );
            set_text(world, *text, &value);
            let red = short.get(i).copied().unwrap_or(false);
            if let Some(mut t) = world
                .query_mut::<&mut gizmo::renderer::components::Text>()
                .get_mut(*text)
            {
                let color = if red { SHORT } else { super::TEXT };
                if t.color != color {
                    t.color = color;
                }
            }
        }
        let next = next_raid(world);
        let coming = next.is_some();
        let (raid_at, raid_size) = layout.raid;
        place(world, self.raid, raid_at, raid_size, coming);
        place(
            world,
            self.raid_plaque,
            raid_at,
            raid_size,
            coming && layout.raid_under,
        );
        set_text(world, self.raid, &next.unwrap_or_default());
        let (age_at, age_size) = layout.age;
        place(
            world,
            self.age,
            age_at + Vec2::new(0.0, 0.0),
            age_size - Vec2::new(if layout.age_under { 12.0 } else { 0.0 }, 0.0),
            true,
        );
        place(world, self.age_plaque, age_at, age_size, layout.age_under);
        let age = world
            .get_resource::<crate::view::Viewer>()
            .map_or(crate::data::Age::Tribal, |v| {
                crate::sim::age::of(world, v.player)
            });
        let name = crate::lang::age(world, age);
        set_text(world, self.age, &name);
    }
}

/// Which of food, wood and gold `player` lacks for what they are about to do: the grid's button under
/// the pointer, the building being placed (one piece of a line), or an order refused for want of it
/// in the last few seconds.
fn lacking(world: &World, player: PlayerId, stock: &Stock) -> [bool; 3] {
    let mut short = [false; 3];
    let mut want = |price: Stock| {
        for (i, r) in [Resource::Food, Resource::Wood, Resource::Gold]
            .into_iter()
            .enumerate()
        {
            short[i] |= stock.get(r) < price.get(r);
        }
    };
    if let Some(cost) = world.get_resource::<Asking>().and_then(|a| a.0) {
        want(Stock::from_cost(cost));
    }
    let placing = world.get_resource::<gizmo::rts::Placing>().map(|p| p.kind);
    let kind = placing.and_then(|k| {
        world
            .get_resource::<GameData>()?
            .buildings
            .keys()
            .nth(k as usize)
            .cloned()
    });
    if let Some(kind) = kind {
        want(crate::sim::modifiers::exact_price(world, player, &kind));
    }
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let refused = world
        .get_resource::<Notices>()
        .and_then(|n| n.latest(player))
        .filter(|n| now.saturating_sub(n.step) < REFUSED_S * u64::from(HZ));
    if let Some(NoticeKind::CannotAfford(s)) = refused.map(|n| n.kind) {
        for (i, n) in [s.food, s.wood, s.gold].into_iter().enumerate() {
            short[i] |= n > 0;
        }
    }
    short
}

/// Where the controls' hint goes: left of the age in the strip, or at the right of it when the age
/// has gone under it.
pub(super) fn hint_box(window: Vec2) -> (Vec2, Vec2) {
    let layout = Layout::of(window);
    let right = if layout.age_under {
        window.x - MENU_ROOM - EDGE
    } else {
        layout.age.0.x - 12.0
    };
    (Vec2::new(right - HINT, 0.0), Vec2::new(HINT, HEIGHT))
}

/// Where the strip's parts go in a window this wide.
struct Layout {
    item: f32,
    /// The raid's box, and whether it is on a plaque under the strip.
    raid: (Vec2, Vec2),
    raid_under: bool,
    age: (Vec2, Vec2),
    age_under: bool,
}

/// Where the settings' button goes: at the window's top right, the strip's or not; larger for a
/// finger.
pub(super) fn menu_box(window: Vec2, touch: bool) -> (Vec2, Vec2) {
    let side = if touch { MENU_TOUCH } else { MENU };
    let top = if touch {
        MENU_EDGE
    } else {
        (HEIGHT - MENU) / 2.0
    };
    (
        Vec2::new(window.x - MENU_EDGE - side, top),
        Vec2::splat(side),
    )
}

/// Where the technology page's button goes: left of the settings' cog, its size.
pub(super) fn techs_box(window: Vec2, touch: bool) -> (Vec2, Vec2) {
    let (at, size) = menu_box(window, touch);
    (at - Vec2::new(size.x + MENU_EDGE, 0.0), size)
}

/// Where the pause's button goes: left of the technology page's, its size.
pub(super) fn pause_box(window: Vec2, touch: bool) -> (Vec2, Vec2) {
    let (at, size) = techs_box(window, touch);
    (at - Vec2::new(size.x + MENU_EDGE, 0.0), size)
}

impl Layout {
    fn of(window: Vec2) -> Self {
        // (the settings' button's room taken off the right)
        let window = Vec2::new(window.x - MENU_ROOM, window.y);
        let n = ITEMS.len() as f32;
        let right = AGE + 12.0 + HINT + EDGE;
        let item = ((window.x - EDGE - right - RAID) / n).clamp(ITEM_LEAST, ITEM);
        let items_end = EDGE + n * item;
        let age_under = items_end + HINT + 12.0 + AGE + EDGE > window.x;
        let raid_under = age_under || items_end + RAID > window.x - right;
        let plaque = |x: f32, width: f32| (Vec2::new(x, HEIGHT + BELOW), Vec2::new(width, PLAQUE));
        let raid = if raid_under {
            plaque(EDGE, RAID)
        } else {
            (Vec2::new(items_end, 0.0), Vec2::new(RAID, HEIGHT))
        };
        let age = if age_under {
            plaque(window.x - EDGE - AGE, AGE)
        } else {
            (
                Vec2::new(window.x - EDGE - AGE, 0.0),
                Vec2::new(AGE, HEIGHT),
            )
        };
        Self {
            item,
            raid,
            raid_under,
            age,
            age_under,
        }
    }
}

/// "Raid in m:ss" until the next scripted wave (`match.ron`'s `waves`); `None` after the last.
fn next_raid(world: &World) -> Option<String> {
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step) as f32 / HZ as f32;
    let data = world.get_resource::<GameData>()?;
    let at = data
        .rules
        .waves
        .iter()
        .map(|w| w.at)
        .filter(|&at| at > now)
        .min_by(f32::total_cmp)?;
    let left = (at - now).ceil() as u32;
    Some(crate::lang::text_with(
        world,
        "strip.raid",
        &[("time", &format!("{}:{:02}", left / 60, left % 60))],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_pointer_is_on_shows_the_resources_it_lacks() {
        let mut world = World::new();
        let have = Stock::from_cost(Cost {
            food: 50,
            wood: 200,
            gold: 0,
        });
        assert_eq!(lacking(&world, PlayerId(0), &have), [false; 3]);
        world.insert_resource(Asking(Some(Cost {
            food: 60,
            wood: 200,
            gold: 0,
        })));
        assert_eq!(
            lacking(&world, PlayerId(0), &have),
            [true, false, false],
            "food short, wood exactly enough, no gold asked"
        );
        world.insert_resource(Asking(None));
        assert_eq!(lacking(&world, PlayerId(0), &have), [false; 3]);
    }

    #[test]
    fn a_wide_strip_holds_everything_and_a_narrow_one_puts_the_raid_and_the_age_under_it() {
        let wide = Layout::of(Vec2::new(1920.0, 1080.0));
        assert_eq!(wide.item, ITEM);
        assert!(!wide.raid_under && !wide.age_under);
        assert!(
            wide.raid.0.x + RAID <= hint_box(Vec2::new(1920.0, 1080.0)).0.x,
            "the raid clear of the hint"
        );
        // (948 px before the settings' and the technology page's buttons took their room)
        let middling = Layout::of(Vec2::new(948.0 + MENU_ROOM, 1028.0));
        assert!(
            middling.raid_under && !middling.age_under,
            "the age still fits"
        );
        assert!(
            EDGE + 5.0 * middling.item <= hint_box(Vec2::new(948.0 + MENU_ROOM, 1028.0)).0.x,
            "the items clear of the hint"
        );
        let narrow = Layout::of(Vec2::new(800.0, 600.0));
        assert!(narrow.age_under && narrow.item == ITEM_LEAST);
    }

    #[test]
    fn the_settings_and_technology_buttons_stand_right_of_everything_in_the_strip() {
        for (window, touch) in [
            (Vec2::new(1920.0, 1080.0), false),
            (Vec2::new(948.0, 1028.0), false),
            (Vec2::new(1164.0, 524.0), true),
        ] {
            let layout = Layout::of(window);
            let (at, size) = menu_box(window, touch);
            let (techs, techs_size) = techs_box(window, touch);
            assert!(at.x + size.x <= window.x && at.y >= 0.0);
            assert!(
                techs.x + techs_size.x < at.x && techs.y == at.y,
                "the technology page's button left of the cog at {window}"
            );
            assert!(
                layout.age.0.x + layout.age.1.x <= techs.x,
                "the age clear of them at {window}"
            );
            assert!(
                hint_box(window).0.x + hint_box(window).1.x <= techs.x,
                "the hint clear of them at {window}"
            );
        }
        assert!(
            menu_box(Vec2::new(1164.0, 524.0), true).1.x >= 56.0,
            "a finger's 48 dp"
        );
    }
}
