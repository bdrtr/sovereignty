//! The selection panel at the bottom centre. One thing selected: its portrait, name, health and
//! what it is doing — a building's queue (five slots), a unit's attack and stance, a worker's job,
//! a resource node's store. Several: one icon per kind, with its count.
//!
//! It takes the room between the minimap and the command grid, the wireframe's width at the most:
//! in a narrow window it is narrower, its health bar shorter and the slots that do not fit left
//! out.

use std::collections::BTreeMap;

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::rts::Selection;

use super::{badge, label, node, panel, place, place_badge, set_fill, set_icon, set_text, WELL};
use crate::data::{GameData, Resource};
use crate::lang::{self, Kind};
use crate::sim::production::job_steps;
use crate::sim::{
    Combat, Construction, Health, Job, PlayerId, ProductionQueue, SimBuilding, SimResource,
    SimUnit, Stance, Task, Worker,
};
use crate::view::SimView;

const WIDTH: f32 = 560.0;
/// Narrower than this it would cover the minimap or the grid rather than shrink.
const LEAST: f32 = 380.0;
/// Its gap to the minimap and the grid, pixels.
const SIDE: f32 = 12.0;
/// Where the name, the bar and the slots begin, right of the portrait; the health's number's
/// width after the bar.
const TEXT: f32 = 120.0;
const NUMBER: f32 = 116.0;
const HEIGHT: f32 = 170.0;
const PORTRAIT: f32 = 96.0;
const SLOT: f32 = 48.0;
const SLOTS: usize = 8;
/// The command grid's width, so the panel never covers it.
const GRID_WIDTH: f32 = super::command_grid::WIDTH + super::command_grid::MARGIN;
const HEALTHY: Vec4 = Vec4::new(0.0513, 0.4179, 0.0685, 1.0);
const HURT: Vec4 = Vec4::new(0.5210, 0.0331, 0.0194, 1.0);

pub(super) struct Panel {
    panel: Entity,
    portrait: Entity,
    name: Entity,
    health_back: Entity,
    health_fill: Entity,
    health_text: Entity,
    status: Entity,
    slots: Vec<(Entity, Entity)>,
}

/// What the panel shows this frame.
#[derive(Default)]
struct Shown {
    portrait: Option<String>,
    name: String,
    health: Option<(f32, f32)>,
    status: String,
    /// Icons in the slots, each with a number (a count, or nothing).
    slots: Vec<(String, String)>,
    /// A queue at work: its five slots show, the empty ones too.
    queued: bool,
}

impl Panel {
    pub(super) fn spawn(world: &mut World, fonts: super::Fonts) -> Self {
        let panel = panel(world);
        let portrait = node(world, WELL, 1.0);
        let name = label(world, fonts.heading, 20.0, TextAnchor::CenterLeft);
        let health_back = node(world, WELL, 0.0);
        let health_fill = node(world, HEALTHY, 0.0);
        let health_text = label(world, fonts.body, 14.0, TextAnchor::CenterLeft);
        let status = label(world, fonts.body, 15.0, TextAnchor::CenterLeft);
        let slots = (0..SLOTS)
            .map(|_| (node(world, WELL, 1.0), badge(world, fonts.body, 13.0)))
            .collect();
        Self {
            panel,
            portrait,
            name,
            health_back,
            health_fill,
            health_text,
            status,
            slots,
        }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        let shown = shown(world);
        let visible = shown.is_some();
        let s = shown.unwrap_or_default();
        let (x, width) = span(window);
        let at = Vec2::new(x, window.y - HEIGHT - 8.0);
        place(world, self.panel, at, Vec2::new(width, HEIGHT), visible);
        place(
            world,
            self.portrait,
            at + Vec2::new(12.0, 36.0),
            Vec2::splat(PORTRAIT),
            visible && s.portrait.is_some(),
        );
        set_icon(world, self.portrait, s.portrait.as_deref());
        let inside = width - TEXT - 12.0;
        let name_x = if s.portrait.is_some() { TEXT } else { 14.0 };
        place(
            world,
            self.name,
            at + Vec2::new(name_x, 8.0),
            Vec2::new(width - name_x - 12.0, 28.0),
            visible,
        );
        set_text(world, self.name, &s.name);
        let health = s.health.filter(|_| visible);
        let bar = (inside - NUMBER).min(300.0);
        place(
            world,
            self.health_back,
            at + Vec2::new(TEXT, 42.0),
            Vec2::new(bar, 10.0),
            health.is_some(),
        );
        let share = health.map_or(0.0, |(hp, max)| (hp / max.max(1.0)).clamp(0.0, 1.0));
        place(
            world,
            self.health_fill,
            at + Vec2::new(TEXT, 42.0),
            Vec2::new(bar * share, 10.0),
            health.is_some() && share > 0.0,
        );
        set_fill(world, self.health_fill, HEALTHY.lerp(HURT, 1.0 - share));
        place(
            world,
            self.health_text,
            at + Vec2::new(TEXT + bar + 8.0, 37.0),
            Vec2::new(NUMBER - 8.0, 20.0),
            health.is_some(),
        );
        set_text(
            world,
            self.health_text,
            &health.map_or(String::new(), |(hp, max)| {
                format!("{} / {}", hp.ceil().max(0.0), max)
            }),
        );
        place(
            world,
            self.status,
            at + Vec2::new(TEXT, 58.0),
            Vec2::new(inside, 28.0),
            visible,
        );
        set_text(world, self.status, &s.status);
        for (i, (slot, count)) in self.slots.iter().enumerate() {
            let filled = s.slots.get(i);
            // Under the name, beside the portrait; with no portrait (several selected), from the
            // left edge, as many across as fit.
            let (first, row) = if s.portrait.is_some() {
                (TEXT, 100.0)
            } else {
                (14.0, 46.0)
            };
            let slot_at = at + Vec2::new(first + i as f32 * (SLOT + 6.0), row);
            let fits = slot_at.x + SLOT <= at.x + width - 10.0;
            let filled = filled.filter(|_| fits);
            place(
                world,
                *slot,
                slot_at,
                Vec2::splat(SLOT),
                fits && visible && (filled.is_some() || i < 5 && s.queued),
            );
            set_icon(world, *slot, filled.map(|(icon, _)| icon.as_str()));
            place_badge(
                world,
                *count,
                slot_at,
                Vec2::splat(SLOT),
                filled.map_or("", |(_, n)| n.as_str()),
                visible && filled.is_some(),
            );
        }
    }
}

/// The panel's left edge and width in a window `window` across: centred, the wireframe's width at
/// the most, between the minimap and the grid.
fn span(window: Vec2) -> (f32, f32) {
    let left = super::minimap::right_edge() + SIDE;
    let right = window.x - GRID_WIDTH - SIDE;
    let width = (right - left).clamp(LEAST, WIDTH);
    let x = ((window.x - width) / 2.0).min(right - width).max(left);
    (x, width)
}

/// What the viewer has selected, as the panel shows it; `None` for nothing.
fn shown(world: &World) -> Option<Shown> {
    let selection = world.get_resource::<Selection>()?;
    let views = world.query::<&SimView>();
    let sims: Vec<Entity> = selection
        .entities()
        .iter()
        .filter_map(|&e| views.get(e).map(|v| v.sim))
        .filter(|&e| world.live(e).is_some())
        .collect();
    let data = world.get_resource::<GameData>()?;
    match sims.as_slice() {
        [] => None,
        [one] => Some(one_thing(world, &data, *one)),
        many => {
            // One icon per kind, with its count, in the order the kinds were first selected.
            let mut kinds: BTreeMap<String, (usize, usize)> = BTreeMap::new();
            for (order, &e) in many.iter().enumerate() {
                let kind = world
                    .query::<&SimUnit>()
                    .get(e)
                    .map(|u| u.kind.clone())
                    .or_else(|| world.query::<&SimBuilding>().get(e).map(|b| b.kind.clone()));
                if let Some(kind) = kind {
                    kinds.entry(kind).or_insert((order, 0)).1 += 1;
                }
            }
            let mut groups: Vec<(usize, String, usize)> = kinds
                .into_iter()
                .map(|(k, (order, n))| (order, k, n))
                .collect();
            groups.sort();
            Some(Shown {
                portrait: None,
                name: lang::count(world, "selection.many", many.len() as i64, &[]),
                health: None,
                status: String::new(),
                slots: groups
                    .into_iter()
                    .map(|(_, k, n)| (k, n.to_string()))
                    .collect(),
                queued: false,
            })
        }
    }
}

fn one_thing(world: &World, data: &GameData, e: Entity) -> Shown {
    let t = |key: &str, args: &[(&str, &str)]| lang::text_with(world, key, args);
    let health = world.query::<&Health>().get(e).map(|h| (h.hp, h.max));
    if let Some(u) = world.query::<&SimUnit>().get(e) {
        let def = data.unit(&u.kind);
        let mut status = def
            .and_then(|d| d.attack.as_ref().map(|a| (d, a)))
            .map(|(d, a)| {
                let (damage, melee, pierce) = (
                    lang::number(world, a.damage),
                    lang::number(world, d.armor.melee),
                    lang::number(world, d.armor.pierce),
                );
                if a.range > 0.0 {
                    t(
                        "selection.attack_ranged",
                        &[
                            ("damage", &damage),
                            ("range", &lang::number(world, a.range)),
                            ("melee", &melee),
                            ("pierce", &pierce),
                        ],
                    )
                } else {
                    t(
                        "selection.attack",
                        &[("damage", &damage), ("melee", &melee), ("pierce", &pierce)],
                    )
                }
            })
            .unwrap_or_default();
        if let Some(w) = world.query::<&Worker>().get(e) {
            status = worker_status(world, w);
        } else if let Some(c) = world.query::<&Combat>().get(e) {
            status.push_str(&format!(" · {}", stance_name(world, c.stance)));
        }
        // A transport: how many are aboard, of how many.
        if let Some((aboard, room)) = crate::sim::garrison::filled(world, e) {
            let carrying = t(
                "selection.aboard",
                &[("n", &aboard.to_string()), ("room", &room.to_string())],
            );
            status = if status.is_empty() {
                carrying
            } else {
                format!("{status} · {carrying}")
            };
        }
        let name = def.map_or(u.kind.clone(), |d| {
            lang::name(world, Kind::Unit, &u.kind, &d.name)
        });
        return Shown {
            portrait: Some(u.kind.clone()),
            name,
            health,
            status,
            slots: Vec::new(),
            queued: false,
        };
    }
    if let Some(b) = world.query::<&SimBuilding>().get(e) {
        let name = data.buildings.get(&b.kind).map_or(b.kind.clone(), |d| {
            lang::name(world, Kind::Building, &b.kind, &d.name)
        });
        if let Some(c) = world.query::<&Construction>().get(e) {
            let status = t(
                "selection.building",
                &[("percent", &format!("{:.0}", c.progress() * 100.0))],
            );
            return Shown {
                portrait: Some(b.kind.clone()),
                name,
                health,
                status,
                slots: Vec::new(),
                queued: false,
            };
        }
        let (status, slots, queued) = world
            .query::<&ProductionQueue>()
            .get(e)
            .map_or((String::new(), Vec::new(), false), |q| {
                queue_status(world, b.owner, data, q)
            });
        // Each of what it does besides, after the first: a factory's making, a store's holding, a
        // shelter's sheltering.
        let mut parts: Vec<String> = Some(status).filter(|s| !s.is_empty()).into_iter().collect();
        if let Some(r) = crate::sim::factory::output(world, e) {
            parts.push(t("selection.making", &[("what", &resource(world, r))]));
        }
        if let Some(held) = store_status(world, e, data, &b.kind) {
            parts.push(held);
        }
        if let Some((inside, room)) = crate::sim::garrison::filled(world, e) {
            parts.push(t(
                "selection.sheltering",
                &[("n", &inside.to_string()), ("room", &room.to_string())],
            ));
        }
        return Shown {
            portrait: Some(b.kind.clone()),
            name,
            health,
            status: lang::capital(&parts.join(" · ")),
            slots,
            queued,
        };
    }
    if let Some(n) = world.query::<&SimResource>().get(e) {
        let icon = match n.resource {
            Resource::Food => "food",
            Resource::Wood => "wood",
            Resource::Gold => "gold",
        };
        let name = data.resources.get(&n.kind).map_or(n.kind.clone(), |d| {
            lang::name(world, Kind::Node, &n.kind, &d.name)
        });
        let left = (n.remaining / crate::sim::economy::MICRO).to_string();
        return Shown {
            portrait: Some(icon.into()),
            name,
            health: None,
            status: t("selection.left", &[("n", &left)]),
            slots: Vec::new(),
            queued: false,
        };
    }
    Shown::default()
}

/// "food", in the player's language.
fn resource(world: &World, r: Resource) -> String {
    lang::text(
        world,
        match r {
            Resource::Food => "stock.food",
            Resource::Wood => "stock.wood",
            Resource::Gold => "stock.gold",
        },
    )
}

fn worker_status(world: &World, w: &Worker) -> String {
    let doing = lang::text(
        world,
        match &w.task {
            Task::Idle => "worker.idle",
            Task::ToNode(_) | Task::Gathering(_) => "worker.gathering",
            Task::ToDrop { .. } => "worker.to_drop",
            Task::Build(_) => "worker.building",
        },
    );
    match w.carrying {
        Some((r, m)) => {
            let carrying = lang::text_with(
                world,
                "worker.carrying",
                &[
                    ("n", &(m / crate::sim::economy::MICRO).to_string()),
                    ("what", &resource(world, r)),
                ],
            );
            format!("{doing} · {carrying}")
        }
        None => doing,
    }
}

/// What the queue is at, its slots' icons, and whether it is at work.
fn queue_status(
    world: &World,
    owner: PlayerId,
    data: &GameData,
    q: &ProductionQueue,
) -> (String, Vec<(String, String)>, bool) {
    // A slot shows what is made: the unit, the technology, the age, the upgrade.
    let slots: Vec<(String, String)> = q
        .items
        .iter()
        .map(|j| match j {
            Job::Unit(u) => (u.clone(), String::new()),
            Job::Tech(t) => (t.clone(), String::new()),
            Job::Advance(age) => (crate::control::grid::age_icon(*age), String::new()),
            Job::Upgrade(_) => (
                crate::control::grid::UPGRADE_ICON.to_string(),
                String::new(),
            ),
        })
        .collect();
    let name = |j: &Job| match j {
        Job::Unit(u) => data
            .unit(u)
            .map_or(u.clone(), |d| lang::name(world, Kind::Unit, u, &d.name)),
        Job::Tech(t) => data
            .techs
            .get(t)
            .map_or(t.clone(), |d| lang::name(world, Kind::Tech, t, &d.name)),
        Job::Advance(a) => crate::lang::age(world, *a),
        Job::Upgrade(b) => data
            .buildings
            .get(b)
            .map_or(b.clone(), |d| lang::name(world, Kind::Building, b, &d.name)),
    };
    let mut status = match q.items.front() {
        Some(first) if q.housed => {
            lang::text_with(world, "queue.housed", &[("name", &name(first))])
        }
        Some(first) => {
            let share = q.fraction(job_steps(world, owner, first));
            let key = match first {
                Job::Unit(_) => "queue.training",
                Job::Tech(_) => "queue.researching",
                Job::Advance(_) => "queue.advancing",
                Job::Upgrade(_) => "queue.upgrading",
            };
            lang::text_with(
                world,
                key,
                &[
                    ("name", &name(first)),
                    ("percent", &format!("{:.0}", share * 100.0)),
                ],
            )
        }
        None => lang::text(world, "queue.idle"),
    };
    if q.repeat {
        status.push_str(&lang::text(world, "queue.repeat"));
    }
    (status, slots, !q.items.is_empty())
}

/// "Holds 120 of 600: 80 food, 40 wood" for a drop-off away from the town center; `None` for one
/// that writes to the main stock.
fn store_status(
    world: &World,
    building: gizmo::prelude::Entity,
    data: &GameData,
    kind: &str,
) -> Option<String> {
    if crate::sim::depot::is_main(world, building)
        || data
            .buildings
            .get(kind)
            .is_none_or(|b| b.accepts.is_empty())
    {
        return None;
    }
    let held = world
        .query::<&crate::sim::Store>()
        .get(building)
        .copied()
        .unwrap_or_default();
    let total = held.total().to_string();
    let mut words = match data.buildings.get(kind).and_then(|b| b.capacity) {
        Some(c) => lang::text_with(
            world,
            "selection.holds_of",
            &[("n", &total), ("of", &c.to_string())],
        ),
        None => lang::text_with(world, "selection.holds", &[("n", &total)]),
    };
    let parts: Vec<String> = [
        (Resource::Food, held.held.food),
        (Resource::Wood, held.held.wood),
        (Resource::Gold, held.held.gold),
    ]
    .into_iter()
    .filter(|(_, n)| *n >= crate::sim::economy::MICRO)
    .map(|(r, n)| {
        lang::text_with(
            world,
            "describe.amount",
            &[
                ("n", &(n / crate::sim::economy::MICRO).to_string()),
                ("what", &resource(world, r)),
            ],
        )
    })
    .collect();
    if !parts.is_empty() {
        words.push_str(&format!(": {}", parts.join(", ")));
    }
    Some(words)
}

fn stance_name(world: &World, stance: Stance) -> String {
    lang::text(
        world,
        match stance {
            Stance::Aggressive => "stance.aggressive",
            Stance::Defensive => "stance.defensive",
            Stance::StandGround => "stance.standing_ground",
            Stance::Passive => "stance.passive",
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_keeps_between_the_minimap_and_the_grid() {
        let (x, width) = span(Vec2::new(1920.0, 1080.0));
        assert_eq!(width, WIDTH, "full width in a wide window");
        assert!((x - (1920.0 - WIDTH) / 2.0).abs() < 1e-3, "centred");
        let window = Vec2::new(948.0, 1028.0);
        let (x, width) = span(window);
        assert!(
            x >= super::super::minimap::right_edge() + SIDE
                && x + width <= window.x - GRID_WIDTH - SIDE,
            "{x} {width}"
        );
    }
}
