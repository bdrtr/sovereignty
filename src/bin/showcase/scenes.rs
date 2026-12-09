//! The showcase's scenes: what each puts on the map, the orders its sides are given, and the
//! camera's path over it. The numbers here are a film's — where things stand, where the camera
//! goes — not the game's balance, which is the data's as it is.

use gizmo::prelude::*;
use sovereignty::data::{Age, GameData};
use sovereignty::sim::settings::MatchSettings;
use sovereignty::sim::{
    Combat, Command, CommandKind, CommandQueue, MapChoice, MapNode, PlacedBuilding, PlacedUnit,
    PlayerId, Scenario, SimBuilding, SimClock, SimId, SimResource, SimUnit,
};

/// A scene of the showcase.
pub struct Scene {
    /// Its name on the command line, and its files'.
    pub name: &'static str,
    /// What it shows, for the usage.
    pub about: &'static str,
    /// Its match: the map, the sides, what stands on it.
    pub scenario: fn(&GameData) -> Result<Scenario, String>,
    /// What gives its sides their orders, called before every frame.
    pub direct: fn() -> Director,
    /// Match seconds played before the film starts, quickly and unfilmed.
    pub lead: f32,
    /// How fast the match plays while filmed, × real time.
    pub pace: f32,
    /// The camera's path; the last key's second is the film's length.
    pub keys: &'static [Key],
    /// The film seconds a still is taken at, in order.
    pub stills: &'static [f32],
    /// What the first player has selected in a take with the HUD, by kind; none: their army.
    pub chosen: &'static [&'static str],
    /// Where the player's camera is in a take with the HUD.
    pub hud: Hud,
}

/// The player's strategy camera in a take with the HUD: following the path's focus from its own
/// tilt, at a height of its range.
#[derive(Clone, Copy, Debug)]
pub struct Hud {
    /// How far south of the path's focus it looks, metres: the phone's panels cover the screen's
    /// lower half, so what is filmed is put higher (7 m: a quarter of the screen, from 30 m up,
    /// tilted 55°, 35° across; the farther up, the more).
    pub south: f32,
    /// Its height, metres, within the camera's range (`view::camera::MIN_HEIGHT` to `MAX_HEIGHT`).
    pub height: f32,
}

/// Gives a scene's orders, through the command queue, as the match plays.
pub type Director = Box<dyn FnMut(&mut World)>;

/// Where the camera is at a second of the film: looking at `focus`, world `(x, z)` on the
/// ground, from `height` metres up, `tilt` degrees below the horizon, turned `yaw` degrees from
/// north toward the west (90: looking west).
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub t: f32,
    pub focus: (f32, f32),
    pub height: f32,
    pub tilt: f32,
    pub yaw: f32,
}

const fn key(t: f32, focus: (f32, f32), height: f32, tilt: f32, yaw: f32) -> Key {
    Key {
        t,
        focus,
        height,
        tilt,
        yaw,
    }
}

impl Key {
    /// The camera at film second `t` along `keys`: a Catmull-Rom curve through them, so it flies
    /// on through each rather than stopping there.
    pub fn at(keys: &[Key], t: f32) -> Key {
        let Some(last) = keys.len().checked_sub(1) else {
            return key(t, (0.0, 0.0), 30.0, 55.0, 0.0);
        };
        let i = keys
            .iter()
            .rposition(|k| k.t <= t)
            .unwrap_or(0)
            .min(last.saturating_sub(1));
        let (p0, p1, p2, p3) = (
            keys[i.saturating_sub(1)],
            keys[i],
            keys[(i + 1).min(last)],
            keys[(i + 2).min(last)],
        );
        let u = if p2.t > p1.t {
            ((t - p1.t) / (p2.t - p1.t)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let curve = |a: f32, b: f32, c: f32, d: f32| {
            0.5 * (2.0 * b
                + (c - a) * u
                + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u
                + (3.0 * b - a - 3.0 * c + d) * u * u * u)
        };
        let each = |f: fn(&Key) -> f32| curve(f(&p0), f(&p1), f(&p2), f(&p3));
        key(
            t,
            (each(|k| k.focus.0), each(|k| k.focus.1)),
            each(|k| k.height),
            each(|k| k.tilt),
            each(|k| k.yaw),
        )
    }
}

const BATTLE_PATH: [Key; 5] = [
    key(0.0, (-24.0, 6.0), 11.0, 26.0, -55.0),
    key(6.0, (-12.0, 2.0), 18.0, 34.0, -25.0),
    key(12.0, (-2.0, 0.0), 30.0, 48.0, 0.0),
    key(19.0, (4.0, -2.0), 24.0, 42.0, 25.0),
    key(26.0, (6.0, 0.0), 15.0, 32.0, 50.0),
];

/// Over the two lines closing in the middle of the coast, to where the fight is decided (22 s, the
/// Ottomans down to two ships, which then make off north-east). Looking west, toward the shore:
/// the map's edge (x 80) is behind the camera, the nearest ground it sees some 13 m short of it.
const SHIPS_PATH: [Key; 5] = [
    key(0.0, (62.0, 34.0), 16.0, 30.0, 70.0),
    key(7.0, (62.0, 16.0), 24.0, 38.0, 80.0),
    key(13.0, (62.0, 2.0), 30.0, 46.0, 90.0),
    key(18.0, (63.0, -6.0), 26.0, 42.0, 90.0),
    key(22.0, (63.0, -12.0), 22.0, 38.0, 95.0),
];

const WALL_PATH: [Key; 5] = [
    key(0.0, (22.0, -6.0), 12.0, 28.0, -35.0),
    key(8.0, (27.0, -9.0), 20.0, 38.0, -20.0),
    key(15.0, (30.0, -13.0), 26.0, 46.0, 0.0),
    key(22.0, (33.0, -14.0), 18.0, 36.0, 25.0),
    key(28.0, (32.0, -15.0), 15.0, 32.0, 40.0),
];

/// It tracks the first locomotive (some 18 m/s with the age's technologies) from 1.5 s, sees the
/// two cross at about 5.8 s east of the middle, and rises over the whole line.
const RAILWAY_PATH: [Key; 7] = [
    key(0.0, (-50.0, 11.0), 8.0, 22.0, -20.0),
    key(1.5, (-47.0, 11.0), 8.5, 22.0, -15.0),
    key(3.0, (-26.0, 11.0), 10.0, 24.0, -5.0),
    key(4.5, (2.0, 11.0), 13.0, 27.0, 0.0),
    key(6.0, (24.0, 11.0), 17.0, 31.0, 0.0),
    key(9.0, (16.0, 10.0), 26.0, 40.0, 0.0),
    key(14.0, (0.0, 9.0), 34.0, 46.0, 0.0),
];

/// Low by the woodcutters, across the town center and the farms, and up over the whole village.
const VILLAGE_PATH: [Key; 5] = [
    key(0.0, (21.0, 4.0), 9.0, 26.0, -40.0),
    key(7.0, (11.0, 1.0), 15.0, 33.0, -18.0),
    key(13.0, (-3.0, 3.0), 22.0, 42.0, 8.0),
    key(19.0, (-12.0, 5.0), 19.0, 40.0, 32.0),
    key(25.0, (5.0, -6.0), 35.0, 50.0, 10.0),
];

/// Every scene, in the order `all` films them.
pub fn all() -> Vec<Scene> {
    vec![
        Scene {
            name: "battle",
            about: "two armies of a hundred and more meet on the steppe",
            scenario: battle,
            direct: || once(charge_all),
            lead: 0.0,
            pace: 1.0,
            keys: &BATTLE_PATH,
            stills: &[2.0, 11.0, 16.0, 23.0],
            chosen: &[],
            hud: Hud {
                south: 5.0,
                height: 30.0,
            },
        },
        Scene {
            name: "village",
            about: "a village at work: wood, gold, farms, a barracks going up",
            scenario: village,
            direct: || once(set_to_work),
            lead: 10.0,
            pace: 1.0,
            keys: &VILLAGE_PATH,
            stills: &[3.0, 10.0, 16.0, 24.5],
            chosen: &["villager"],
            hud: Hud {
                south: 5.0,
                height: 30.0,
            },
        },
        Scene {
            name: "ships",
            about: "two fleets close on the coast; the beaten go down",
            scenario: ships,
            direct: hunt,
            lead: 0.0,
            pace: 2.0,
            keys: &SHIPS_PATH,
            stills: &[3.0, 12.0, 17.0, 21.0],
            chosen: &["galleon", "galley", "fire_ship", "siege_ship"],
            hud: Hud {
                south: 8.0,
                height: 45.0,
            },
        },
        Scene {
            name: "wall",
            about: "cannon and rams bring down a stone wall",
            scenario: wall,
            direct: siege,
            lead: 18.0,
            pace: 2.0,
            keys: &WALL_PATH,
            stills: &[4.0, 11.0, 18.0, 25.0],
            chosen: &[],
            hud: Hud {
                south: 3.0,
                height: 30.0,
            },
        },
        Scene {
            name: "locomotive",
            about: "steam locomotives run the rails past the factories",
            scenario: railway,
            direct: shuttle,
            lead: 0.0,
            pace: 1.0,
            keys: &RAILWAY_PATH,
            stills: &[1.0, 3.2, 5.9, 13.5],
            chosen: &["steam_locomotive"],
            hud: Hud {
                south: 7.0,
                height: 30.0,
            },
        },
    ]
}

/// A director that gives `orders` once, before the first frame.
fn once(orders: fn(&mut World)) -> Director {
    let mut given = false;
    Box::new(move |world| {
        if !given {
            given = true;
            orders(world);
        }
    })
}

/// `player`'s order, due at the step the match is at.
fn order(world: &mut World, player: PlayerId, kind: CommandKind) {
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        queue.push(Command { player, step, kind });
    }
}

/// Something on the map: its id, kind and where it stands.
struct Thing {
    id: SimId,
    kind: String,
    at: Vec2,
}

fn units(world: &World, player: PlayerId) -> Vec<Thing> {
    let transforms = world.query::<&Transform>();
    world
        .query::<(Entity, &SimUnit)>()
        .iter()
        .filter(|(_, u)| u.owner == player)
        .filter_map(|(e, u)| {
            transforms.get(e).map(|t| Thing {
                id: u.id,
                kind: u.kind.clone(),
                at: Vec2::new(t.position.x, t.position.z),
            })
        })
        .collect()
}

fn buildings(world: &World, player: PlayerId) -> Vec<Thing> {
    let transforms = world.query::<&Transform>();
    world
        .query::<(Entity, &SimBuilding)>()
        .iter()
        .filter(|(_, b)| b.owner == player)
        .filter_map(|(e, b)| {
            transforms.get(e).map(|t| Thing {
                id: b.id,
                kind: b.kind.clone(),
                at: Vec2::new(t.position.x, t.position.z),
            })
        })
        .collect()
}

/// Those of `list` of one of `kinds`.
fn of<'a>(list: &'a [Thing], kinds: &[&str]) -> Vec<&'a Thing> {
    list.iter()
        .filter(|t| kinds.contains(&t.kind.as_str()))
        .collect()
}

/// Each of `attackers` (of `player`'s) sent at the one of `targets` nearest it.
fn attack_nearest(world: &mut World, player: PlayerId, attackers: &[&Thing], targets: &[&Thing]) {
    let mut by_target: Vec<(SimId, Vec<SimId>)> = Vec::new();
    for a in attackers {
        let Some(target) = targets.iter().min_by(|x, y| {
            x.at.distance_squared(a.at)
                .total_cmp(&y.at.distance_squared(a.at))
        }) else {
            return;
        };
        match by_target.iter_mut().find(|(t, _)| *t == target.id) {
            Some((_, units)) => units.push(a.id),
            None => by_target.push((target.id, vec![a.id])),
        }
    }
    for (target, units) in by_target {
        order(world, player, CommandKind::Attack { units, target });
    }
}

/// `columns` × `rows` of `kind` for `player`, the front row's middle at `at`, facing `facing`
/// (the rows behind it), `spacing` metres apart.
fn block(
    player: u8,
    kind: &str,
    at: (f32, f32),
    facing: Vec2,
    columns: u32,
    rows: u32,
    spacing: f32,
) -> Vec<PlacedUnit> {
    let side = Vec2::new(-facing.y, facing.x);
    (0..rows)
        .flat_map(|r| (0..columns).map(move |c| (r, c)))
        .map(|(r, c)| {
            let across = (c as f32 - (columns as f32 - 1.0) * 0.5) * spacing;
            let at = Vec2::new(at.0, at.1) + side * across - facing * (r as f32 * spacing * 1.2);
            PlacedUnit {
                player: PlayerId(player),
                kind: kind.into(),
                at,
            }
        })
        .collect()
}

/// The match's settings for a showcase: from `age` on, no scripted raids.
fn settings(data: &GameData, age: Age) -> MatchSettings {
    MatchSettings {
        start_age: age,
        raids: false,
        industrial: true,
        ..MatchSettings::of(data)
    }
}

fn made(data: &GameData, template: &str, seed: u64) -> Result<Scenario, String> {
    MapChoice::Made {
        template: template.into(),
        size: "1v1".into(),
        seed,
    }
    .scenario(data)
    .map_err(|e| e.to_string())
}

// The battle: the Ottomans from the west, Byzantium from the east, each with pike or sword in
// front, shot behind, horse on the wings and mangonels at the back.

fn battle(data: &GameData) -> Result<Scenario, String> {
    let mut scenario =
        made(data, "steppe", 4)?.with_nations(&["ottoman".into(), "byzantine".into()]);
    scenario.nodes.retain(|n| n.at.length() > 44.0);
    scenario.settings = Some(settings(data, Age::Empire));
    let (east, west) = (Vec2::X, -Vec2::X);
    scenario.units = [
        block(0, "pikeman", (-14.0, 0.0), east, 16, 3, 1.5),
        block(0, "janissary", (-21.0, 0.0), east, 16, 2, 1.5),
        block(0, "heavy_cavalry", (-16.0, 18.0), east, 6, 2, 2.0),
        block(0, "heavy_cavalry", (-16.0, -18.0), east, 6, 2, 2.0),
        block(0, "mangonel", (-28.0, 0.0), east, 4, 1, 5.0),
        block(1, "long_swordsman", (14.0, 0.0), west, 16, 3, 1.5),
        block(1, "crossbowman", (21.0, 0.0), west, 16, 2, 1.5),
        block(1, "cataphract", (16.0, 18.0), west, 6, 2, 2.0),
        block(1, "cataphract", (16.0, -18.0), west, 6, 2, 2.0),
        block(1, "mangonel", (28.0, 0.0), west, 4, 1, 5.0),
    ]
    .concat();
    Ok(housed(data, scenario))
}

/// `scenario` with houses for every player's placed army, and no map node where they stand.
fn housed(data: &GameData, mut scenario: Scenario) -> Scenario {
    for player in scenario
        .players
        .iter()
        .map(|p| p.player)
        .collect::<Vec<_>>()
    {
        let homes = homes(data, &scenario, player);
        scenario
            .nodes
            .retain(|n| homes.iter().all(|h| h.at.distance(n.at) > 5.0));
        scenario.buildings.extend(homes);
    }
    scenario
}

/// Houses enough for `player`'s placed army, on rings round their base beyond its start
/// resources, on its far side from the field and on the map: the strip's count reads as a
/// match's, not over its limit.
fn homes(data: &GameData, scenario: &Scenario, player: PlayerId) -> Vec<PlacedBuilding> {
    let Some(base) = scenario
        .players
        .iter()
        .find(|p| p.player == player)
        .map(|p| p.base)
    else {
        return Vec::new();
    };
    let pop = |kind: &str| data.units.get(kind).map_or(0, |u| u.pop);
    let army: u32 = scenario
        .units
        .iter()
        .filter(|u| u.player == player)
        .map(|u| pop(&u.kind))
        .sum::<u32>()
        + data.rules.start_units.iter().map(|k| pop(k)).sum::<u32>();
    let housed: u32 = data
        .rules
        .start_buildings
        .iter()
        .filter_map(|k| data.buildings.get(k))
        .map(|b| b.pop)
        .sum();
    let Some(house) = data.buildings.get("house").filter(|h| h.pop > 0) else {
        return Vec::new();
    };
    let count = army
        .min(data.rules.pop_cap)
        .saturating_sub(housed)
        .div_ceil(house.pop) as usize;
    // 4 m houses 6 m apart, on even metres (a 4 m footprint's centre is a cell corner).
    let even = |v: Vec2| Vec2::new((v.x / 2.0).round() * 2.0, (v.y / 2.0).round() * 2.0);
    let edge = scenario.map.size / 2.0 - 4.0;
    let mut at: Vec<Vec2> = Vec::new();
    for ring in 0..4 {
        let radius = 26.0 + 6.0 * ring as f32;
        let steps = (std::f32::consts::TAU * radius / 6.0) as usize;
        for step in 0..steps {
            let p = even(
                base + Vec2::from_angle(std::f32::consts::TAU * step as f32 / steps as f32)
                    * radius,
            );
            let free = at.iter().all(|q| q.distance(p) >= 6.0);
            if p.x.abs() <= edge
                && p.y.abs() <= edge
                && p.length() >= base.length()
                && free
                && at.len() < count
            {
                at.push(p);
            }
        }
    }
    at.into_iter()
        .map(|at| PlacedBuilding {
            player,
            kind: "house".into(),
            at,
        })
        .collect()
}

/// Foot at the nearest foot, horse round the flank at the shooters, the rest at whatever is
/// nearest.
fn charge_all(world: &mut World) {
    const FOOT: [&str; 2] = ["pikeman", "long_swordsman"];
    const HORSE: [&str; 2] = ["heavy_cavalry", "cataphract"];
    const SHOT: [&str; 2] = ["janissary", "crossbowman"];
    for (me, them) in [(PlayerId(0), PlayerId(1)), (PlayerId(1), PlayerId(0))] {
        let (mine, theirs) = (units(world, me), units(world, them));
        let fighting: Vec<&str> = FOOT
            .iter()
            .chain(&HORSE)
            .chain(&SHOT)
            .copied()
            .chain(["mangonel"])
            .collect();
        attack_nearest(world, me, &of(&mine, &FOOT), &of(&theirs, &FOOT));
        attack_nearest(world, me, &of(&mine, &HORSE), &of(&theirs, &SHOT));
        let rest: Vec<&str> = SHOT.iter().copied().chain(["mangonel"]).collect();
        attack_nearest(world, me, &of(&mine, &rest), &of(&theirs, &fighting));
    }
}

// The village: a town in the middle of the steppe in the Kingdom age, its own wood and gold
// beside it: woodcutters by the lumber camp to the east, miners at the gold to the north,
// farmers in the fields round the mill to the west, builders putting up a barracks in front.

/// Where the village's town center stands; the rest is placed from it.
const VILLAGE: Vec2 = Vec2::new(1.0, 1.0);

/// The village's villagers at work on its resources.
const VILLAGERS: usize = 18;

/// Where two builders, standing by it, put up a barracks, from the town center: behind the village
/// to the north-east, out of the camera's way, a third built when the film starts (50 s of work,
/// some 30 s for two) and finished as it ends.
const NEW_BARRACKS: Vec2 = Vec2::new(19.0, -19.0);

/// How many build it.
const BUILDERS: usize = 2;

fn village(data: &GameData) -> Result<Scenario, String> {
    let mut scenario =
        made(data, "steppe", 4)?.with_nations(&["byzantine".into(), "ottoman".into()]);
    scenario.nodes.retain(|n| n.at.length() > 44.0);
    scenario.settings = Some(settings(data, Age::Kingdom));
    // (from the town center on odd metres: a footprint of an odd number of cells is centred on
    // odd metres, a cell's centre, as a node is; one of an even number on even, a cell's corner)
    let at = |x: f32, z: f32| VILLAGE + Vec2::new(x, z);
    let mine = |kind: &str, x: f32, z: f32| PlacedBuilding {
        player: PlayerId(0),
        kind: kind.into(),
        at: at(x, z),
    };
    scenario.buildings.extend([
        mine("town_center", 0.0, 0.0),
        mine("lumber_camp", 16.0, 2.0),
        mine("mining_camp", 8.0, -16.0),
        mine("mill", -14.0, 2.0),
        mine("farm", -20.0, -4.0),
        mine("farm", -20.0, 2.0),
        mine("farm", -20.0, 8.0),
        mine("farm", -14.0, 8.0),
        mine("farm", -8.0, 8.0),
        mine("market", -15.0, -15.0),
        mine("blacksmith", -4.0, -15.0),
        mine("house", -21.0, -11.0),
        mine("house", 13.0, -13.0),
        mine("house", 17.0, -9.0),
    ]);
    // A grove east of the lumber camp, ragged at its edge; the gold north of the mining camp.
    for x in 0..6 {
        for z in 0..12 {
            let ragged = (x * 7 + z * 13) % 5 == 0 || x == 0 && z % 3 != 1;
            if !ragged {
                scenario.nodes.push(MapNode {
                    kind: "tree".into(),
                    at: at(22.0 + 2.0 * x as f32, -10.0 + 2.0 * z as f32),
                    amount: None,
                });
            }
        }
    }
    scenario
        .nodes
        .extend([at(4.0, -24.0), at(10.0, -24.0)].map(|at| MapNode {
            kind: "gold_mine".into(),
            at,
            amount: None,
        }));
    // Its people in two rows before the town center, its builders by their site.
    let villager = |at: Vec2| PlacedUnit {
        player: PlayerId(0),
        kind: "villager".into(),
        at,
    };
    scenario.units = (0..VILLAGERS)
        .map(|i| villager(at(-8.0 + 2.0 * (i % 9) as f32, 7.0 + 2.0 * (i / 9) as f32)))
        .collect();
    scenario.units.extend(
        (0..BUILDERS).map(|i| villager(VILLAGE + NEW_BARRACKS + Vec2::new(-6.0, -2.0 * i as f32))),
    );
    Ok(housed(data, scenario))
}

/// The village's people to work: those by the barracks' site to put it up, the rest most to the
/// wood, some to the gold, one to each field.
fn set_to_work(world: &mut World) {
    let me = PlayerId(0);
    let site = VILLAGE + NEW_BARRACKS;
    let mut villagers: Vec<Thing> = units(world, me)
        .into_iter()
        .filter(|u| u.kind == "villager" && u.at.distance(VILLAGE) < 32.0)
        .collect();
    villagers.sort_by(|a, b| {
        a.at.distance_squared(site)
            .total_cmp(&b.at.distance_squared(site))
    });
    let builders: Vec<SimId> = villagers
        .drain(..BUILDERS.min(villagers.len()))
        .map(|v| v.id)
        .collect();
    order(
        world,
        me,
        CommandKind::Build {
            units: builders,
            building: "barracks".into(),
            at: site,
        },
    );
    let nodes: Vec<Thing> = {
        let transforms = world.query::<&Transform>();
        world
            .query::<(Entity, &SimResource)>()
            .iter()
            .filter_map(|(e, r)| {
                transforms.get(e).map(|t| Thing {
                    id: r.id,
                    kind: r.kind.clone(),
                    at: Vec2::new(t.position.x, t.position.z),
                })
            })
            .filter(|n| n.at.distance(VILLAGE) < 30.0)
            .collect()
    };
    let (fields, trees, gold) = (
        of(&nodes, &["farm_field"]),
        of(&nodes, &["tree"]),
        of(&nodes, &["gold_mine"]),
    );
    let people = villagers.iter();
    // One to a field, and the trees nearest the camp shared out among eight.
    let mut jobs: Vec<SimId> = fields.iter().map(|f| f.id).collect();
    let camp = VILLAGE + Vec2::new(16.0, 2.0);
    let mut near: Vec<&&Thing> = trees.iter().collect();
    near.sort_by(|a, b| {
        a.at.distance_squared(camp)
            .total_cmp(&b.at.distance_squared(camp))
    });
    jobs.extend(near.iter().take(8).map(|t| t.id));
    jobs.extend(gold.iter().cycle().take(5).map(|g| g.id));
    for (v, node) in people.zip(jobs) {
        order(
            world,
            me,
            CommandKind::Gather {
                units: vec![v.id],
                node,
            },
        );
    }
}

// The ships: two fleets, Byzantium's twelve and the Ottomans' ten, along the coast's deep water,
// south and north.

fn ships(data: &GameData) -> Result<Scenario, String> {
    // (the first player's, Byzantium's fire ships burn the hotter: theirs is the fleet that wins)
    let mut scenario = Scenario::coast_duel().with_nations(&["byzantine".into(), "ottoman".into()]);
    scenario.settings = Some(settings(data, Age::Sovereignty));
    let columns: [(f32, [&str; 5]); 2] = [
        (
            58.0,
            ["galleon", "galley", "galleon", "fire_ship", "siege_ship"],
        ),
        (
            68.0,
            ["galley", "galleon", "fire_ship", "siege_ship", "galley"],
        ),
    ];
    for (player, north) in [(0u8, 1.0f32), (1, -1.0)] {
        for (x, kinds) in &columns {
            for (row, kind) in kinds.iter().enumerate() {
                let z = north * (34.0 + row as f32 * 8.0);
                scenario.units.push(PlacedUnit {
                    player: PlayerId(player),
                    kind: (*kind).into(),
                    at: Vec2::new(*x, z),
                });
            }
        }
    }
    // Byzantium's two more galleons, between its columns: the fight is decided before the film
    // ends, the Ottoman fleet gone under.
    scenario.units.extend([38.0, 46.0].map(|z| PlacedUnit {
        player: PlayerId(0),
        kind: "galleon".into(),
        at: Vec2::new(63.0, z),
    }));
    Ok(housed(data, scenario))
}

/// How often ships standing idle are sent at the nearest enemy, simulation steps (2 s).
const HUNT_EVERY: u64 = 40;

/// How far an idle ship goes for an enemy, metres: the fight's own, not one fleeing up the coast
/// out of the camera's sight.
const HUNT_REACH: f32 = 30.0;

/// Every ship at the nearest enemy ship at the start, and again whenever one stands idle — its
/// target gone under, no other in its sight (a galleon sees 10 m) — at one within
/// [`HUNT_REACH`]: the fleets fight it out where the camera looks.
fn hunt() -> Director {
    let mut last: Option<u64> = None;
    Box::new(move |world| {
        let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
        if last.is_some_and(|l| step < l + HUNT_EVERY) {
            return;
        }
        let first = last.is_none();
        last = Some(step);
        let idle: Vec<SimId> = world
            .query::<(&SimUnit, &Combat)>()
            .iter()
            .filter(|(_, c)| c.target.is_none())
            .map(|(u, _)| u.id)
            .collect();
        for (me, them) in [(PlayerId(0), PlayerId(1)), (PlayerId(1), PlayerId(0))] {
            let (mine, theirs) = (units(world, me), units(world, them));
            let afloat = |t: &&Thing| t.at.x > 50.0;
            let theirs: Vec<&Thing> = theirs.iter().filter(afloat).collect();
            if first {
                attack_nearest(
                    world,
                    me,
                    &mine.iter().filter(afloat).collect::<Vec<_>>(),
                    &theirs,
                );
                continue;
            }
            for ship in mine.iter().filter(afloat).filter(|t| idle.contains(&t.id)) {
                let near: Vec<&Thing> = theirs
                    .iter()
                    .copied()
                    .filter(|t| t.at.distance(ship.at) <= HUNT_REACH)
                    .collect();
                attack_nearest(world, me, &[ship], &near);
            }
        }
    })
}

// The wall: Byzantium's stone wall across the open ground east of the middle, a gate in it,
// towers at its ends and quarters, a castle behind; the Ottomans' cannon and rams before it.

/// Where the wall runs, z, and its west end, x: 24 pieces east from there.
const WALL_Z: f32 = -13.0;
const WALL_WEST: f32 = 7.0;

fn wall(data: &GameData) -> Result<Scenario, String> {
    let mut scenario = Scenario::test_duel().with_nations(&["ottoman".into(), "byzantine".into()]);
    scenario.settings = Some(settings(data, Age::Sovereignty));
    let piece = |kind: &str, x: f32, z: f32| PlacedBuilding {
        player: PlayerId(1),
        kind: kind.into(),
        at: Vec2::new(x, z),
    };
    for i in 0..24 {
        let kind = match i {
            11 | 12 => "stone_gate",
            0 | 6 | 17 | 23 => "stone_tower",
            _ => "stone_wall",
        };
        scenario
            .buildings
            .push(piece(kind, WALL_WEST + 2.0 * i as f32, WALL_Z));
    }
    scenario.buildings.push(piece("castle", 22.0, -27.0));
    let middle = WALL_WEST + 23.0;
    let south = Vec2::Y;
    scenario.units = [
        block(0, "cannon", (middle, 4.0), -south, 12, 1, 2.6),
        block(0, "shahi_cannon", (middle, 8.0), -south, 2, 1, 32.0),
        block(0, "ram", (middle, -6.0), -south, 4, 1, 2.5),
        block(1, "crossbowman", (middle, -17.0), south, 10, 1, 2.0),
    ]
    .concat();
    Ok(housed(data, scenario))
}

/// The cannon split at the gate, each half at the piece of wall standing nearest the gate on its
/// side, and on to the next when it falls; the great guns at the pieces beyond, the rams at the
/// gate.
fn siege() -> Director {
    let mut given = false;
    // Each half's cannon, its side (−1 west, 1 east) and its piece.
    let mut halves: Vec<(Vec<SimId>, f32, Option<SimId>)> = Vec::new();
    let middle = WALL_WEST + 23.0;
    Box::new(move |world| {
        let walls = buildings(world, PlayerId(1));
        if !given {
            given = true;
            let mine = units(world, PlayerId(0));
            let beyond: Vec<&Thing> = walls
                .iter()
                .filter(|t| t.kind == "stone_wall" && ((t.at.x - middle).abs() - 5.0).abs() < 0.5)
                .collect();
            attack_nearest(world, PlayerId(0), &of(&mine, &["shahi_cannon"]), &beyond);
            attack_nearest(
                world,
                PlayerId(0),
                &of(&mine, &["ram"]),
                &of(&walls, &["stone_gate"]),
            );
            let cannon = of(&mine, &["cannon"]);
            for side in [-1.0, 1.0] {
                halves.push((
                    cannon
                        .iter()
                        .filter(|c| (c.at.x - middle) * side > 0.0)
                        .map(|c| c.id)
                        .collect(),
                    side,
                    None,
                ));
            }
        }
        for (cannon, side, piece) in &mut halves {
            if piece.is_some_and(|p| walls.iter().any(|w| w.id == p)) {
                continue;
            }
            let standing = walls.iter().filter(|w| {
                matches!(w.kind.as_str(), "stone_wall" | "stone_tower")
                    && (w.at.y - WALL_Z).abs() < 1.5
                    && (w.at.x - middle) * *side > 0.0
            });
            let Some(next) =
                standing.min_by(|a, b| (a.at.x - middle).abs().total_cmp(&(b.at.x - middle).abs()))
            else {
                continue;
            };
            *piece = Some(next.id);
            order(
                world,
                PlayerId(0),
                CommandKind::Attack {
                    units: cannon.clone(),
                    target: next.id,
                },
            );
        }
    })
}

// The railway: two lines along the steppe between two stations, the factories beside them, a
// locomotive on each running from end to end.

/// The lines' ends, x, and where each runs, z.
const LINE_ENDS: (f32, f32) = (-51.0, 51.0);
const LINES: [f32; 2] = [13.0, 17.0];

fn railway(data: &GameData) -> Result<Scenario, String> {
    // Seed 5: no region's flag point within 13 m of the lines.
    let mut scenario = made(data, "steppe", 5)?.with_nations(&["ottoman".into(), "england".into()]);
    scenario.nodes.retain(|n| !(-12.0..36.0).contains(&n.at.y));
    scenario.settings = Some(settings(data, Age::Industrial));
    let mine = |kind: &str, x: f32, z: f32| PlacedBuilding {
        player: PlayerId(0),
        kind: kind.into(),
        at: Vec2::new(x, z),
    };
    for z in LINES {
        let pieces = ((LINE_ENDS.1 - LINE_ENDS.0) / 2.0) as i32;
        scenario
            .buildings
            .extend((0..=pieces).map(|i| mine("wagon_rail", LINE_ENDS.0 + 2.0 * i as f32, z)));
    }
    scenario.buildings.extend([
        mine("station", LINE_ENDS.0 - 4.0, 15.0),
        mine("station", LINE_ENDS.1 + 4.0, 15.0),
        // North of the lines, behind them as the camera looks: the houses, the works, the telegraph.
        mine("house", -42.0, 6.0),
        mine("house", -36.0, 6.0),
        mine("house", -30.0, 5.0),
        mine("factory", -16.0, 2.0),
        mine("telegraph_tower", -5.0, 7.0),
        mine("factory", 12.0, 2.0),
        mine("foundry", 30.0, 3.0),
    ]);
    scenario.units = vec![
        PlacedUnit {
            player: PlayerId(0),
            kind: "steam_locomotive".into(),
            at: Vec2::new(LINE_ENDS.0, LINES[0]),
        },
        PlacedUnit {
            player: PlayerId(0),
            kind: "steam_locomotive".into(),
            at: Vec2::new(LINE_ENDS.1, LINES[1]),
        },
    ];
    Ok(housed(data, scenario))
}

/// When each locomotive first leaves, simulation steps: the one at the west end at 1.5 s, the
/// one at the east at 4.5 s, so they cross east of the middle with the camera there.
const DEPARTURES: (u64, u64) = (30, 90);

/// Sends each locomotive come to one end of its line to the other, the first time at its
/// [`DEPARTURES`].
fn shuttle() -> Director {
    let mut bound: Vec<(SimId, f32)> = Vec::new();
    Box::new(move |world| {
        let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
        let engines: Vec<Thing> = units(world, PlayerId(0))
            .into_iter()
            .filter(|t| t.kind == "steam_locomotive")
            .collect();
        for engine in engines {
            let going = bound
                .iter()
                .find(|(id, _)| *id == engine.id)
                .map(|&(_, x)| x);
            let west = engine.at.x < 0.0;
            if going.is_some_and(|x| (engine.at.x - x).abs() > 1.5)
                || going.is_none() && step < if west { DEPARTURES.0 } else { DEPARTURES.1 }
            {
                continue;
            }
            let to = if west { LINE_ENDS.1 } else { LINE_ENDS.0 };
            bound.retain(|(id, _)| *id != engine.id);
            bound.push((engine.id, to));
            order(
                world,
                PlayerId(0),
                CommandKind::Move {
                    units: vec![engine.id],
                    to: Vec2::new(to, engine.at.y),
                },
            );
        }
    })
}
