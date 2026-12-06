//! The selection panel at the bottom centre. One thing selected: its portrait, name, health and
//! what it is doing — a building's queue (five slots), a unit's attack and stance, a worker's job,
//! a resource node's store. Several: one icon per kind, with its count.

use std::collections::BTreeMap;

use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::renderer::text::FontId;
use gizmo::rts::Selection;

use super::{label, node, place, set_fill, set_icon, set_text, INK, WOOD};
use crate::data::{GameData, Resource};
use crate::sim::production::job_steps;
use crate::sim::{Combat, Construction, Health, Job, PlayerId, ProductionQueue, SimBuilding, SimResource, SimUnit, Stance, Task, Worker};
use crate::view::SimView;

const WIDTH: f32 = 560.0;
const HEIGHT: f32 = 170.0;
const PORTRAIT: f32 = 96.0;
const SLOT: f32 = 48.0;
const SLOTS: usize = 8;
/// The command grid's width, so the panel never covers it.
const GRID_WIDTH: f32 = super::command_grid::WIDTH;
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
}

impl Panel {
    pub(super) fn spawn(world: &mut World, font: FontId) -> Self {
        let panel = node(world, WOOD, 2.0);
        let portrait = node(world, INK, 1.0);
        let name = label(world, font, 20.0, TextAnchor::CenterLeft);
        let health_back = node(world, INK, 0.0);
        let health_fill = node(world, HEALTHY, 0.0);
        let health_text = label(world, font, 14.0, TextAnchor::CenterLeft);
        let status = label(world, font, 15.0, TextAnchor::CenterLeft);
        let slots = (0..SLOTS).map(|_| (node(world, INK, 1.0), label(world, font, 14.0, TextAnchor::BottomRight))).collect();
        Self { panel, portrait, name, health_back, health_fill, health_text, status, slots }
    }

    pub(super) fn update(&self, world: &mut World, window: Vec2) {
        let shown = shown(world);
        let visible = shown.is_some();
        let s = shown.unwrap_or_default();
        let x = ((window.x - WIDTH) / 2.0).min(window.x - GRID_WIDTH - WIDTH - 12.0).max(super::minimap::right_edge() + 8.0);
        let at = Vec2::new(x, window.y - HEIGHT - 8.0);
        place(world, self.panel, at, Vec2::new(WIDTH, HEIGHT), visible);
        place(world, self.portrait, at + Vec2::new(12.0, 36.0), Vec2::splat(PORTRAIT), visible);
        set_icon(world, self.portrait, s.portrait.as_deref());
        place(world, self.name, at + Vec2::new(120.0, 8.0), Vec2::new(420.0, 28.0), visible);
        set_text(world, self.name, &s.name);
        let health = s.health.filter(|_| visible);
        place(world, self.health_back, at + Vec2::new(120.0, 42.0), Vec2::new(300.0, 10.0), health.is_some());
        let share = health.map_or(0.0, |(hp, max)| (hp / max.max(1.0)).clamp(0.0, 1.0));
        place(world, self.health_fill, at + Vec2::new(120.0, 42.0), Vec2::new(300.0 * share, 10.0), health.is_some() && share > 0.0);
        set_fill(world, self.health_fill, HEALTHY.lerp(HURT, 1.0 - share));
        place(world, self.health_text, at + Vec2::new(428.0, 37.0), Vec2::new(120.0, 20.0), health.is_some());
        set_text(world, self.health_text, &health.map_or(String::new(), |(hp, max)| format!("{} / {}", hp.ceil().max(0.0), max)));
        place(world, self.status, at + Vec2::new(120.0, 58.0), Vec2::new(430.0, 28.0), visible);
        set_text(world, self.status, &s.status);
        for (i, (slot, count)) in self.slots.iter().enumerate() {
            let filled = s.slots.get(i);
            let slot_at = at + Vec2::new(120.0 + i as f32 * (SLOT + 6.0), 100.0);
            place(world, *slot, slot_at, Vec2::splat(SLOT), visible && (filled.is_some() || i < 5 && s.status.starts_with("Training")));
            set_icon(world, *slot, filled.map(|(icon, _)| icon.as_str()));
            place(world, *count, slot_at, Vec2::splat(SLOT - 3.0), visible && filled.is_some());
            set_text(world, *count, filled.map_or("", |(_, n)| n.as_str()));
        }
    }
}

/// What the viewer has selected, as the panel shows it; `None` for nothing.
fn shown(world: &World) -> Option<Shown> {
    let selection = world.get_resource::<Selection>()?;
    let views = world.query::<&SimView>();
    let sims: Vec<Entity> = selection.entities().iter().filter_map(|&e| views.get(e).map(|v| v.sim)).filter(|&e| world.live(e).is_some()).collect();
    let data = world.get_resource::<GameData>()?;
    match sims.as_slice() {
        [] => None,
        [one] => Some(one_thing(world, &data, *one)),
        many => {
            // One icon per kind, with its count, in the order the kinds were first selected.
            let mut kinds: BTreeMap<String, (usize, usize)> = BTreeMap::new();
            for (order, &e) in many.iter().enumerate() {
                let kind = world.query::<&SimUnit>().get(e).map(|u| u.kind.clone()).or_else(|| world.query::<&SimBuilding>().get(e).map(|b| b.kind.clone()));
                if let Some(kind) = kind {
                    kinds.entry(kind).or_insert((order, 0)).1 += 1;
                }
            }
            let mut groups: Vec<(usize, String, usize)> = kinds.into_iter().map(|(k, (order, n))| (order, k, n)).collect();
            groups.sort();
            Some(Shown {
                portrait: None,
                name: format!("{} selected", many.len()),
                health: None,
                status: String::new(),
                slots: groups.into_iter().map(|(_, k, n)| (k, n.to_string())).collect(),
            })
        }
    }
}

fn one_thing(world: &World, data: &GameData, e: Entity) -> Shown {
    let health = world.query::<&Health>().get(e).map(|h| (h.hp, h.max));
    if let Some(u) = world.query::<&SimUnit>().get(e) {
        let def = data.unit(&u.kind);
        let mut status = def
            .and_then(|d| d.attack.as_ref().map(|a| (d, a)))
            .map(|(d, a)| {
                let range = if a.range > 0.0 { format!(" · range {}", a.range) } else { String::new() };
                format!("Attack {}{range} · armour {}/{}", a.damage, d.armor.melee, d.armor.pierce)
            })
            .unwrap_or_default();
        if let Some(w) = world.query::<&Worker>().get(e) {
            status = worker_status(w);
        } else if let Some(c) = world.query::<&Combat>().get(e) {
            status.push_str(&format!(" · {}", stance_name(c.stance)));
        }
        // A transport: how many are aboard, of how many.
        if let Some((aboard, room)) = crate::sim::garrison::filled(world, e) {
            let carrying = format!("Carrying {aboard} of {room}");
            status = if status.is_empty() { carrying } else { format!("{status} · {carrying}") };
        }
        return Shown { portrait: Some(u.kind.clone()), name: def.map_or(u.kind.clone(), |d| d.name.clone()), health, status, slots: Vec::new() };
    }
    if let Some(b) = world.query::<&SimBuilding>().get(e) {
        let name = data.buildings.get(&b.kind).map_or(b.kind.clone(), |d| d.name.clone());
        if let Some(c) = world.query::<&Construction>().get(e) {
            let status = format!("Building {:.0}%", c.progress() * 100.0);
            return Shown { portrait: Some(b.kind.clone()), name, health, status, slots: Vec::new() };
        }
        let (status, slots) = world.query::<&ProductionQueue>().get(e).map_or((String::new(), Vec::new()), |q| queue_status(world, b.owner, data, q));
        // A local store: what it holds, of how much.
        let status = match store_status(world, e, data, &b.kind) {
            Some(held) if status.is_empty() => held,
            Some(held) => format!("{status} · {held}"),
            None => status,
        };
        // A shelter: how many are inside, of how many.
        let status = match crate::sim::garrison::filled(world, e) {
            Some((inside, room)) if status.is_empty() => format!("Sheltering {inside} of {room}"),
            Some((inside, room)) => format!("{status} · sheltering {inside} of {room}"),
            None => status,
        };
        return Shown { portrait: Some(b.kind.clone()), name, health, status, slots };
    }
    if let Some(n) = world.query::<&SimResource>().get(e) {
        let icon = match n.resource {
            Resource::Food => "food",
            Resource::Wood => "wood",
            Resource::Gold => "gold",
        };
        let name = data.resources.get(&n.kind).map_or(n.kind.clone(), |d| d.name.clone());
        let left = n.remaining / crate::sim::economy::MICRO;
        return Shown { portrait: Some(icon.into()), name, health: None, status: format!("{left} left"), slots: Vec::new() };
    }
    Shown::default()
}

fn worker_status(w: &Worker) -> String {
    let carrying = w.carrying.map(|(r, m)| format!(" · carrying {} {:?}", m / crate::sim::economy::MICRO, r).to_lowercase()).unwrap_or_default();
    let doing = match &w.task {
        Task::Idle => "Idle".to_string(),
        Task::ToNode(_) | Task::Gathering(_) => "Gathering".to_string(),
        Task::ToDrop { .. } => "Carrying to a drop-off".to_string(),
        Task::Build(_) => "Building".to_string(),
    };
    format!("{doing}{carrying}")
}

fn queue_status(world: &World, owner: PlayerId, data: &GameData, q: &ProductionQueue) -> (String, Vec<(String, String)>) {
    // A slot shows what is made: the unit, the technology, the age, the upgrade.
    let slots: Vec<(String, String)> = q
        .items
        .iter()
        .map(|j| match j {
            Job::Unit(u) => (u.clone(), String::new()),
            Job::Tech(t) => (t.clone(), String::new()),
            Job::Advance(age) => (crate::control::grid::age_icon(*age), String::new()),
            Job::Upgrade(_) => (crate::control::grid::UPGRADE_ICON.to_string(), String::new()),
        })
        .collect();
    let repeat = if q.repeat { " · repeat on" } else { "" };
    let name = |j: &Job| match j {
        Job::Unit(u) => data.unit(u).map_or(u.clone(), |d| d.name.clone()),
        Job::Tech(t) => data.techs.get(t).map_or(t.clone(), |d| d.name.clone()),
        Job::Advance(a) => data.ages.get(a).map_or(format!("{a:?}"), |d| format!("the {}", d.name)),
        Job::Upgrade(b) => data.buildings.get(b).map_or(b.clone(), |d| d.name.clone()),
    };
    let status = match q.items.front() {
        Some(first) if q.housed => format!("Training {} — needs a house{repeat}", name(first)),
        Some(first) => {
            let share = q.fraction(job_steps(world, owner, first));
            let doing = match first {
                Job::Unit(_) => "Training",
                Job::Tech(_) => "Researching",
                Job::Advance(_) => "Advancing to",
                Job::Upgrade(_) => "Upgrading into",
            };
            format!("{doing} {} {:.0}%{repeat}", name(first), share * 100.0)
        }
        None => format!("Idle{repeat}"),
    };
    (status, slots)
}

/// "Holds 120 of 600: 80 food, 40 wood" for a drop-off away from the town center; `None` for one
/// that writes to the main stock.
fn store_status(world: &World, building: gizmo::prelude::Entity, data: &GameData, kind: &str) -> Option<String> {
    if crate::sim::depot::is_main(world, building) || data.buildings.get(kind).is_none_or(|b| b.accepts.is_empty()) {
        return None;
    }
    let held = world.query::<&crate::sim::Store>().get(building).copied().unwrap_or_default();
    let of = data.buildings.get(kind).and_then(|b| b.capacity).map(|c| format!(" of {c}")).unwrap_or_default();
    let parts: Vec<String> = [("food", held.held.food), ("wood", held.held.wood), ("gold", held.held.gold)]
        .into_iter()
        .filter(|(_, n)| *n >= crate::sim::economy::MICRO)
        .map(|(name, n)| format!("{} {name}", n / crate::sim::economy::MICRO))
        .collect();
    let list = if parts.is_empty() { String::new() } else { format!(": {}", parts.join(", ")) };
    Some(format!("Holds {}{of}{list}", held.total()))
}

fn stance_name(stance: Stance) -> &'static str {
    match stance {
        Stance::Aggressive => "aggressive",
        Stance::Defensive => "defensive",
        Stance::StandGround => "standing ground",
        Stance::Passive => "passive",
    }
}
