//! The technology page (the owner's wish, 2026-12-09: "bir teknoloji sayfası olmalı; kategori
//! kategori yapılacak geliştirmeler bir ağaç şeklinde görünmeli"): F2, or the button left of the
//! settings' cog, opens it over the match; F2, Escape or Close shuts it. The match goes on under it.
//!
//! A tab for each of the villagers' build menus (economy, military, imperial, logistics). On a tab,
//! a row for each of its buildings that researches something the viewer's nation may have — a
//! nation's own building that stands in for a common one named and drawn as its own — and a column
//! for each age: in a building's row and an age's column, what it researches that opens in that age
//! for the viewer, the cheaper first, a line along the row joining them, the building's line through
//! the ages. Each is drawn as it stands for the viewer ([`Standing`]): researched (lit, its edge
//! bright), being researched (a bar of how far), open to research now, waiting for another first
//! (half dimmed), or for a later age (dimmed). The pointer on one tells what it is — the command
//! grid's tooltip: name, cost, effect, where and how long — and where it stands.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::{Sprite, TextAnchor};
use gizmo::ui::{BorderColor, ZIndex};

use super::{
    bare_button, button, clicked, label, node, place, pointed_at, raise, set_fill, set_icon,
    set_text, thick_panel, Button, Fonts, ACCENT, BUTTON_FILL, EDGE, HOVER, OVER, OVER_MARKS,
};
use crate::data::{Age, BuildMenu, GameData, TechDef};
use crate::lang::{self, Kind};
use crate::sim::tech::{self, Standing};
use crate::sim::PlayerId;

const KEY: &str = "f2";
const SHUT: &str = "escape";
/// The tabs: a build menu and its name's key.
const PAGES: [(BuildMenu, &str); 4] = [
    (BuildMenu::Economy, "techs.economy"),
    (BuildMenu::Military, "techs.military"),
    (BuildMenu::Imperial, "techs.imperial"),
    (BuildMenu::Logistics, "techs.logistics"),
];
const AGES: [Age; 5] = [
    Age::Tribal,
    Age::Kingdom,
    Age::Empire,
    Age::Sovereignty,
    Age::Industrial,
];
/// An age's icon, by the age's id (`<age>_age`); the first age has none.
const AGE_ICON: &str = "_age";
/// The tooltips go over the page's buttons.
const TIP: ZIndex = ZIndex(4);

/// The page's margin from the window's sides and foot, its widest, its padding; the title's band,
/// a tab, the ages' heads, the buildings' column, Close.
const MARGIN: f32 = 24.0;
const WIDEST: f32 = 1180.0;
const PAD: f32 = 18.0;
const TITLE: f32 = 48.0;
const TAB: Vec2 = Vec2::new(176.0, 34.0);
const HEAD: f32 = 42.0;
const NAMES: f32 = 190.0;
const CLOSE: Vec2 = Vec2::new(140.0, 34.0);
/// A technology's button at its largest and smallest, the gap between two, a row's padding above
/// and below, a building's and an age's icon.
const ICON: (f32, f32) = (46.0, 28.0);
const GAP: f32 = 6.0;
const ROW_PAD: f32 = 8.0;
const SMALL_ICON: f32 = 30.0;
const AGE_ICON_SIZE: f32 = 24.0;
/// How far researched the one being researched is: a bar this tall along its foot.
const BAR: f32 = 4.0;
/// A tooltip's line, its width and how many letters fit across it, about.
const TIP_LINE: f32 = 21.0;
const TIP_WIDTH: f32 = 430.0;
const TIP_CHARS: usize = 46;

/// A researched one's fill, green `#2f7a4f` in the glass; the line along a row; a later age's
/// hairline, fainter; every other row, a little lighter.
const RESEARCHED: Vec4 = Vec4::new(0.0284, 0.1946, 0.0782, 0.55);
const TRACK: Vec4 = Vec4::new(1.0, 1.0, 1.0, 0.22);
const FAINT: Vec4 = Vec4::new(1.0, 1.0, 1.0, 0.06);
const STRIPE: Vec4 = Vec4::new(1.0, 1.0, 1.0, 0.04);
/// How an icon is drawn: as it is, waiting for another (half dimmed), for a later age (dimmed).
const FULL: Vec4 = Vec4::ONE;
const HALF: Vec4 = Vec4::new(0.6, 0.6, 0.6, 0.85);
const DIM: Vec4 = Vec4::new(0.25, 0.25, 0.25, 0.6);

/// A building's row.
struct Row {
    stripe: Entity,
    icon: Entity,
    name: Entity,
    track: Entity,
}

/// A technology's place.
struct Slot {
    button: Entity,
    bar: Entity,
}

/// What a tab shows: each building, by the id it is drawn as, with its technologies, where each
/// stands and the age it opens in, the cheaper first.
type Content<'a> = Vec<(String, Vec<(&'a TechDef, Standing, Age)>)>;

pub(super) struct TechPage {
    fonts: Fonts,
    open: bool,
    tab: usize,
    /// In the strip, beside the cog.
    opener: Entity,
    panel: Entity,
    title: Entity,
    close: Button,
    tabs: Vec<Button>,
    heads: Vec<(Entity, Entity)>,
    rows: Vec<Row>,
    slots: Vec<Slot>,
    tip_panel: Entity,
    tip: Entity,
}

impl TechPage {
    /// The page's nodes; its rows and places are made as a tab first needs them.
    pub(super) fn spawn(world: &mut World, fonts: Fonts) -> Self {
        let opener = bare_button(world);
        set_icon(world, opener, Some(super::RESEARCH));
        let panel = thick_panel(world);
        let title = label(world, fonts.heading, 22.0, TextAnchor::CenterLeft);
        let close = button(world, fonts.body, 17.0);
        let tabs: Vec<Button> = PAGES
            .iter()
            .map(|_| button(world, fonts.body, 17.0))
            .collect();
        let heads: Vec<(Entity, Entity)> = AGES
            .iter()
            .map(|_| {
                (
                    node(world, Vec4::ZERO, 0.0),
                    label(world, fonts.heading, 15.0, TextAnchor::CenterLeft),
                )
            })
            .collect();
        let tip_panel = thick_panel(world);
        let tip = label(world, fonts.body, 16.0, TextAnchor::TopLeft);
        let mut under = vec![panel, title, close.0, close.1];
        under.extend(tabs.iter().flat_map(|t| [t.0, t.1]));
        under.extend(heads.iter().flat_map(|h| [h.0, h.1]));
        raise(world, &under, OVER);
        raise(world, &[tip_panel, tip], TIP);
        Self {
            fonts,
            open: false,
            tab: 0,
            opener,
            panel,
            title,
            close,
            tabs,
            heads,
            rows: Vec::new(),
            slots: Vec::new(),
            tip_panel,
            tip,
        }
    }

    /// At least `rows` rows and `slots` places.
    fn make_room(&mut self, world: &mut World, rows: usize, slots: usize) {
        while self.rows.len() < rows {
            let row = Row {
                stripe: node(world, STRIPE, 0.0),
                icon: node(world, Vec4::ZERO, 0.0),
                name: label(world, self.fonts.body, 16.0, TextAnchor::CenterLeft),
                track: node(world, TRACK, 0.0),
            };
            raise(world, &[row.stripe, row.icon, row.name, row.track], OVER);
            self.rows.push(row);
        }
        while self.slots.len() < slots {
            let slot = Slot {
                button: bare_button(world),
                bar: node(world, ACCENT, 0.0),
            };
            raise(world, &[slot.button, slot.bar], OVER_MARKS);
            self.slots.push(slot);
        }
    }

    /// Whether it is open (for `--test`).
    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    pub(super) fn update(&mut self, world: &mut World, window: Vec2) {
        let just = |name: &str| {
            world
                .get_resource::<Input>()
                .is_some_and(|i| code_from_name(name).is_some_and(|k| i.is_key_just_pressed(k)))
        };
        let (key, shut) = (just(KEY), just(SHUT));
        let touch = super::touch_first(world);
        let (opener_at, opener_size) = super::strip::techs_box(window, touch);
        place(world, self.opener, opener_at, opener_size, true);
        set_fill(
            world,
            self.opener,
            if self.open || pointed_at(world, self.opener) {
                HOVER
            } else {
                BUTTON_FILL
            },
        );
        if key
            || clicked(world, self.opener)
            || (self.open
                && (clicked(world, self.close.0) || (shut && !super::settings::is_open(world))))
        {
            self.open = !self.open;
            tracing::debug!(open = self.open, "technology page");
        }
        let open = self.open;
        let viewer = world
            .get_resource::<crate::view::Viewer>()
            .map(|v| v.player);
        let data = world.get_resource::<GameData>().map(|d| d.clone());
        let content = match (open, viewer, data.as_ref()) {
            (true, Some(player), Some(data)) => content(world, data, player, PAGES[self.tab].0),
            _ => Vec::new(),
        };
        self.make_room(
            world,
            content.len(),
            content.iter().map(|(_, t)| t.len()).sum(),
        );
        // The minimap stands on a layer of its own over the HUD's: away while the page is open.
        if let Some(map) = world
            .get_resource::<gizmo::rts::Minimap>()
            .map(|m| m.node())
        {
            if let Some(mut s) = world.query_mut::<&mut gizmo::ui::Style>().get_mut(map) {
                let want = if open {
                    gizmo::ui::Display::None
                } else {
                    gizmo::ui::Display::Flex
                };
                if s.display != want {
                    s.display = want;
                }
            }
        }

        // The panel, its title, Close, the tabs.
        let width = (window.x - 2.0 * MARGIN).min(WIDEST);
        let top = super::strip::HEIGHT + 8.0;
        let at = Vec2::new((window.x - width) / 2.0, top);
        let size = Vec2::new(width, (window.y - top - MARGIN).max(0.0));
        place(world, self.panel, at, size, open);
        place(
            world,
            self.title,
            at + Vec2::new(PAD, 4.0),
            Vec2::new(width / 2.0, TITLE),
            open,
        );
        let title = lang::text(world, "techs.title");
        set_text(world, self.title, &title);
        let close_at = at + Vec2::new(width - PAD - CLOSE.x, (TITLE - CLOSE.y) / 2.0 + 4.0);
        place(world, self.close.0, close_at, CLOSE, open);
        place(world, self.close.1, close_at, CLOSE, open);
        set_fill(
            world,
            self.close.0,
            if pointed_at(world, self.close.0) {
                HOVER
            } else {
                BUTTON_FILL
            },
        );
        let words = lang::text(world, "settings.close");
        set_text(world, self.close.1, &words);
        let mut chosen = None;
        for (i, ((b, text), (_, key))) in self.tabs.iter().zip(PAGES).enumerate() {
            let tab_at = at + Vec2::new(PAD + i as f32 * (TAB.x + GAP), TITLE + 4.0);
            place(world, *b, tab_at, TAB, open);
            place(world, *text, tab_at, TAB, open);
            set_fill(
                world,
                *b,
                if i == self.tab || pointed_at(world, *b) {
                    HOVER
                } else {
                    BUTTON_FILL
                },
            );
            if let Some(mut edge) = world.query_mut::<&mut BorderColor>().get_mut(*b) {
                let want = if i == self.tab { ACCENT } else { EDGE };
                if edge.0 != want {
                    edge.0 = want;
                }
            }
            let words = lang::text(world, key);
            set_text(world, *text, &words);
            if open && clicked(world, *b) {
                chosen = Some(i);
            }
        }
        if let Some(i) = chosen {
            self.tab = i;
        }

        // The ages' heads.
        let body = at + Vec2::new(PAD, TITLE + 4.0 + TAB.y + 10.0);
        let column = (width - 2.0 * PAD - NAMES) / AGES.len() as f32;
        for (&(icon, name), age) in self.heads.iter().zip(AGES) {
            let head_at = body
                + Vec2::new(
                    NAMES + AGES.iter().position(|a| *a == age).unwrap_or(0) as f32 * column,
                    0.0,
                );
            let icon_name = format!("{}{AGE_ICON}", format!("{age:?}").to_lowercase());
            let has_icon = world
                .get_resource::<super::Icons>()
                .is_some_and(|i| i.0.contains_key(&icon_name));
            set_icon(world, icon, has_icon.then_some(icon_name.as_str()));
            place(
                world,
                icon,
                head_at + Vec2::new(0.0, (HEAD - AGE_ICON_SIZE) / 2.0),
                Vec2::splat(AGE_ICON_SIZE),
                open && has_icon,
            );
            let indent = if has_icon { AGE_ICON_SIZE + 4.0 } else { 0.0 };
            place(
                world,
                name,
                head_at + Vec2::new(indent, 0.0),
                Vec2::new(column - indent, HEAD),
                open,
            );
            let words = lang::age(world, age);
            set_text(world, name, &words);
        }

        // The rows, as large as they fit.
        let room = Vec2::new(column, (at.y + size.y - PAD) - (body.y + HEAD));
        let (icon, per_line) = fit(&content, room);
        let mut y = body.y + HEAD;
        let mut used = 0;
        let mut tip = None;
        for (r, row) in self.rows.iter().enumerate() {
            let Some((building, techs)) = content.get(r) else {
                for e in [row.stripe, row.icon, row.name, row.track] {
                    place(world, e, Vec2::ZERO, Vec2::ZERO, false);
                }
                continue;
            };
            let lines = AGES
                .iter()
                .map(|age| {
                    techs
                        .iter()
                        .filter(|t| t.2 == *age)
                        .count()
                        .div_ceil(per_line)
                })
                .max()
                .unwrap_or(1)
                .max(1);
            let height = lines as f32 * (icon + GAP) - GAP + 2.0 * ROW_PAD;
            place(
                world,
                row.stripe,
                Vec2::new(body.x, y),
                Vec2::new(width - 2.0 * PAD, height),
                open && r % 2 == 0,
            );
            set_icon(world, row.icon, Some(building));
            place(
                world,
                row.icon,
                Vec2::new(body.x + 4.0, y + (height - SMALL_ICON) / 2.0),
                Vec2::splat(SMALL_ICON),
                open,
            );
            let name = data
                .as_ref()
                .and_then(|d| d.buildings.get(building))
                .map_or_else(
                    || building.clone(),
                    |d| lang::name(world, Kind::Building, building, &d.name),
                );
            place(
                world,
                row.name,
                Vec2::new(body.x + SMALL_ICON + 12.0, y),
                Vec2::new(NAMES - SMALL_ICON - 16.0, height),
                open,
            );
            set_text(world, row.name, &name);
            // Each technology in its age's column, in lines.
            let mut centres: Vec<Vec2> = Vec::new();
            for (a, age) in AGES.iter().enumerate() {
                for (k, (def, standing, _)) in techs.iter().filter(|t| t.2 == *age).enumerate() {
                    let Some(slot) = self.slots.get(used) else {
                        break;
                    };
                    used += 1;
                    let cell = Vec2::new(body.x + NAMES + a as f32 * column + 4.0, y + ROW_PAD);
                    let b_at = cell
                        + Vec2::new(
                            (k % per_line) as f32 * (icon + GAP),
                            (k / per_line) as f32 * (icon + GAP),
                        );
                    centres.push(b_at + Vec2::splat(icon / 2.0));
                    show_tech(world, slot, def, *standing, b_at, icon, open);
                    if open && pointed_at(world, slot.button) {
                        tip = Some((b_at, tooltip(world, data.as_ref(), def, *standing)));
                    }
                }
            }
            // The line through them, at their first line's height.
            let (from, to) = (
                centres.iter().map(|c| c.x).fold(f32::INFINITY, f32::min),
                centres
                    .iter()
                    .map(|c| c.x)
                    .fold(f32::NEG_INFINITY, f32::max),
            );
            let line_y = y + ROW_PAD + icon / 2.0 - 1.0;
            place(
                world,
                row.track,
                Vec2::new(from, line_y),
                Vec2::new((to - from).max(0.0), 2.0),
                open && centres.len() > 1,
            );
            y += height;
        }
        for slot in &self.slots[used.min(self.slots.len())..] {
            place(world, slot.button, Vec2::ZERO, Vec2::ZERO, false);
            place(world, slot.bar, Vec2::ZERO, Vec2::ZERO, false);
        }

        // What the pointer is on: beside it, inside the window.
        let lines = tip
            .as_ref()
            .map_or(1, |(_, t): &(Vec2, String)| t.lines().count().max(1));
        let tip_size = Vec2::new(TIP_WIDTH.min(window.x), lines as f32 * TIP_LINE + 12.0);
        let tip_at = tip.as_ref().map_or(Vec2::ZERO, |(b, _)| {
            let right = *b + Vec2::new(icon + 8.0, 0.0);
            let x = if right.x + tip_size.x > window.x {
                b.x - 8.0 - tip_size.x
            } else {
                right.x
            };
            Vec2::new(x.max(0.0), b.y.min(window.y - tip_size.y).max(0.0))
        });
        let shown = tip.is_some() && !super::settings::is_open(world);
        place(world, self.tip_panel, tip_at, tip_size, shown);
        place(
            world,
            self.tip,
            tip_at + Vec2::new(10.0, 6.0),
            tip_size - Vec2::new(20.0, 12.0),
            shown,
        );
        set_text(world, self.tip, &tip.map(|(_, t)| t).unwrap_or_default());
    }
}

/// Tab `page` for `player`: each of its buildings that researches something theirs, in the menu's
/// order, by the id it is drawn as (their nation's own, standing in), with what it researches.
fn content<'a>(
    world: &World,
    data: &'a GameData,
    player: PlayerId,
    page: BuildMenu,
) -> Content<'a> {
    let mut buildings: Vec<_> = data
        .buildings
        .values()
        .filter_map(|b| {
            b.menu
                .filter(|m| m.page == page)
                .map(|m| (m.slot, b.id.as_str()))
        })
        .collect();
    buildings.sort();
    buildings
        .into_iter()
        .filter_map(|(_, id)| {
            let own = crate::sim::nation::stands_in(world, player, id);
            let mut techs: Vec<(&TechDef, Standing, Age)> = data
                .techs
                .values()
                .filter(|t| t.building == id || own.as_deref() == Some(t.building.as_str()))
                .filter_map(|t| tech::standing(world, player, t).map(|(s, age)| (t, s, age)))
                .collect();
            techs.sort_by_key(|(t, _, age)| {
                (*age, t.cost.food + t.cost.wood + t.cost.gold, t.id.clone())
            });
            (!techs.is_empty()).then(|| (own.unwrap_or_else(|| id.to_string()), techs))
        })
        .collect()
}

/// The largest button, and how many go in a line, at which `content`'s rows fit in `room`: an age's
/// column across, the rows' room down.
fn fit(content: &Content, room: Vec2) -> (f32, usize) {
    let mut icon = ICON.0;
    loop {
        let per_line = (((room.x - 8.0 + GAP) / (icon + GAP)).floor() as usize).max(1);
        let height: f32 = content
            .iter()
            .map(|(_, techs)| {
                let lines = AGES
                    .iter()
                    .map(|age| {
                        techs
                            .iter()
                            .filter(|t| t.2 == *age)
                            .count()
                            .div_ceil(per_line)
                    })
                    .max()
                    .unwrap_or(1)
                    .max(1);
                lines as f32 * (icon + GAP) - GAP + 2.0 * ROW_PAD
            })
            .sum();
        if height <= room.y || icon <= ICON.1 {
            return (icon, per_line);
        }
        icon -= 2.0;
    }
}

/// Draws technology `def` in `slot`, `size` across at `at`, as it stands.
fn show_tech(
    world: &mut World,
    slot: &Slot,
    def: &TechDef,
    standing: Standing,
    at: Vec2,
    size: f32,
    shown: bool,
) {
    place(world, slot.button, at, Vec2::splat(size), shown);
    set_icon(world, slot.button, Some(&def.id));
    let (fill, edge, tint) = match standing {
        Standing::Researched => (RESEARCHED, ACCENT, FULL),
        Standing::Researching(_) | Standing::Queued => (HOVER, ACCENT, FULL),
        Standing::Open => (
            if pointed_at(world, slot.button) {
                HOVER
            } else {
                BUTTON_FILL
            },
            EDGE,
            FULL,
        ),
        Standing::Waits => (BUTTON_FILL, EDGE, HALF),
        Standing::Later(_) => (BUTTON_FILL, FAINT, DIM),
    };
    set_fill(world, slot.button, fill);
    if let Some(mut b) = world.query_mut::<&mut BorderColor>().get_mut(slot.button) {
        if b.0 != edge {
            b.0 = edge;
        }
    }
    if let Some(mut s) = world.query_mut::<&mut Sprite>().get_mut(slot.button) {
        if s.color != tint {
            s.color = tint;
        }
    }
    let done = match standing {
        Standing::Researching(f) => Some(f),
        _ => None,
    };
    place(
        world,
        slot.bar,
        at + Vec2::new(2.0, size - BAR - 2.0),
        Vec2::new((size - 4.0) * done.unwrap_or(0.0), BAR),
        shown && done.is_some(),
    );
}

/// What technology `def` is, and where it stands: the command grid's lines and one more.
fn tooltip(world: &World, data: Option<&GameData>, def: &TechDef, standing: Standing) -> String {
    let mut lines = data
        .map(|d| super::describe::tech(world, d, &def.id))
        .unwrap_or_default();
    let name = |id: &str| {
        data.and_then(|d| d.techs.get(id)).map_or_else(
            || id.to_string(),
            |t| lang::name(world, Kind::Tech, id, &t.name),
        )
    };
    lines.push(match standing {
        Standing::Researched => lang::text(world, "techs.researched"),
        Standing::Researching(f) => lang::text_with(
            world,
            "techs.researching",
            &[("percent", &format!("{:.0}", f * 100.0))],
        ),
        Standing::Queued => lang::text(world, "techs.queued"),
        Standing::Open => lang::text(world, "techs.open"),
        Standing::Waits => {
            let first: Vec<String> = def.requires.iter().map(|r| name(r)).collect();
            lang::text_with(
                world,
                "techs.waits",
                &[("first", &lang::list(world, &first))],
            )
        }
        Standing::Later(age) => {
            lang::text_with(world, "techs.later", &[("age", &lang::age(world, age))])
        }
    });
    lines
        .iter()
        .flat_map(|l| super::command_grid::wrap(l, TIP_CHARS))
        .collect::<Vec<_>>()
        .join("\n")
}
