//! The command grid (design document, section 10): up to 3 × 4 commands for what is selected, keyed
//! R T Y U / F G H J / V B N M — the block right of W A S D, which move the camera. One definition
//! serves the keys and the HUD's buttons, so the two never disagree.
//!
//! - **Villagers:** R the economic buildings, T the military ones (a page each: its buildings in the
//!   slots `data/buildings.ron` gives them, J/M back — placing one with the mouse); F stop.
//! - **Soldiers:** F stop; V aggressive, B defensive, N stand ground, M passive.
//! - **Carriers (carts, wagons):** R gives them a haul line — the store they load at, then the one
//!   they unload at, picked by click or tap ([`super::line`]); F stop.
//! - **A building that trains:** its units along the top row, R T Y U (Shift: five), G repeat mode.
//! - **A building that researches:** its technologies open to the player now, V B N M then F H J.
//! - **The town center:** U advances to the next age (the grid offers it while there is one).
//! - **A market:** V B buy a lot of food or wood, N M sell one, at the viewer's prices.
//! - **A mill:** R queues a farm reseed (Shift: five), paid now at a farm's price.
//! - **A building the viewer's nation packs (the Mongols'):** J packs it up; a packed building R
//!   to set it up where it is put down, F stop.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::rts::{Placing, Selection};

use crate::data::{BuildMenu, Cost, GameData, MenuPlace};
use crate::grid::CELL_SIZE;
use crate::lang::{self, Kind};
use crate::sim::{
    Combat, Command, CommandKind, CommandQueue, Construction, ProductionQueue, Reseeds,
    SimBuilding, SimClock, SimId, SimUnit, Stance, Stock, Stocks, Worker,
};
use crate::view::{SimView, Viewer};

/// The grid's keys, row by row.
pub const KEYS: [[&str; 4]; 3] = [
    ["r", "t", "y", "u"],
    ["f", "g", "h", "j"],
    ["v", "b", "n", "m"],
];
/// How many units Shift and the train key queue.
const SHIFT_BATCH: usize = 5;
/// The build page the villager grid shows: `None`, the pages themselves. Interface state, not the
/// simulation's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BuildPage(pub Option<BuildMenu>);
/// The stances, in the grid's third row.
const STANCES: [Stance; 4] = [
    Stance::Aggressive,
    Stance::Defensive,
    Stance::StandGround,
    Stance::Passive,
];

/// What a grid slot does.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Start placing a building (its id).
    Place(String),
    /// Open a build page, or go back to the pages (`None`).
    Page(Option<BuildMenu>),
    /// Queue a unit (its id) at the selected buildings.
    Train(String),
    /// Queue a technology (its id) at the first selected building that researches it.
    Research(String),
    /// Start advancing into the next age at the selected town center.
    Advance,
    /// Upgrade the selected building into what its data upgrades it to.
    Upgrade,
    /// Buy (`true`) or sell a lot of a resource at the selected market.
    Barter(crate::data::Resource, bool),
    /// Have the selected factories make a resource.
    Output(crate::data::Resource),
    /// Turn repeat mode on (or off, when it is on everywhere).
    Repeat,
    /// Queue a farm reseed at the selected mill (Shift: five).
    Reseed,
    /// Let everyone sheltering in the selected buildings out.
    Ungarrison,
    /// Pack the selected buildings up.
    Pack,
    /// Place the selected packed building (its kind) to be set up there.
    SetUp(String),
    Stance(Stance),
    Stop,
    /// Give the selected carriers a haul line: two stores picked ([`super::line`]).
    Line,
}

/// One slot of the grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub action: Action,
    /// The icon's name in `assets/ui/icons/`.
    pub icon: String,
    /// Its key, as `KEYS` names it.
    pub key: &'static str,
    /// The thing's display name, for a tooltip.
    pub label: String,
    /// The setting it stands for is on (repeat mode, the stance every selected unit has).
    pub on: bool,
    /// What it costs, for something built or trained.
    pub cost: Option<Cost>,
    /// The viewer may do it now: their stock covers the cost (true for what costs nothing) and,
    /// for a unit with a limit, they have fewer than it.
    pub available: bool,
}

/// The grid for the current selection: rows of four, `None` an empty slot.
pub type Grid = [[Option<Slot>; 4]; 3];

/// What the viewer has selected, by kind.
#[derive(Default)]
struct Selected {
    workers: Vec<SimId>,
    /// Units that fight and are not workers.
    soldiers: Vec<(SimId, Stance)>,
    /// Units that haul between stores (carts, wagons).
    carriers: Vec<SimId>,
    /// Buildings that train: id, kind, repeat on.
    trainers: Vec<(SimId, String, bool)>,
    /// Every unit, for stop.
    units: Vec<SimId>,
    /// Finished buildings that keep the reseed queue (mills).
    mills: Vec<SimId>,
    /// Finished buildings the viewer's nation packs, and whether each is packing already.
    packable: Vec<(SimId, bool)>,
    /// Packed buildings: id, the building's kind.
    packed: Vec<(SimId, String)>,
    /// Finished buildings that make a resource (factories), and the one each makes.
    factories: Vec<(SimId, crate::data::Resource)>,
}

fn selected(world: &World) -> Selected {
    let mut out = Selected::default();
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return out;
    };
    let Some(selection) = world.get_resource::<Selection>() else {
        return out;
    };
    let views = world.query::<&SimView>();
    let units = world.query::<&SimUnit>();
    let workers = world.query::<&Worker>();
    let fighters = world.query::<&Combat>();
    let buildings = world.query::<(&SimBuilding, &ProductionQueue)>();
    let plain = world.query::<&SimBuilding>();
    let sites = world.query::<&Construction>();
    let packs = crate::sim::nation::packs(world, viewer)
        .map(|p| p.buildings)
        .unwrap_or_default();
    let packed = world.query::<&crate::sim::packing::Packed>();
    for v in selection.entities().iter().filter_map(|&e| views.get(e)) {
        let finished =
            plain.get(v.sim).is_some_and(|b| b.owner == viewer) && sites.get(v.sim).is_none();
        if let Some(making) = crate::sim::factory::output(world, v.sim).filter(|_| finished) {
            out.factories.push((v.id, making));
        }
        if plain.get(v.sim).is_some_and(|b| {
            b.owner == viewer && packs.contains(&b.kind) && sites.get(v.sim).is_none()
        }) {
            out.packable
                .push((v.id, crate::sim::packing::packing(world, v.sim)));
        }
        if units.get(v.sim).is_some_and(|u| u.owner == viewer) {
            out.units.push(v.id);
            if let Some(p) = packed.get(v.sim) {
                out.packed.push((v.id, p.building.clone()));
            } else if workers.get(v.sim).is_some() {
                out.workers.push(v.id);
            } else if units.get(v.sim).is_some_and(|u| {
                world
                    .get_resource::<GameData>()
                    .is_some_and(|d| d.unit(&u.kind).is_some_and(|d| d.haul.is_some()))
            }) {
                out.carriers.push(v.id);
            } else if let Some(c) = fighters.get(v.sim) {
                out.soldiers.push((v.id, c.stance));
            }
        } else if let Some((b, q)) = buildings.get(v.sim).filter(|(b, _)| b.owner == viewer) {
            out.trainers.push((v.id, b.kind.clone(), q.repeat));
        } else if let Some(b) = plain
            .get(v.sim)
            .filter(|b| b.owner == viewer && sites.get(v.sim).is_none())
        {
            if world
                .get_resource::<GameData>()
                .is_some_and(|d| d.buildings.get(&b.kind).is_some_and(|d| d.reseeds))
            {
                out.mills.push(v.id);
            }
        }
    }
    out
}

fn slot(
    row: usize,
    col: usize,
    action: Action,
    icon: &str,
    label: String,
    on: bool,
) -> Option<Slot> {
    Some(Slot {
        action,
        icon: icon.to_string(),
        key: KEYS[row][col],
        label,
        on,
        cost: None,
        available: true,
    })
}

/// A slot for something that costs `cost`, against the viewer's `stock`.
/// The icon of advancing into `age`: `kingdom_age`, `empire_age`, … (the HUD falls back to the
/// research icon for one it lacks).
pub fn age_icon(age: crate::data::Age) -> String {
    format!("{}_age", format!("{age:?}").to_lowercase())
}

/// The icon of upgrading a building where it stands.
pub const UPGRADE_ICON: &str = "upgrade";

fn priced(
    row: usize,
    col: usize,
    action: Action,
    icon: &str,
    label: String,
    cost: Cost,
    stock: &Stock,
) -> Option<Slot> {
    let available = stock.covers(&Stock::from_cost(cost));
    Some(Slot {
        action,
        icon: icon.to_string(),
        key: KEYS[row][col],
        label,
        on: false,
        cost: Some(cost),
        available,
    })
}

/// The grid for what the viewer has selected (villagers first, then soldiers, then buildings).
pub fn grid(world: &World) -> Grid {
    let t = |key: &str| lang::text(world, key);
    let t_with = |key: &str, args: &[(&str, &str)]| lang::text_with(world, key, args);
    let mut g: Grid = Default::default();
    let sel = selected(world);
    let Some(data) = world.get_resource::<GameData>() else {
        return g;
    };
    let stock = world
        .get_resource::<Viewer>()
        .and_then(|v| {
            world
                .get_resource::<Stocks>()
                .and_then(|s| s.0.get(&v.player).copied())
        })
        .unwrap_or_default();
    let me = world
        .get_resource::<Viewer>()
        .map_or(crate::sim::PlayerId(0), |v| v.player);
    // What the viewer pays for `id`, their nation's and technologies' discounts in it.
    let price = |id: &str| crate::sim::modifiers::price(world, me, id);
    // Whether the viewer may have `id` now: their age, their nation.
    let offered = |id: &str| crate::sim::nation::open_now(world, me, id);
    if !sel.workers.is_empty() {
        match world.get_resource::<BuildPage>().and_then(|p| p.0) {
            None => {
                g[0][0] = slot(
                    0,
                    0,
                    Action::Page(Some(BuildMenu::Economy)),
                    "build",
                    t("grid.economic"),
                    false,
                );
                g[0][1] = slot(
                    0,
                    1,
                    Action::Page(Some(BuildMenu::Military)),
                    "barracks",
                    t("grid.military"),
                    false,
                );
                // The empire age's buildings once the viewer may have one of them.
                let imperial = data.buildings.iter().any(|(id, b)| {
                    b.menu.is_some_and(|m| m.page == BuildMenu::Imperial) && offered(id)
                });
                if imperial {
                    g[0][2] = slot(
                        0,
                        2,
                        Action::Page(Some(BuildMenu::Imperial)),
                        "castle",
                        t("grid.imperial"),
                        false,
                    );
                }
                g[0][3] = slot(
                    0,
                    3,
                    Action::Page(Some(BuildMenu::Logistics)),
                    "stone_road",
                    t("grid.logistics"),
                    false,
                );
                g[1][0] = slot(1, 0, Action::Stop, "stop", t("grid.stop"), false);
            }
            Some(page) => {
                for (id, def) in &data.buildings {
                    let Some(MenuPlace { slot: at, .. }) = def.menu.filter(|m| m.page == page)
                    else {
                        continue;
                    };
                    // A later age's building is not offered until the player is in it, nor another
                    // nation's own.
                    if !offered(id) {
                        continue;
                    }
                    let (row, col) = (at as usize / 4, at as usize % 4);
                    let name = lang::name(world, Kind::Building, id, &def.name);
                    g[row][col] = priced(
                        row,
                        col,
                        Action::Place(id.clone()),
                        id,
                        name.clone(),
                        price(id),
                        &stock,
                    );
                    // One the viewer has as many of as they may: shown, dimmed, its limit said.
                    if let (Some(slot), Some(limit)) = (
                        g[row][col].as_mut(),
                        world
                            .get_resource::<Viewer>()
                            .and_then(|v| crate::sim::construction::at_limit(world, v.player, id)),
                    ) {
                        slot.available = false;
                        slot.label = t_with(
                            "grid.at_most",
                            &[("name", &name), ("limit", &limit.to_string())],
                        );
                    }
                }
                g[2][3] = slot(2, 3, Action::Page(None), "cancel", t("grid.back"), false);
            }
        }
    } else if !sel.soldiers.is_empty() {
        g[1][0] = slot(1, 0, Action::Stop, "stop", t("grid.stop"), false);
        for (col, stance) in STANCES.iter().enumerate() {
            let on = sel.soldiers.iter().all(|(_, s)| s == stance);
            let (icon, label) = stance_icon(*stance);
            g[2][col] = slot(2, col, Action::Stance(*stance), icon, t(label), on);
        }
    } else if !sel.carriers.is_empty() {
        g[0][0] = slot(
            0,
            0,
            Action::Line,
            "haul",
            t("grid.haul_line"),
            super::line::stage(world).is_some(),
        );
        g[1][0] = slot(1, 0, Action::Stop, "stop", t("grid.stop"), false);
    } else if let Some((_, kind)) = sel.packed.first() {
        let name = data.buildings.get(kind).map_or(kind.clone(), |b| {
            lang::name(world, Kind::Building, kind, &b.name)
        });
        g[0][0] = slot(
            0,
            0,
            Action::SetUp(kind.clone()),
            "build",
            t_with("grid.set_up", &[("name", &name)]),
            false,
        );
        g[1][0] = slot(1, 0, Action::Stop, "stop", t("grid.stop"), false);
    } else if let Some((_, kind, _)) = sel.trainers.first() {
        let trains = data
            .buildings
            .get(kind)
            .is_some_and(|b| !b.trains.is_empty());
        // Packing up, it trains nothing.
        let packing = sel.packable.iter().any(|(_, p)| *p);
        // Its units the viewer's age and nation allow, along the top row.
        let viewer_player = world.get_resource::<Viewer>().map(|v| v.player);
        // Along the viewer's upgrade lines: a barracks shows spearmen once militia are upgraded.
        let modifiers = world.get_resource::<crate::sim::Modifiers>();
        let mut units: Vec<String> = data
            .buildings
            .get(kind)
            .map(|b| {
                b.trains
                    .iter()
                    .map(|u| match (&modifiers, viewer_player) {
                        (Some(m), Some(p)) => m.converted(p, u),
                        _ => u.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        // Two lines ending in one unit (the Firearm Reform's riflemen) take one slot.
        let mut seen = std::collections::BTreeSet::new();
        units.retain(|u| seen.insert(u.clone()));
        let trainable = units
            .iter()
            .filter_map(|u| Some((u, data.unit(u)?)))
            .filter(|(u, _)| offered(u) && !packing);
        // Four along the top; a building that trains more (the Mongols' war camp) goes on in the
        // middle row round its repeat slot (F, H), then along the bottom (V, B).
        const TRAIN_SLOTS: [(usize, usize); 8] = [
            (0, 0),
            (0, 1),
            (0, 2),
            (0, 3),
            (1, 0),
            (1, 2),
            (2, 0),
            (2, 1),
        ];
        for ((unit, def), (row, col)) in trainable.zip(TRAIN_SLOTS) {
            let name = lang::name(world, Kind::Unit, unit, &def.name);
            g[row][col] = priced(
                row,
                col,
                Action::Train(unit.clone()),
                unit,
                name.clone(),
                price(unit),
                &stock,
            );
            // A super unit the viewer has as many of as they may: shown, dimmed, its limit said.
            if let (Some(slot), Some(limit)) = (
                g[row][col].as_mut(),
                crate::sim::production::at_limit(world, me, unit),
            ) {
                slot.available = false;
                slot.label = t_with(
                    "grid.at_most",
                    &[("name", &name), ("limit", &limit.to_string())],
                );
            }
        }
        if trains {
            let on = sel.trainers.iter().all(|(_, _, r)| *r);
            g[1][1] = slot(1, 1, Action::Repeat, "repeat", t("grid.repeat"), on);
        }
        // Its technologies the viewer may research now, in the bottom row, then the free slots of
        // the middle one (F H J).
        let viewer = world.get_resource::<Viewer>().map(|v| v.player);
        let open: Vec<(&String, &crate::data::TechDef)> = data
            .techs
            .iter()
            .filter(|(_, t)| viewer.is_some_and(|p| crate::sim::tech::available(world, p, kind, t)))
            .collect();
        // Advancing, at the town center: top right (U), while there is an age to go to.
        if let Some(def) = viewer
            .filter(|p| crate::sim::age::may_advance_here(world, *p, kind))
            .and_then(|p| crate::sim::age::next(&data, crate::sim::age::of(world, p)))
        {
            g[0][3] = priced(
                0,
                3,
                Action::Advance,
                &age_icon(def.age),
                t_with("grid.advance", &[("age", &lang::age(world, def.age))]),
                def.cost,
                &stock,
            );
        }
        // A market's barter, along the bottom row: buy food, buy wood, sell food, sell wood, at
        // the viewer's prices now.
        if data.buildings.get(kind).is_some_and(|b| b.trades) {
            use crate::data::Resource::{Food, Wood};
            let prices = world.get_resource::<crate::sim::Prices>();
            let rules = &data.rules.market;
            for (col, (resource, buy, icon)) in [
                (Food, true, "food"),
                (Wood, true, "wood"),
                (Food, false, "food"),
                (Wood, false, "wood"),
            ]
            .into_iter()
            .enumerate()
            {
                let gold = match (&prices, viewer_player) {
                    (Some(p), Some(v)) => p.gold(rules, v, resource),
                    _ => u64::from(rules.price),
                };
                let what = t(if resource == Food {
                    "stock.food"
                } else {
                    "stock.wood"
                });
                let label = t_with(
                    if buy { "grid.buy" } else { "grid.sell" },
                    &[
                        ("lot", &rules.lot.to_string()),
                        ("what", &what),
                        ("gold", &gold.to_string()),
                    ],
                );
                g[2][col] = slot(2, col, Action::Barter(resource, buy), icon, label, false);
            }
        }
        // Upgrading where it stands (a watch tower into an arrow tower), top right, once the
        // viewer's age allows what it becomes and no upgrade is under way.
        let upgrading = sel.trainers.first().and_then(|(b, _, _)| {
            let e = world.get_resource::<crate::sim::SimIndex>()?.entity(*b)?;
            Some(
                world
                    .query::<&ProductionQueue>()
                    .get(e)?
                    .items
                    .iter()
                    .any(|j| matches!(j, crate::sim::Job::Upgrade(_))),
            )
        });
        if let Some(to) = data
            .buildings
            .get(kind)
            .and_then(|b| b.upgrades_to.as_ref())
            .and_then(|t| data.buildings.get(t))
        {
            if offered(&to.id) && upgrading == Some(false) {
                g[0][3] = priced(
                    0,
                    3,
                    Action::Upgrade,
                    UPGRADE_ICON,
                    t_with(
                        "grid.upgrade",
                        &[("name", &lang::name(world, Kind::Building, &to.id, &to.name))],
                    ),
                    price(&to.id),
                    &stock,
                );
            }
        }
        // A shelter's way out, in the middle row's last slot (L), while anyone is inside.
        let inside: u32 = sel
            .trainers
            .iter()
            .filter_map(|(b, _, _)| world.get_resource::<crate::sim::SimIndex>()?.entity(*b))
            .filter_map(|e| crate::sim::garrison::filled(world, e))
            .map(|(n, _)| n)
            .sum();
        if inside > 0 {
            g[1][3] = slot(
                1,
                3,
                Action::Ungarrison,
                "ungarrison",
                t_with("grid.let_out", &[("n", &inside.to_string())]),
                false,
            );
        } else {
            g[1][3] = pack_slot(world, &sel);
        }
        if !trains {
            output_row(world, &mut g, &sel);
        }
        let free = [(2, 0), (2, 1), (2, 2), (2, 3), (1, 0), (1, 2), (1, 3)];
        let free: Vec<(usize, usize)> = free
            .into_iter()
            .filter(|&(r, c)| g[r][c].is_none())
            .collect();
        for ((id, def), (row, col)) in open.into_iter().zip(free) {
            g[row][col] = priced(
                row,
                col,
                Action::Research(id.clone()),
                id,
                lang::name(world, Kind::Tech, id, &def.name),
                price(id),
                &stock,
            );
        }
    } else if !sel.packable.is_empty() {
        g[1][3] = pack_slot(world, &sel);
    } else if !sel.factories.is_empty() {
        output_row(world, &mut g, &sel);
    } else if !sel.mills.is_empty() {
        if let Some(id) = data
            .buildings
            .iter()
            .find(|(_, d)| d.field.is_some())
            .map(|(id, _)| id)
        {
            let queued = world
                .get_resource::<Viewer>()
                .and_then(|v| world.get_resource::<Reseeds>().map(|r| r.of(v.player)))
                .unwrap_or(0);
            g[0][0] = priced(
                0,
                0,
                Action::Reseed,
                id,
                t_with("grid.reseed", &[("queued", &queued.to_string())]),
                price(id),
                &stock,
            );
        }
    }
    g
}

/// A factory's pick along the top row: food, wood, gold, lit for what every selected one makes.
fn output_row(world: &World, g: &mut Grid, sel: &Selected) {
    use crate::data::Resource::{Food, Gold, Wood};
    if sel.factories.is_empty() {
        return;
    }
    for (col, (resource, icon)) in [(Food, "food"), (Wood, "wood"), (Gold, "gold")]
        .into_iter()
        .enumerate()
    {
        let on = sel.factories.iter().all(|(_, r)| *r == resource);
        let what = lang::text(world, &format!("stock.{icon}"));
        g[0][col] = slot(
            0,
            col,
            Action::Output(resource),
            icon,
            lang::text_with(world, "grid.make", &[("what", &what)]),
            on,
        );
    }
}

/// Packing the selected buildings up (J), lit while they are at it.
fn pack_slot(world: &World, sel: &Selected) -> Option<Slot> {
    let (_, packing) = sel.packable.first()?;
    let label = lang::text(
        world,
        if *packing {
            "grid.packing"
        } else {
            "grid.pack"
        },
    );
    slot(1, 3, Action::Pack, "carry", label, *packing)
}

/// A stance's icon and the key of its name.
fn stance_icon(stance: Stance) -> (&'static str, &'static str) {
    match stance {
        Stance::Aggressive => ("stance_aggressive", "grid.stance.aggressive"),
        Stance::Defensive => ("stance_defensive", "grid.stance.defensive"),
        Stance::StandGround => ("stance_ground", "grid.stance.stand_ground"),
        Stance::Passive => ("stance_passive", "grid.stance.passive"),
    }
}

/// Does what a slot says, for the current selection. `shift` queues five units.
pub fn perform(world: &mut World, action: &Action, shift: bool) {
    let sel = selected(world);
    let kinds: Vec<CommandKind> = match action {
        Action::Place(building) => {
            if !sel.workers.is_empty() {
                start_placing(world, building);
            }
            world.insert_resource(BuildPage(None));
            Vec::new()
        }
        Action::Page(page) => {
            world.insert_resource(BuildPage(*page));
            Vec::new()
        }
        Action::Train(unit) => {
            let times = if shift { SHIFT_BATCH } else { 1 };
            let Some(data) = world.get_resource::<GameData>() else {
                return;
            };
            sel.trainers
                .iter()
                .filter(|(_, kind, _)| {
                    data.buildings
                        .get(kind)
                        .is_some_and(|b| b.trains.contains(unit))
                })
                .flat_map(|(b, _, _)| {
                    (0..times).map(move |_| CommandKind::Train {
                        building: *b,
                        unit: unit.clone(),
                    })
                })
                .collect()
        }
        Action::Research(tech) => {
            let Some(data) = world.get_resource::<GameData>() else {
                return;
            };
            let at = data.techs.get(tech).map(|t| t.building.clone());
            sel.trainers
                .iter()
                .find(|(_, kind, _)| Some(kind) == at.as_ref())
                .map(|(b, _, _)| CommandKind::Research {
                    building: *b,
                    tech: tech.clone(),
                })
                .into_iter()
                .collect()
        }
        Action::Barter(resource, buy) => sel
            .trainers
            .iter()
            .find(|(_, kind, _)| {
                world
                    .get_resource::<GameData>()
                    .is_some_and(|d| d.buildings.get(kind).is_some_and(|b| b.trades))
            })
            .map(|(b, _, _)| CommandKind::Barter {
                market: *b,
                resource: *resource,
                buy: *buy,
            })
            .into_iter()
            .collect(),
        Action::Output(resource) => sel
            .factories
            .iter()
            .map(|(b, _)| CommandKind::SetOutput {
                building: *b,
                resource: *resource,
            })
            .collect(),
        Action::Upgrade => sel
            .trainers
            .iter()
            .map(|(b, _, _)| CommandKind::Upgrade { building: *b })
            .collect(),
        Action::Ungarrison => sel
            .trainers
            .iter()
            .map(|(b, _, _)| CommandKind::Ungarrison { building: *b })
            .collect(),
        Action::Pack => sel
            .packable
            .iter()
            .filter(|(_, packing)| !packing)
            .map(|(b, _)| CommandKind::Pack { building: *b })
            .collect(),
        Action::SetUp(building) => {
            start_placing(world, building);
            Vec::new()
        }
        Action::Advance => sel
            .trainers
            .iter()
            .find(|(_, kind, _)| kind == "town_center")
            .map(|(b, _, _)| CommandKind::Advance { building: *b })
            .into_iter()
            .collect(),
        Action::Reseed => match sel.mills.first() {
            Some(&mill) => vec![CommandKind::Reseed {
                mill,
                count: if shift { SHIFT_BATCH as u32 } else { 1 },
            }],
            None => Vec::new(),
        },
        Action::Repeat => {
            let on = !sel.trainers.iter().all(|(_, _, r)| *r);
            sel.trainers
                .iter()
                .map(|(b, _, _)| CommandKind::Repeat { building: *b, on })
                .collect()
        }
        Action::Stance(stance) => {
            let units: Vec<SimId> = sel
                .soldiers
                .iter()
                .map(|(id, _)| *id)
                .chain(sel.workers.iter().copied())
                .collect();
            if units.is_empty() {
                Vec::new()
            } else {
                vec![CommandKind::SetStance {
                    units,
                    stance: *stance,
                }]
            }
        }
        Action::Stop => {
            if sel.units.is_empty() {
                Vec::new()
            } else {
                vec![CommandKind::Stop { units: sel.units }]
            }
        }
        Action::Line => {
            // Pressed again while picking: given up.
            if super::line::stage(world).is_some() {
                super::line::cancel(world);
            } else if !sel.carriers.is_empty() {
                super::line::start(world);
            }
            Vec::new()
        }
    };
    queue(world, kinds);
}

/// The grid's keys this frame: each one pressed does its slot's action.
pub fn keys(world: &mut World) {
    let (pressed, shift) = {
        let Some(input) = world.get_resource::<Input>() else {
            return;
        };
        let just = |name: &str| code_from_name(name).is_some_and(|k| input.is_key_just_pressed(k));
        let held = |name: &str| code_from_name(name).is_some_and(|k| input.is_key_pressed(k));
        let pressed: Vec<&'static str> =
            KEYS.iter().flatten().copied().filter(|k| just(k)).collect();
        (pressed, held("lshift") || held("rshift"))
    };
    // A page belongs to the villagers it was opened for: with none selected, back to the pages.
    if world
        .get_resource::<BuildPage>()
        .is_some_and(|p| p.0.is_some())
        && selected(world).workers.is_empty()
    {
        world.insert_resource(BuildPage(None));
    }
    if pressed.is_empty() {
        return;
    }
    let g = grid(world);
    for key in pressed {
        if let Some(slot) = g.iter().flatten().flatten().find(|s| s.key == key) {
            perform(world, &slot.action.clone(), shift);
        }
    }
}

/// `gizmo::rts` shows the ghost of `building` and reports where it is put down.
fn start_placing(world: &mut World, building: &str) {
    if world.get_resource::<Placing>().is_some() {
        return;
    }
    let placing = {
        let Some(data) = world.get_resource::<GameData>() else {
            return;
        };
        let Some(def) = data.buildings.get(building) else {
            return;
        };
        let Some((w, d)) = def.footprint else { return };
        let kind = data
            .buildings
            .keys()
            .position(|k| k == building)
            .expect("found above") as u32;
        if def.span.is_some() {
            // A bridge: dragged from one bank to the other, as wide as its footprint.
            let gizmo::rts::Footing::Across { longest } = def.footing() else {
                return;
            };
            Placing::span(kind, (w / CELL_SIZE).round() as u32, longest)
        } else if def.ground_speed.is_some() || def.rail {
            // A road or rails: along the shortest way round what is in it.
            Placing::route(kind)
        } else if def.line {
            Placing::line(kind)
        } else {
            Placing::new(
                kind,
                (
                    (w / CELL_SIZE).round() as u32,
                    (d / CELL_SIZE).round() as u32,
                ),
            )
            .on(def.footing())
        }
    };
    tracing::debug!(building, "placing");
    world.insert_resource(placing);
}

fn queue(world: &mut World, kinds: Vec<CommandKind>) {
    let Some(player) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return;
    };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let Some(mut queue) = world.get_resource_mut::<CommandQueue>() else {
        return;
    };
    for kind in kinds {
        tracing::debug!(step, player = player.0, ?kind, "player order");
        queue.push(Command { player, step, kind });
    }
}
