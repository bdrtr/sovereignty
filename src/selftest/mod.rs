//! `sovereignty --test`: plays without a window or GPU and exits non-zero on what it checks — or
//! when anything, engine or game, logged an error during the run.
//!
//! 1. **An empty match.** The test duel runs 60 s with no orders through the same frame the window
//!    runs: exactly 1200 steps, every unit alive, standing where it started, and drawn.
//! 2. **Determinism.** A scripted list of orders is played twice in fresh worlds; the two runs
//!    must end in the same state hash, and the ordered units must have walked to their target.
//! 3. **The player's hand.** The mouse drags a box over the player's company and right-clicks the
//!    ground: exactly the player's units are selected, the click becomes a `Move` command through
//!    the queue, and the company walks.
//! 4. **Balance while playing.** In a copy of `data/`, the villager's speed is raised while a
//!    match runs: the units take it without a restart; a broken file is refused and the speed stays.
//! 5. **Economy.** In a copy of `data/` where a berry bush holds 8 food, two villagers gather
//!    berries and two wood: both stocks grow, emptied bushes vanish, and the berry gatherers move
//!    on to the next bush by themselves instead of going idle — until none is left in their
//!    owner's regions: then they stand idle, and do not walk to the rival's.
//! 6. **Construction.** The mouse selects the company, R starts a house and a click puts it down on
//!    open ground: its wood is paid, the foundation stands at the match rules' share of its hit
//!    points, the four villagers walk over and raise it, and once it stands it gives its room and
//!    they go back to work. Stopped, `.` picks them one by one.
//! 7. **Production.** In a copy of `data/` with 1000 food to start: a click selects the town center,
//!    a right click on a berry bush sets its rally point, Shift+R queues five villagers (a sixth is
//!    refused: the queue is full) and pays for them; they come out and gather the bush. With the
//!    population at its cap, one more is trained and waits at the door.
//! 8. **Combat.** In a copy of `data/` where the first player starts with six militia and a wave of
//!    four light cavalry and two archers comes at second 1: the spearmen's bonus against cavalry
//!    wins it — the wave dies, some militia live, arrows fly — and two runs end in the same state.
//! 9. **A 10-minute match.** A scripted first player ([`autopilot`]) plays the real data against the
//!    three attack waves (minutes 3, 6, 9): it must still stand at the end, with eight villagers or
//!    more, a house and a barracks, and the first two waves beaten. The result is printed.
//! 10. **A 15-minute economy.** A scripted economy ([`economist`]) plays the real data with no
//!     raids or rival, straight through the simulation: it must reach the empire age within 15 minutes. When
//!     it reached each age, and what it had, is printed.
//! 11. **The match settings.** The window's first screen, headless, on the test duel: the mouse
//!     turns the player to the Mongols and the opponent to England, the target to 9,000 and the
//!     population cap to 200, and presses Start; the panel goes, and the match starts and runs with
//!     those nations and those rules.
//!
//! Then the coast and river maps, the rail line ([`coast`], [`river`], [`rails`]), a flag point
//! taken and lost by orders ([`regions`]), a computer opponent playing ten minutes through the
//! game's frame ([`computer`]), a match against it kept as a replay and watched again at ×4
//! (`replay`), an attack off the screen told and pointed to by the HUD, in Turkish (`attack`), and
//! the settings menu used: the language, a volume, the graphics, the camera (`settings`), a match
//! paused and gone on with — by Space, by its button, under the settings menu — an order given
//! while paused carried out after (`pause`), and the main menu, a match given up, its statistics and the way back to the menu for a second match
//! (`main_menu`), and the tutorial played from the menu to its end by a learner that does only
//! what each step asks (`tutorial`).
//! Every other check plays against an opponent no one plays: they are of the simulation itself.
//! Last, every word asked for on the way must have been in the tables.

mod attack;
mod autopilot;
mod coast;
mod computer;
mod economist;
mod main_menu;
mod pause;
mod rails;
mod regions;
mod replay;
mod river;
mod settings;
mod touch;
mod tutorial;

use std::path::{Path, PathBuf};

use gizmo::ai::NavAgent;
use gizmo::core::input::{code_from_name, mouse};
use gizmo::prelude::*;
use gizmo::rts::Selection;
use gizmo::simple::HeadlessFrames;
use gizmo::ui::UiPlugin;

use crate::app;
use crate::sim::{self, Command, CommandKind, CommandQueue, PlayerId, Scenario, SimId, SimIndex};
use crate::view::{SimView, ViewIndex, Viewer};

/// Frames are a 60th of a second, as in a window at 60 Hz.
const FRAME_DT: f32 = 1.0 / 60.0;
const EMPTY_MATCH_S: f32 = 60.0;

pub fn run() -> bool {
    let dir = crate::data::default_dir();
    if let Err(e) = app::load_data_from(&dir) {
        tracing::error!("{e}");
        return false;
    }
    let empty = empty_match(&dir);
    let deterministic = determinism(&dir);
    let hand = player_control(&dir);
    let fingers = touch::touch(&dir);
    let balance = balance_reload(&dir);
    let economy = economy(&dir);
    let construction = construction(&dir);
    let production = production(&dir);
    let combat = combat(&dir);
    let ten_minutes = ten_minutes(&dir);
    let fifteen = economy_match(&dir);
    let settings = match_settings(&dir) && nation_sheet_on_a_phone(&dir);
    let coast = coast::coast(&dir);
    let river = river::river(&dir);
    let rail = rails::rails(&dir);
    let regions = regions::regions(&dir);
    let opponent = computer::computer(&dir);
    let replayed = replay::replay(&dir);
    let alerted = attack::attack(&dir);
    let menu = settings::settings(&dir);
    let paused = pause::pause(&dir);
    let main = main_menu::main_menu(&dir);
    let taught = tutorial::tutorial(&dir);
    let worded = words();
    let passed = empty
        && deterministic
        && hand
        && fingers
        && balance
        && economy
        && construction
        && production
        && combat
        && ten_minutes
        && fifteen
        && settings
        && coast
        && river
        && rail
        && regions
        && opponent
        && replayed
        && alerted
        && menu
        && paused
        && main
        && taught
        && worded;
    println!(
        "sovereignty --test: empty match {}, determinism {}, player control {}, touch controls {}, balance reload {}, economy {}, construction {}, production {}, combat {}, 10-minute match {}, 15-minute economy {}, match settings {}, coast map {}, river map {}, rail line {}, regions {}, computer opponent {}, replay {}, attack alert {}, settings menu {}, pause {}, main menu {}, tutorial {}, words {} → {}",
        verdict(empty),
        verdict(deterministic),
        verdict(hand),
        verdict(fingers),
        verdict(balance),
        verdict(economy),
        verdict(construction),
        verdict(production),
        verdict(combat),
        verdict(ten_minutes),
        verdict(fifteen),
        verdict(settings),
        verdict(coast),
        verdict(river),
        verdict(rail),
        verdict(regions),
        verdict(opponent),
        verdict(replayed),
        verdict(alerted),
        verdict(menu),
        verdict(paused),
        verdict(main),
        verdict(taught),
        verdict(worded),
        verdict(passed)
    );
    passed
}

/// Every word the checks above asked for, in English, is in the tables.
fn words() -> bool {
    let missing = crate::lang::missing(&World::new());
    if !missing.is_empty() {
        tracing::error!(?missing, "words no table has were asked for");
    }
    missing.is_empty()
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "ok"
    } else {
        "FAILED"
    }
}

/// A started test duel in a headless runner, its data loaded (and watched) from `dir`, the opponent
/// played by no one: these checks are of the simulation itself.
fn headless_match(dir: &Path) -> Option<HeadlessFrames> {
    let files = match app::load_data_from(dir) {
        Ok(files) => files,
        Err(e) => {
            tracing::error!("{e}");
            return None;
        }
    };
    let mut world = World::new();
    world.insert_resource(WindowInfo {
        width: 1280.0,
        height: 720.0,
    });
    if let Err(e) = app::start_match_against(
        &mut world,
        files,
        &Scenario::test_duel(),
        app::Opponents::Nobody,
    ) {
        tracing::error!("{e}");
        return None;
    }
    Some(HeadlessFrames::new(world).add_plugin(UiPlugin))
}

/// Every unit's position, in id order.
fn positions(world: &World) -> Vec<(SimId, Vec3)> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let units = world.query::<(&sim::SimUnit, &Transform)>();
    index
        .iter()
        .filter_map(|(id, e)| units.get(e).map(|(_, t)| (id, t.position)))
        .collect()
}

fn empty_match(dir: &Path) -> bool {
    let Some(mut run) = headless_match(dir) else {
        return false;
    };
    let start = positions(&run.world);
    let frames = (EMPTY_MATCH_S / FRAME_DT).round() as u32;
    for _ in 0..frames {
        run.frame(FRAME_DT, app::frame);
    }
    let world = &run.world;
    let steps = world.get_resource::<sim::SimClock>().map_or(0, |c| c.step);
    let expected_steps = (EMPTY_MATCH_S * sim::HZ as f32).round() as u64;
    let end = positions(world);
    let views = world.get_resource::<ViewIndex>().map_or(0, |v| v.len());
    let objects = world.get_resource::<SimIndex>().map_or(0, |i| i.len());
    let drift = start
        .iter()
        .zip(&end)
        .map(|((_, a), (_, b))| a.distance(*b))
        .fold(0.0f32, f32::max);

    let mut ok = true;
    // Steps land within one of the expected count: the frame time is not a multiple of the step.
    if steps.abs_diff(expected_steps) > 1 {
        tracing::error!(steps, expected_steps, "the fixed step did not keep time");
        ok = false;
    }
    if end.len() != start.len() || start.is_empty() {
        tracing::error!(
            start = start.len(),
            end = end.len(),
            "units appeared or vanished without orders"
        );
        ok = false;
    }
    if drift > 1e-4 {
        tracing::error!(drift, "units moved without orders");
        ok = false;
    }
    if views != objects {
        tracing::error!(views, objects, "not every simulation object is drawn");
        ok = false;
    }
    tracing::info!(steps, units = end.len(), views, drift, "empty match");
    ok
}

/// The orders both determinism runs play: player 0's first three units walk to the map's centre at
/// step 20 and its fourth gathers wood, player 1's whole line-up walks elsewhere at step 40, player 0
/// stops one of its walkers at step 200, and player 1's villagers build a house there at step 300;
/// player 1's town center trains villagers in repeat mode from step 10.
fn scripted_orders(world: &World) -> Vec<Command> {
    let index = world.get_resource::<SimIndex>().expect("match started");
    let units = world.query::<&sim::SimUnit>();
    let of = |player: u8| -> Vec<SimId> {
        index
            .iter()
            .filter(|&(_, e)| units.get(e).is_some_and(|u| u.owner == PlayerId(player)))
            .map(|(id, _)| id)
            .collect()
    };
    let (p0, p1) = (of(0), of(1));
    let home = positions(world).first().map_or(Vec3::ZERO, |(_, p)| *p);
    let tree = nearest_node(world, "tree", home).expect("a forest by every base");
    let buildings = world.query::<&sim::SimBuilding>();
    let tc1 = index
        .iter()
        .find(|&(_, e)| {
            buildings
                .get(e)
                .is_some_and(|b| b.owner == PlayerId(1) && b.kind == "town_center")
        })
        .map(|(id, _)| id)
        .expect("every base has a town center");
    vec![
        Command {
            player: PlayerId(0),
            step: 20,
            kind: CommandKind::Move {
                units: p0[..3].to_vec(),
                to: Vec2::ZERO,
            },
        },
        Command {
            player: PlayerId(0),
            step: 25,
            kind: CommandKind::Gather {
                units: vec![p0[3]],
                node: tree,
            },
        },
        Command {
            player: PlayerId(1),
            step: 40,
            kind: CommandKind::Move {
                units: p1.clone(),
                to: Vec2::new(20.0, -20.0),
            },
        },
        Command {
            player: PlayerId(0),
            step: 200,
            kind: CommandKind::Stop { units: vec![p0[2]] },
        },
        Command {
            player: PlayerId(1),
            step: 300,
            kind: CommandKind::Build {
                units: p1.clone(),
                building: "house".into(),
                at: Vec2::new(26.0, -20.0),
            },
        },
        Command {
            player: PlayerId(1),
            step: 10,
            kind: CommandKind::Train {
                building: tc1,
                unit: "villager".into(),
            },
        },
        Command {
            player: PlayerId(1),
            step: 10,
            kind: CommandKind::Repeat {
                building: tc1,
                on: true,
            },
        },
    ]
}

/// How a scripted run ended.
struct RunEnd {
    hash: u64,
    positions: Vec<(SimId, Vec3)>,
    applied: Vec<Command>,
}

/// Runs the scripted orders for `seconds` of frames.
fn scripted_run(dir: &Path, seconds: f32) -> Option<RunEnd> {
    let mut run = headless_match(dir)?;
    let orders = scripted_orders(&run.world);
    let mut queue = run
        .world
        .get_resource_mut::<CommandQueue>()
        .expect("match started");
    for order in orders {
        queue.push(order);
    }
    drop(queue);
    for _ in 0..(seconds / FRAME_DT).round() as u32 {
        run.frame(FRAME_DT, app::frame);
    }
    let applied = run
        .world
        .get_resource::<CommandQueue>()
        .map(|q| q.log.clone())
        .unwrap_or_default();
    Some(RunEnd {
        hash: sim::state_hash(&run.world),
        positions: positions(&run.world),
        applied,
    })
}

fn determinism(dir: &Path) -> bool {
    const SECONDS: f32 = 40.0;
    let (Some(a), Some(b)) = (scripted_run(dir, SECONDS), scripted_run(dir, SECONDS)) else {
        return false;
    };
    let mut ok = true;
    if a.hash != b.hash {
        tracing::error!(
            first = a.hash,
            second = b.hash,
            "two runs of the same orders diverged"
        );
        ok = false;
    }
    if a.applied.len() != 7 {
        tracing::error!(
            applied = a.applied.len(),
            "not every scripted order was applied"
        );
        ok = false;
    }
    // Player 0's first two walkers reach the centre; the stopped one does not.
    let near_centre = a
        .positions
        .iter()
        .take(2)
        .all(|(_, p)| Vec2::new(p.x, p.z).length() < 3.0);
    if !near_centre {
        tracing::error!(positions = ?&a.positions[..3], "ordered units did not reach their target");
        ok = false;
    }
    tracing::info!(hash = a.hash, orders = a.applied.len(), "determinism");
    ok
}

/// The views of the viewer's own units and where they stand.
fn own_views(world: &World) -> Vec<(Entity, Vec3)> {
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return Vec::new();
    };
    let sims = world.query::<&sim::SimUnit>();
    let transforms = world.query::<&Transform>();
    world
        .query::<(Entity, &SimView)>()
        .iter()
        .filter(|(_, v)| sims.get(v.sim).is_some_and(|u| u.owner == viewer))
        .filter_map(|(e, _)| transforms.get(e).map(|t| (e, t.position)))
        .collect()
}

/// Drags a box with the mouse over every unit of the viewer's: `None` if some are not in view.
fn select_company(run: &mut HeadlessFrames) -> Option<Vec<(Entity, Vec3)>> {
    let own = own_views(&run.world);
    let screen: Vec<Vec2> = own
        .iter()
        .filter_map(|&(_, at)| gizmo::pointer::world_to_screen(&run.world, at))
        .collect();
    if screen.len() != own.len() || own.is_empty() {
        tracing::error!(
            visible = screen.len(),
            own = own.len(),
            "the player's company is not all in view at the start"
        );
        return None;
    }
    let lo = screen
        .iter()
        .fold(Vec2::splat(f32::INFINITY), |a, &p| a.min(p))
        - Vec2::splat(30.0);
    let hi = screen
        .iter()
        .fold(Vec2::splat(f32::NEG_INFINITY), |a, &p| a.max(p))
        + Vec2::splat(30.0);
    run.input.set_mouse_position(lo.x, lo.y);
    run.input.on_mouse_button_pressed(mouse::LEFT);
    run.frame(FRAME_DT, app::frame);
    run.input.set_mouse_position(hi.x, hi.y);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_released(mouse::LEFT);
    run.frame(FRAME_DT, app::frame);
    Some(own)
}

fn player_control(dir: &Path) -> bool {
    let Some(mut run) = headless_match(dir) else {
        return false;
    };
    run.frame(FRAME_DT, app::frame);
    let Some(own) = select_company(&mut run) else {
        return false;
    };

    let mut ok = true;
    let selected: Vec<Entity> = run
        .world
        .get_resource::<Selection>()
        .map(|s| s.entities().to_vec())
        .unwrap_or_default();
    let mut expected: Vec<Entity> = own.iter().map(|(e, _)| *e).collect();
    let mut got = selected.clone();
    expected.sort();
    got.sort();
    if got != expected {
        tracing::error!(
            selected = selected.len(),
            own = own.len(),
            "the box did not select exactly the player's units"
        );
        ok = false;
    }

    // A point on open ground a little east of the company.
    let centre = own.iter().map(|(_, p)| *p).sum::<Vec3>() / own.len() as f32;
    let target = centre + Vec3::new(8.0, 0.0, -6.0);
    let mean = |world: &World| {
        let at = own_views(world);
        at.iter()
            .map(|(_, p)| Vec3::new(p.x, 0.0, p.z).distance(target))
            .sum::<f32>()
            / at.len().max(1) as f32
    };
    let before = mean(&run.world);
    let Some(aim) = gizmo::pointer::world_to_screen(&run.world, target) else {
        tracing::error!("the target is not in view");
        return false;
    };
    run.input.set_mouse_position(aim.x, aim.y);
    run.input.on_mouse_button_pressed(mouse::RIGHT);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_released(mouse::RIGHT);
    for _ in 0..(6.0 / FRAME_DT) as u32 {
        run.frame(FRAME_DT, app::frame);
    }
    let moves = run.world.get_resource::<CommandQueue>().map_or(0, |q| {
        q.log
            .iter()
            .filter(|c| matches!(c.kind, CommandKind::Move { .. }))
            .count()
    });
    let closer = before - mean(&run.world);
    if moves != 1 {
        tracing::error!(
            moves,
            "the right click did not become exactly one Move command"
        );
        ok = false;
    }
    if closer < 3.0 {
        tracing::error!(closer, "the company did not walk toward the click");
        ok = false;
    }
    ok &= shelter_by_right_click(&mut run);
    tracing::info!(selected = selected.len(), moves, closer, "player control");
    ok
}

/// With the company still selected, a right click on the player's town center: one Garrison
/// command, and every villager among them inside a few seconds later.
fn shelter_by_right_click(run: &mut HeadlessFrames) -> bool {
    let Some(viewer) = run.world.get_resource::<Viewer>().map(|v| v.player) else {
        return false;
    };
    let found = {
        let world = &run.world;
        let buildings = world.query::<(Entity, &sim::SimBuilding, &Transform)>();
        let tc = buildings
            .iter()
            .find(|(_, b, _)| b.owner == viewer && b.kind == "town_center")
            .map(|(e, _, t)| (e, t.position));
        tc
    };
    let Some((tc, at)) = found else {
        tracing::error!("the player has no town center");
        return false;
    };
    let villagers = run
        .world
        .query::<&sim::SimUnit>()
        .iter()
        .filter(|u| u.owner == viewer && u.kind == "villager")
        .count() as u32;
    let Some(aim) = gizmo::pointer::world_to_screen(&run.world, at) else {
        tracing::error!("the town center is not in view");
        return false;
    };
    run.input.set_mouse_position(aim.x, aim.y);
    run.input.on_mouse_button_pressed(mouse::RIGHT);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_released(mouse::RIGHT);
    for _ in 0..(12.0 / FRAME_DT) as u32 {
        run.frame(FRAME_DT, app::frame);
    }
    let orders = run.world.get_resource::<CommandQueue>().map_or(0, |q| {
        q.log
            .iter()
            .filter(|c| matches!(c.kind, CommandKind::Garrison { .. }))
            .count()
    });
    let inside = sim::garrison::filled(&run.world, tc).map_or(0, |(n, _)| n);
    let mut ok = true;
    if orders != 1 {
        tracing::error!(
            orders,
            "the right click on the town center did not become exactly one Garrison command"
        );
        ok = false;
    }
    if inside != villagers || villagers == 0 {
        tracing::error!(
            inside,
            villagers,
            "the villagers did not shelter in the town center"
        );
        ok = false;
    }
    tracing::info!(inside, "sheltered by a right click");
    ok
}

/// Copies `from` (a `data/` directory, with all under it) into a fresh temporary one.
fn copy_data(from: &Path) -> std::io::Result<PathBuf> {
    let to = std::env::temp_dir().join(format!("sovereignty-balance-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&to);
    copy_tree(from, &to)?;
    Ok(to)
}

/// `from` and everything under it, copied to `to`.
fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let path = entry?.path();
        let target = to.join(path.file_name().expect("a directory entry has a name"));
        if path.is_dir() {
            copy_tree(&path, &target)?;
        } else {
            std::fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

/// Writes `text` to `path` with a modification time `tick` seconds past a fixed point, so the
/// change shows even where the file system's clock is coarse.
fn rewrite(path: &Path, text: &str, tick: u64) -> std::io::Result<()> {
    std::fs::write(path, text)?;
    std::fs::File::options()
        .write(true)
        .open(path)?
        .set_modified(
            std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(3_000_000 + tick),
        )
}

/// The top speed of every villager in the simulation.
fn villager_speeds(world: &World) -> Vec<f32> {
    world
        .query::<(&sim::SimUnit, &NavAgent)>()
        .iter()
        .filter(|(u, _)| u.kind == "villager")
        .map(|(_, a)| a.max_speed)
        .collect()
}

fn balance_reload(dir: &Path) -> bool {
    let copy = match copy_data(dir) {
        Ok(copy) => copy,
        Err(e) => {
            tracing::error!("cannot copy the data for the test: {e}");
            return false;
        }
    };
    let result = (|| {
        let units = copy.join("units.ron");
        let original = std::fs::read_to_string(&units).ok()?;
        let mut run = headless_match(&copy)?;
        run.frame(FRAME_DT, app::frame);
        let before = villager_speeds(&run.world);

        let faster = original.replacen("speed: 2.2,", "speed: 4.4,", 1);
        rewrite(&units, &faster, 1).ok()?;
        for _ in 0..(1.0 / FRAME_DT) as u32 {
            run.frame(FRAME_DT, app::frame);
        }
        let after = villager_speeds(&run.world);

        rewrite(
            &units,
            &faster.replacen("speed: 4.4,", "speed: 4.4,,", 1),
            2,
        )
        .ok()?;
        for _ in 0..(1.0 / FRAME_DT) as u32 {
            run.frame(FRAME_DT, app::frame);
        }
        let refused = run
            .world
            .get_resource::<app::DataFiles>()
            .and_then(|f| f.error().map(str::to_owned));
        let kept = villager_speeds(&run.world);
        Some((before, after, refused, kept))
    })();
    let _ = std::fs::remove_dir_all(&copy);

    let Some((before, after, refused, kept)) = result else {
        tracing::error!("the balance reload check could not run");
        return false;
    };
    // (the speeds walked are the data's times the match rules' scale)
    let scale = crate::data::GameData::load(dir).map_or(1.0, |d| d.rules.speed_scale);
    let all = |speeds: &[f32], v: f32| {
        !speeds.is_empty() && speeds.iter().all(|s| (s - v * scale).abs() < 1e-3)
    };
    let mut ok = true;
    if !all(&before, 2.2) || !all(&after, 4.4) {
        tracing::error!(
            ?before,
            ?after,
            scale,
            "the villagers did not take the new speed while the match ran"
        );
        ok = false;
    }
    if refused.is_none() || !all(&kept, 4.4) {
        tracing::error!(
            ?refused,
            ?kept,
            "a broken file was not refused with the last good data kept"
        );
        ok = false;
    }
    tracing::info!(
        villagers = after.len(),
        refused = refused.is_some(),
        "balance reload"
    );
    ok
}

/// The node of `kind` nearest `from`, ties by id.
fn nearest_node(world: &World, kind: &str, from: Vec3) -> Option<SimId> {
    let index = world.get_resource::<SimIndex>()?;
    let nodes = world.query::<(&sim::SimResource, &Transform)>();
    index
        .iter()
        .filter_map(|(id, e)| {
            nodes
                .get(e)
                .filter(|(n, _)| n.kind == kind)
                .map(|(_, t)| (id, t.position.distance(from)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|(id, _)| id)
}

fn count_nodes(world: &World, kind: &str) -> usize {
    world
        .query::<&sim::SimResource>()
        .iter()
        .filter(|n| n.kind == kind)
        .count()
}

fn economy(dir: &Path) -> bool {
    let copy = match copy_data(dir) {
        Ok(copy) => copy,
        Err(e) => {
            tracing::error!("cannot copy the data for the test: {e}");
            return false;
        }
    };
    let result = (|| {
        let resources = copy.join("resources.ron");
        let text = std::fs::read_to_string(&resources).ok()?;
        // Small bushes, so they run out within the test and the gatherers have to move on.
        std::fs::write(&resources, text.replacen("amount: 125,", "amount: 8,", 1)).ok()?;

        let mut run = headless_match(&copy)?;
        run.frame(FRAME_DT, app::frame);
        let villagers: Vec<SimId> = {
            let index = run.world.get_resource::<SimIndex>()?;
            let units = run.world.query::<&sim::SimUnit>();
            index
                .iter()
                .filter(|(_, e)| {
                    units
                        .get(*e)
                        .is_some_and(|u| u.owner == PlayerId(0) && u.kind == "villager")
                })
                .map(|(id, _)| id)
                .collect()
        };
        let home = positions(&run.world).first()?.1;
        let bush = nearest_node(&run.world, "berry_bush", home)?;
        let tree = nearest_node(&run.world, "tree", home)?;
        let start_stock = run
            .world
            .get_resource::<sim::Stocks>()?
            .0
            .get(&PlayerId(0))
            .copied()?;
        let bushes_before = count_nodes(&run.world, "berry_bush");
        {
            let mut queue = run.world.get_resource_mut::<CommandQueue>()?;
            queue.push(Command {
                player: PlayerId(0),
                step: 2,
                kind: CommandKind::Gather {
                    units: villagers[..2].to_vec(),
                    node: bush,
                },
            });
            queue.push(Command {
                player: PlayerId(0),
                step: 2,
                kind: CommandKind::Gather {
                    units: villagers[2..4].to_vec(),
                    node: tree,
                },
            });
        }
        for _ in 0..(90.0 / FRAME_DT) as u32 {
            run.frame(FRAME_DT, app::frame);
        }
        let stock = run
            .world
            .get_resource::<sim::Stocks>()?
            .0
            .get(&PlayerId(0))
            .copied()?;
        let bushes_after = count_nodes(&run.world, "berry_bush");
        let idle = sim::worker::idle_count(&run.world, PlayerId(0));
        // The bushes left in the player's own regions: once there are none, the berry gatherers
        // stand idle rather than walk to the rival's (the owner's call, 2026-12-08).
        let own_bushes = {
            let regions = run.world.get_resource::<sim::region::Regions>()?;
            let nodes = run.world.query::<(&sim::SimResource, &Transform)>();
            let held = nodes
                .iter()
                .filter(|(n, t)| {
                    n.kind == "berry_bush"
                        && regions
                            .at(Vec2::new(t.position.x, t.position.z))
                            .is_some_and(|r| regions.get(r).owner == Some(PlayerId(0)))
                })
                .count();
            held
        };
        Some((
            start_stock,
            stock,
            bushes_before,
            bushes_after,
            idle,
            own_bushes,
        ))
    })();
    let _ = std::fs::remove_dir_all(&copy);

    let Some((before, after, bushes_before, bushes_after, idle, own_bushes)) = result else {
        tracing::error!("the economy check could not run");
        return false;
    };
    use crate::data::Resource;
    let (food, wood) = (
        after.whole(Resource::Food) as i64 - before.whole(Resource::Food) as i64,
        after.whole(Resource::Wood) as i64 - before.whole(Resource::Wood) as i64,
    );
    let mut ok = true;
    if food < 20 || wood < 20 {
        tracing::error!(food, wood, "gathering did not fill the stock");
        ok = false;
    }
    if bushes_after + 2 > bushes_before {
        tracing::error!(
            bushes_before,
            bushes_after,
            "the berry gatherers did not empty bushes and move on"
        );
        ok = false;
    }
    if own_bushes > 0 && idle != 0 {
        tracing::error!(
            idle,
            own_bushes,
            "gatherers went idle with nodes of their kind still standing in their regions"
        );
        ok = false;
    }
    if own_bushes == 0 && idle > 2 {
        tracing::error!(
            idle,
            "more stood idle than the two whose bushes ran out: the woodcutters too"
        );
        ok = false;
    }
    tracing::info!(
        food,
        wood,
        bushes_emptied = bushes_before - bushes_after,
        idle,
        own_bushes,
        "economy"
    );
    ok
}

/// Player 0's house and its state: hit points, and whether it is still going up.
fn house_of(world: &World) -> Option<(f32, bool)> {
    world
        .query::<(&sim::SimBuilding, &sim::Health, Option<&sim::Construction>)>()
        .iter()
        .find(|(b, _, _)| b.owner == PlayerId(0) && b.kind == "house")
        .map(|(_, h, site)| (h.hp, site.is_some()))
}

fn construction(dir: &Path) -> bool {
    let Some(mut run) = headless_match(dir) else {
        return false;
    };
    run.frame(FRAME_DT, app::frame);
    let (house_cost, house_hp, house_pop, foundation_hp) = {
        let Some(data) = run.world.get_resource::<crate::data::GameData>() else {
            return false;
        };
        let Some(house) = data.buildings.get("house") else {
            tracing::error!("no house in buildings.ron");
            return false;
        };
        (
            house.cost.wood,
            house.hp,
            house.pop,
            data.rules.foundation_hp,
        )
    };
    let wood = |world: &World| {
        world
            .get_resource::<sim::Stocks>()
            .and_then(|s| {
                s.0.get(&PlayerId(0))
                    .map(|s| s.whole(crate::data::Resource::Wood))
            })
            .unwrap_or(0)
    };
    let cap = |world: &World| sim::population(world, PlayerId(0)).cap;
    let (wood_before, cap_before) = (wood(&run.world), cap(&run.world));

    let Some(own) = select_company(&mut run) else {
        return false;
    };
    // Open ground 16 m from the base toward the map's centre, past where the company lines up.
    let centre = own.iter().map(|(_, p)| *p).sum::<Vec3>() / own.len() as f32;
    let base = Vec2::new(centre.x, centre.z);
    let ahead = Scenario::facing(base);
    let spot = Vec3::new(centre.x + ahead.x * 8.0, 0.0, centre.z + ahead.y * 8.0);
    let Some(aim) = gizmo::pointer::world_to_screen(&run.world, spot) else {
        tracing::error!("the building spot is not in view");
        return false;
    };
    // R opens the economic buildings, R again takes the house.
    let h = code_from_name("r").expect("r is a key");
    for _ in 0..2 {
        run.input.on_key_pressed(h);
        run.frame(FRAME_DT, app::frame);
        run.input.on_key_released(h);
        run.frame(FRAME_DT, app::frame);
    }
    run.input.set_mouse_position(aim.x, aim.y);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_pressed(mouse::LEFT);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_released(mouse::LEFT);
    // The order goes in at the next step; a step is three frames.
    for _ in 0..6 {
        run.frame(FRAME_DT, app::frame);
    }

    let mut ok = true;
    let builds = run.world.get_resource::<CommandQueue>().map_or(0, |q| {
        q.log
            .iter()
            .filter(|c| matches!(c.kind, CommandKind::Build { .. }))
            .count()
    });
    let laid = house_of(&run.world);
    if builds != 1 || laid.is_none() {
        tracing::error!(
            builds,
            laid = laid.is_some(),
            "R, R and a click did not lay exactly one house"
        );
        return false;
    }
    let paid = wood_before.saturating_sub(wood(&run.world));
    if paid != u64::from(house_cost) {
        tracing::error!(paid, cost = house_cost, "the house's wood was not paid");
        ok = false;
    }
    let start_hp = laid.map_or(0.0, |(hp, _)| hp);
    if (start_hp - house_hp * foundation_hp).abs() > house_hp * 0.02 {
        tracing::error!(
            start_hp,
            expected = house_hp * foundation_hp,
            "the foundation did not start at the rules' share of its hit points"
        );
        ok = false;
    }
    let mut finished_at = None;
    for frame in 0..(40.0 / FRAME_DT) as u32 {
        run.frame(FRAME_DT, app::frame);
        if house_of(&run.world).is_some_and(|(_, going_up)| !going_up) {
            finished_at = Some(frame as f32 * FRAME_DT);
            break;
        }
    }
    let Some(seconds) = finished_at else {
        tracing::error!(state = ?house_of(&run.world), "the house was not finished within 40 s");
        return false;
    };
    let end_hp = house_of(&run.world).map_or(0.0, |(hp, _)| hp);
    if (end_hp - house_hp).abs() > 0.5 {
        tracing::error!(
            end_hp,
            house_hp,
            "the finished house is not at full hit points"
        );
        ok = false;
    }
    if cap(&run.world)
        != (cap_before + house_pop).min(
            run.world
                .get_resource::<crate::data::GameData>()
                .map_or(0, |d| d.rules.pop_cap),
        )
    {
        tracing::error!(
            before = cap_before,
            after = cap(&run.world),
            "the finished house did not give its room"
        );
        ok = false;
    }
    // The builders go back to work by themselves (to the nearest resource); stop them, and `.`
    // selects one idle villager, and again the next.
    let working = run
        .world
        .query::<(&sim::SimUnit, &sim::Worker)>()
        .iter()
        .filter(|(u, w)| u.owner == PlayerId(0) && !w.is_idle())
        .count();
    if working < 4 {
        tracing::error!(
            working,
            "the builders did not go back to work when the house was finished"
        );
        ok = false;
    }
    let ids: Vec<SimId> = {
        let index = run.world.get_resource::<SimIndex>().expect("match started");
        let workers = run.world.query::<(&sim::SimUnit, &sim::Worker)>();
        index
            .iter()
            .filter(|(_, e)| workers.get(*e).is_some_and(|(u, _)| u.owner == PlayerId(0)))
            .map(|(id, _)| id)
            .collect()
    };
    if let Some(mut queue) = run.world.get_resource_mut::<CommandQueue>() {
        queue.push(Command {
            player: PlayerId(0),
            step: 0,
            kind: CommandKind::Stop { units: ids },
        });
    }
    for _ in 0..6 {
        run.frame(FRAME_DT, app::frame);
    }
    let period = code_from_name("period").expect("period is a key");
    let mut picked = Vec::new();
    for _ in 0..2 {
        run.input.on_key_pressed(period);
        run.frame(FRAME_DT, app::frame);
        run.input.on_key_released(period);
        run.frame(FRAME_DT, app::frame);
        let selected = run
            .world
            .get_resource::<Selection>()
            .map(|s| s.entities().to_vec())
            .unwrap_or_default();
        let idle_view = {
            let views = run.world.query::<&SimView>();
            selected.first().and_then(|&e| views.get(e).map(|v| v.id))
        };
        let idle = sim::worker::idle(&run.world, PlayerId(0));
        match (selected.len(), idle_view) {
            (1, Some(id)) if idle.contains(&id) => picked.push(id),
            _ => {
                tracing::error!(
                    selected = selected.len(),
                    idle = idle.len(),
                    "`.` did not select one idle villager"
                );
                ok = false;
            }
        }
    }
    if picked.len() == 2 && picked[0] == picked[1] {
        tracing::error!(?picked, "`.` pressed twice picked the same villager");
        ok = false;
    }
    tracing::info!(
        seconds,
        paid,
        start_hp,
        end_hp,
        cap = cap(&run.world),
        picked = picked.len(),
        "construction"
    );
    ok
}

/// Clicks (presses and releases) `button` at world point `at`; `false` if it is not in view.
fn click_at(run: &mut HeadlessFrames, at: Vec3, button: u32) -> bool {
    let Some(p) = gizmo::pointer::world_to_screen(&run.world, at) else {
        return false;
    };
    run.input.set_mouse_position(p.x, p.y);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_pressed(button);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_released(button);
    run.frame(FRAME_DT, app::frame);
    true
}

/// Presses `key` for a frame, with Shift held if `shift`.
fn press(run: &mut HeadlessFrames, key: &str, shift: bool) {
    let code = code_from_name(key).expect("a named key");
    let lshift = code_from_name("lshift").expect("a named key");
    if shift {
        run.input.on_key_pressed(lshift);
    }
    run.input.on_key_pressed(code);
    run.frame(FRAME_DT, app::frame);
    run.input.on_key_released(code);
    if shift {
        run.input.on_key_released(lshift);
    }
    run.frame(FRAME_DT, app::frame);
}

/// Player 0's town center: its simulation entity and where it stands.
fn town_center(world: &World) -> Option<(Entity, Vec3)> {
    world
        .query::<(Entity, &sim::SimBuilding, &Transform)>()
        .iter()
        .find(|(_, b, _)| b.owner == PlayerId(0) && b.kind == "town_center")
        .map(|(e, _, t)| (e, t.position))
}

fn production(dir: &Path) -> bool {
    let copy = match copy_data(dir) {
        Ok(copy) => copy,
        Err(e) => {
            tracing::error!("cannot copy the data for the test: {e}");
            return false;
        }
    };
    let result = (|| {
        let rules = copy.join("match.ron");
        let text = std::fs::read_to_string(&rules).ok()?;
        std::fs::write(
            &rules,
            text.replacen(
                "starting_stock: (food: 200,",
                "starting_stock: (food: 1000,",
                1,
            ),
        )
        .ok()?;
        let mut run = headless_match(&copy)?;
        run.frame(FRAME_DT, app::frame);
        Some(production_run(&mut run))
    })();
    let _ = std::fs::remove_dir_all(&copy);
    result.unwrap_or_else(|| {
        tracing::error!("the production check could not run");
        false
    })
}

fn production_run(run: &mut HeadlessFrames) -> bool {
    let food = |world: &World| {
        world
            .get_resource::<sim::Stocks>()
            .and_then(|s| {
                s.0.get(&PlayerId(0))
                    .map(|s| s.whole(crate::data::Resource::Food))
            })
            .unwrap_or(0)
    };
    let villagers = |world: &World| {
        world
            .query::<&sim::SimUnit>()
            .iter()
            .filter(|u| u.owner == PlayerId(0) && u.kind == "villager")
            .count()
    };
    let queue = |world: &World| {
        town_center(world).and_then(|(e, _)| world.query::<&sim::ProductionQueue>().get(e).cloned())
    };
    let Some((_, tc_at)) = town_center(&run.world) else {
        tracing::error!("player 0 has no town center");
        return false;
    };
    let mut ok = true;

    // Select the town center, and send its villagers to the nearest berry bush.
    if !click_at(run, tc_at + Vec3::Y * 2.0, mouse::LEFT) {
        tracing::error!("the town center is not in view");
        return false;
    }
    let selected = run
        .world
        .get_resource::<Selection>()
        .map(|s| s.entities().to_vec())
        .unwrap_or_default();
    let tc_selected = selected.len() == 1
        && run
            .world
            .query::<&SimView>()
            .get(selected[0])
            .is_some_and(|v| Some(v.sim) == town_center(&run.world).map(|(e, _)| e));
    if !tc_selected {
        tracing::error!(
            selected = selected.len(),
            "a click on the town center did not select it alone"
        );
        return false;
    }
    let Some(bush) = nearest_node(&run.world, "berry_bush", tc_at) else {
        return false;
    };
    let bush_at = {
        let index = run.world.get_resource::<SimIndex>();
        let e = index.and_then(|i| i.entity(bush));
        e.and_then(|e| run.world.query::<&Transform>().get(e).map(|t| t.position))
    };
    let Some(bush_at) = bush_at else { return false };
    click_at(run, bush_at + Vec3::Y * 0.7, mouse::RIGHT);

    let (food_before, villagers_before) = (food(&run.world), villagers(&run.world));
    press(run, "r", true);
    press(run, "r", false);
    for _ in 0..6 {
        run.frame(FRAME_DT, app::frame);
    }
    let q = queue(&run.world).unwrap_or_default();
    let paid = food_before - food(&run.world);
    if q.items.len() != 5 || paid != 250 || q.rally != Some(sim::Rally::Node(bush)) {
        tracing::error!(queued = q.items.len(), paid, rally = ?q.rally, "Shift+R, R and a right click did not queue five paid villagers rallied to the bush");
        ok = false;
    }

    // Five villagers at 25 s: they come out and go to the bush.
    for _ in 0..(130.0 / FRAME_DT) as u32 {
        run.frame(FRAME_DT, app::frame);
    }
    let trained = villagers(&run.world) - villagers_before;
    let gathering = run
        .world
        .query::<(&sim::SimUnit, &sim::Worker)>()
        .iter()
        .filter(|(u, w)| {
            u.owner == PlayerId(0)
                && matches!(
                    w.task,
                    sim::Task::ToNode(_) | sim::Task::Gathering(_) | sim::Task::ToDrop { .. }
                )
        })
        .count();
    if trained != 5 || gathering < 5 {
        tracing::error!(
            trained,
            gathering,
            "the five villagers did not come out and gather at the rally point"
        );
        ok = false;
    }

    // The population is at its cap now: one more is trained and waits.
    let pop = sim::population(&run.world, PlayerId(0));
    press(run, "r", false);
    for _ in 0..(30.0 / FRAME_DT) as u32 {
        run.frame(FRAME_DT, app::frame);
    }
    let q = queue(&run.world).unwrap_or_default();
    let after = sim::population(&run.world, PlayerId(0));
    if pop.used != pop.cap || !q.housed || q.items.len() != 1 || after.used != pop.used {
        tracing::error!(
            used = pop.used,
            cap = pop.cap,
            housed = q.housed,
            queued = q.items.len(),
            "at the population cap a trained villager did not wait"
        );
        ok = false;
    }
    tracing::info!(
        paid,
        trained,
        gathering,
        pop = after.used,
        cap = after.cap,
        housed = q.housed,
        "production"
    );
    ok
}

/// One combat run in the data at `dir`: (state hash, the wave's units left, the first player's
/// militia left, whether an arrow flew).
/// The fight's hash, the wave and the militia left, whether an arrow flew, and the viewer's alerts:
/// how many, and whether the Last alert action brought the camera to the latest.
type Fight = (u64, usize, usize, bool, u32, bool);

fn combat_run(dir: &Path) -> Option<Fight> {
    let mut run = headless_match(dir)?;
    let mut arrows = false;
    let count = |world: &World, player: u8, kind: Option<&str>| {
        world
            .query::<&sim::SimUnit>()
            .iter()
            .filter(|u| u.owner == PlayerId(player) && kind.is_none_or(|k| u.kind == k))
            .count()
    };
    for _ in 0..(90.0 / FRAME_DT) as u32 {
        run.frame(FRAME_DT, app::frame);
        arrows |= run
            .world
            .query::<&sim::SimProjectile>()
            .iter()
            .next()
            .is_some();
    }
    let wave = count(&run.world, 1, Some("light_cavalry")) + count(&run.world, 1, Some("archer"));
    let latest = run
        .world
        .get_resource::<crate::view::alerts::Alerts>()
        .map(|a| (a.count(), a.latest()));
    let (alerts, latest) = latest.unwrap_or((0, None));
    crate::control::quick::perform(&mut run.world, crate::control::quick::Quick::Alert);
    let focus = run
        .world
        .get_resource::<crate::view::camera::RtsCamera>()
        .map(|c| c.focus);
    let looked = latest
        .zip(focus)
        .is_some_and(|(a, f)| a.at.distance(f) < 0.5);
    Some((
        sim::state_hash(&run.world),
        wave,
        count(&run.world, 0, Some("militia")),
        arrows,
        alerts,
        looked,
    ))
}

fn combat(dir: &Path) -> bool {
    let copy = match copy_data(dir) {
        Ok(copy) => copy,
        Err(e) => {
            tracing::error!("cannot copy the data for the test: {e}");
            return false;
        }
    };
    let result = (|| {
        let rules = copy.join("match.ron");
        let text = std::fs::read_to_string(&rules).ok()?;
        let start = text.find("start_units:")?;
        let end = start + text[start..].find(']')? + 1;
        let waves = text.find("waves: [")?;
        let waves_end = waves + text[waves..].find("\n    ],")? + 7;
        let text = format!(
            "{}start_units: [\"militia\", \"militia\", \"militia\", \"militia\", \"militia\", \"militia\"]{}waves: [(at: 1, units: [(\"light_cavalry\", 4), (\"archer\", 2)])],{}",
            &text[..start],
            &text[end..waves],
            &text[waves_end..]
        );
        std::fs::write(&rules, text).ok()?;
        Some((combat_run(&copy)?, combat_run(&copy)?))
    })();
    let _ = std::fs::remove_dir_all(&copy);
    let Some(((hash, wave_left, militia_left, arrows, alerts, looked), (again, ..))) = result
    else {
        tracing::error!("the combat check could not run");
        return false;
    };
    let mut ok = true;
    if wave_left != 0 || militia_left == 0 {
        tracing::error!(
            wave_left,
            militia_left,
            "the spearmen did not beat the cavalry wave"
        );
        ok = false;
    }
    if !arrows {
        tracing::error!("no arrow flew");
        ok = false;
    }
    if hash != again {
        tracing::error!(
            first = hash,
            second = again,
            "two runs of the same fight diverged"
        );
        ok = false;
    }
    // The wave attacked the viewer's base: one alert at least, and Last alert looks at it.
    if alerts == 0 || !looked {
        tracing::error!(
            alerts,
            looked,
            "the attack raised no alert, or Last alert did not bring the camera to it"
        );
        ok = false;
    }
    tracing::info!(wave_left, militia_left, arrows, hash, alerts, "combat");
    ok
}

/// How long the scripted match lasts, seconds.
const MATCH_S: f32 = 600.0;

fn ten_minutes(dir: &Path) -> bool {
    let Some(mut run) = headless_match(dir) else {
        return false;
    };
    let started = std::time::Instant::now();
    for _ in 0..(MATCH_S / FRAME_DT) as u32 {
        autopilot::think(&mut run.world);
        run.frame(FRAME_DT, app::frame);
    }
    let world = &run.world;
    let units = |player: u8, kinds: &[&str]| {
        world
            .query::<&sim::SimUnit>()
            .iter()
            .filter(|u| u.owner == PlayerId(player) && kinds.contains(&u.kind.as_str()))
            .count()
    };
    let finished = |kind: &str| {
        world
            .query::<(&sim::SimBuilding, Option<&sim::Construction>)>()
            .iter()
            .filter(|(b, c)| b.owner == PlayerId(0) && b.kind == kind && c.is_none())
            .count()
    };
    let outcome = world
        .get_resource::<sim::Outcome>()
        .map(|o| o.clone())
        .unwrap_or_default();
    let defeated = outcome.defeated.contains(&PlayerId(0));
    let (villagers, militia) = (units(0, &["villager"]), units(0, &["militia"]));
    let (houses, barracks) = (finished("house"), finished("barracks"));
    let attackers = units(1, &["militia", "archer", "light_cavalry"]);
    let stock = world
        .get_resource::<sim::Stocks>()
        .and_then(|s| s.0.get(&PlayerId(0)).copied())
        .unwrap_or_default();
    let (food, wood) = (
        stock.whole(crate::data::Resource::Food),
        stock.whole(crate::data::Resource::Wood),
    );
    println!(
        "10-minute match: {} — {villagers} villagers, {militia} militia, {houses} houses, {barracks} barracks; {attackers} attackers left; food {food}, wood {wood}",
        if defeated { "defeated" } else { "standing" }
    );
    let mut ok = true;
    if defeated {
        tracing::error!("the scripted player lost its town center");
        ok = false;
    }
    // Grown: at least twice the four villagers it starts with. The count swings by three or so with
    // small changes to how units walk and work (7 to 11 seen on 2026-11-30), so the line sits below
    // that swing, not at the top of it, where it first was (10).
    if villagers < 8 || houses < 1 || barracks < 1 {
        tracing::error!(
            villagers,
            houses,
            barracks,
            "the scripted player's base did not grow"
        );
        ok = false;
    }
    if attackers > 9 {
        tracing::error!(attackers, "the first two waves were not beaten");
        ok = false;
    }
    tracing::info!(
        villagers,
        militia,
        houses,
        barracks,
        attackers,
        defeated,
        seconds = started.elapsed().as_secs_f32(),
        "10-minute match"
    );
    ok
}

/// How long the economy match lasts, seconds.
const ECONOMY_S: u32 = 900;

/// What one economy match came to.
struct EconomyRun {
    /// When it reached each age past the first, seconds.
    reached: Vec<(crate::data::Age, u32)>,
    villagers: usize,
    stock: sim::Stock,
}

impl EconomyRun {
    fn at(&self, age: crate::data::Age) -> Option<u32> {
        self.reached
            .iter()
            .find(|(a, _)| *a == age)
            .map(|(_, s)| *s)
    }
}

fn clock(seconds: Option<u32>) -> String {
    seconds.map_or_else(|| "—".into(), |s| format!("{}:{:02}", s / 60, s % 60))
}

/// [`economist`] alone on the test duel's map for [`ECONOMY_S`] with `data` — no raids, no rival —
/// and, at `swap.0` seconds, the data replaced by `swap.1` the way a saved file reaches a running
/// match (`sim::replace_data`).
fn economy_run(
    mut data: crate::data::GameData,
    swap: Option<(u32, crate::data::GameData)>,
) -> Result<EconomyRun, sim::SetupError> {
    use crate::data::Age;
    data.rules.waves.clear();
    let mut scenario = Scenario::test_duel();
    scenario.players.retain(|p| p.player == economist::ME);
    let mut world = World::new();
    sim::setup(&mut world, data, &scenario)?;
    let mut swap = swap.map(|(at, mut d)| {
        d.rules.waves.clear();
        (at * sim::HZ, d)
    });
    let mut reached: Vec<(Age, u32)> = Vec::new();
    for step in 0..(ECONOMY_S * sim::HZ) {
        if swap.as_ref().is_some_and(|(at, _)| *at == step) {
            if let Some((_, d)) = swap.take() {
                sim::replace_data(&mut world, d);
            }
        }
        economist::think(&mut world);
        sim::step(&mut world);
        let now = sim::age::of(&world, economist::ME);
        if reached
            .last()
            .map_or(now != Age::Tribal, |(a, _)| *a != now)
        {
            reached.push((now, step / sim::HZ));
        }
    }
    let villagers = world
        .query::<&sim::SimUnit>()
        .iter()
        .filter(|u| u.owner == economist::ME && u.kind == "villager")
        .count();
    let stock = world
        .get_resource::<sim::Stocks>()
        .and_then(|s| s.0.get(&economist::ME).copied())
        .unwrap_or_default();
    Ok(EconomyRun {
        reached,
        villagers,
        stock,
    })
}

/// The tenth check: [`economist`] reaches the empire age within [`ECONOMY_S`].
fn economy_match(dir: &Path) -> bool {
    use crate::data::{Age, GameData, Resource};
    let started = std::time::Instant::now();
    let run = match GameData::load(dir)
        .map_err(|e| e.to_string())
        .and_then(|d| economy_run(d, None).map_err(|e| e.to_string()))
    {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    let villagers = run.villagers;
    let (food, wood, gold) = (
        run.stock.whole(Resource::Food),
        run.stock.whole(Resource::Wood),
        run.stock.whole(Resource::Gold),
    );
    println!(
        "15-minute economy: kingdom age at {}, empire age at {}; {villagers} villagers; food {food}, wood {wood}, gold {gold}",
        clock(run.at(Age::Kingdom)),
        clock(run.at(Age::Empire))
    );
    let empire = run.at(Age::Empire).is_some();
    if !empire {
        tracing::error!(
            villagers,
            food,
            wood,
            gold,
            "the scripted economy did not reach the empire age in 15 minutes"
        );
    }
    tracing::info!(
        villagers,
        empire,
        seconds = started.elapsed().as_secs_f32(),
        "15-minute economy"
    );
    empire
}

/// Clicks UI node `e` at its centre, the way the window's mouse would; `false` if it is not laid
/// out on screen.
fn click_node(run: &mut HeadlessFrames, e: Entity) -> bool {
    let Some(at) = run
        .world
        .query::<&gizmo::ui::Node>()
        .get(e)
        .filter(|n| n.visible && n.size.min_element() > 0.0)
        .map(|n| n.position + n.size / 2.0)
    else {
        return false;
    };
    run.input.set_mouse_position(at.x, at.y);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_pressed(mouse::LEFT);
    run.frame(FRAME_DT, app::frame);
    run.input.on_mouse_button_released(mouse::LEFT);
    run.frame(FRAME_DT, app::frame);
    true
}

/// The match settings on a phone held sideways (1164 × 393 logical pixels, laid out at the touch
/// screen's least scale in 1552 × 524): the Ottomans' sheet has more than its eight lines hold,
/// says so on its last, and turns a page at a tap, round to its first.
fn nation_sheet_on_a_phone(dir: &Path) -> bool {
    use crate::hud::match_setup::MatchSetup;
    let files = match app::load_data_from(dir) {
        Ok(files) => files,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    let mut world = World::new();
    world.insert_resource(WindowInfo {
        width: 1164.0,
        height: 393.0,
    });
    world.insert_resource(crate::hud::TouchScreen);
    app::set_up_match(
        &mut world,
        files,
        crate::hud::Fonts::NONE,
        &sim::MapChoice::Test("duel".into()),
    );
    let mut run = HeadlessFrames::new(world).add_plugin(UiPlugin);
    run.frame(FRAME_DT, app::frame);
    run.frame(FRAME_DT, app::frame);
    let words = |run: &HeadlessFrames| {
        let about = run
            .world
            .get_resource::<MatchSetup>()
            .map(|s| s.sheet().1)?;
        run.world
            .query::<&gizmo::renderer::components::Text>()
            .get(about)
            .map(|t| t.content.clone())
    };
    for _ in 0..8 {
        if run
            .world
            .get_resource::<MatchSetup>()
            .is_some_and(|s| s.nation(0) == Some("ottoman"))
        {
            break;
        }
        if !run
            .world
            .get_resource::<MatchSetup>()
            .and_then(|s| s.player(0))
            .is_some_and(|b| click_node(&mut run, b))
        {
            tracing::error!("the player's nation button is not on a phone's screen");
            return false;
        }
    }
    let first = words(&run).unwrap_or_default();
    let Some(sheet) = run.world.get_resource::<MatchSetup>().map(|s| s.sheet().0) else {
        tracing::error!("the match settings are not on a phone's screen");
        return false;
    };
    if !first.lines().last().is_some_and(|l| l.starts_with('›')) {
        tracing::error!(
            sheet = first,
            "the Ottomans' sheet on a phone does not say there is more"
        );
        return false;
    }
    // Tap by tap through its pages, each a page on, to the last and round to the first.
    let mut page = first.clone();
    for taps in 1..=8 {
        let tapped = click_node(&mut run, sheet);
        // (the sheet's words are written before its tap is read: the page turned to shows a frame on)
        run.frame(FRAME_DT, app::frame);
        let next = words(&run).unwrap_or_default();
        if !tapped || next == page {
            tracing::error!(taps, page, "a tap on the nation's sheet did not turn it");
            return false;
        }
        if next == first {
            tracing::info!(pages = taps, "the nation's sheet on a phone turned round");
            return true;
        }
        page = next;
    }
    tracing::error!(
        page,
        "the nation's sheet did not come round to its first page in eight taps"
    );
    false
}

fn match_settings(dir: &Path) -> bool {
    use crate::hud::match_setup::{MatchSetup, Setting};
    const PICKS: [&str; 2] = ["mongol", "england"];
    let files = match app::load_data_from(dir) {
        Ok(files) => files,
        Err(e) => {
            tracing::error!("{e}");
            return false;
        }
    };
    let mut world = World::new();
    world.insert_resource(WindowInfo {
        width: 1280.0,
        height: 720.0,
    });
    app::set_up_match(
        &mut world,
        files,
        crate::hud::Fonts::NONE,
        &sim::MapChoice::Test("duel".into()),
    );
    let mut run = HeadlessFrames::new(world).add_plugin(UiPlugin);
    // Laid out first, so the buttons have their places.
    run.frame(FRAME_DT, app::frame);
    run.frame(FRAME_DT, app::frame);
    if run.world.get_resource::<sim::SimClock>().is_some() {
        tracing::error!("a match started before its settings were chosen");
        return false;
    }
    let setup = |run: &HeadlessFrames, f: &dyn Fn(&MatchSetup) -> Option<Entity>| {
        run.world.get_resource::<MatchSetup>().and_then(|s| f(&s))
    };
    // Each player onto their nation, a click at a time.
    for (i, pick) in PICKS.iter().enumerate() {
        for _ in 0..8 {
            if run
                .world
                .get_resource::<MatchSetup>()
                .is_some_and(|s| s.nation(i) == Some(pick))
            {
                break;
            }
            if !setup(&run, &|s| s.player(i)).is_some_and(|b| click_node(&mut run, b)) {
                tracing::error!(player = i, "the player's nation button is not on screen");
                return false;
            }
        }
    }
    // The target, the cap and the difficulty one step on: 8,000 (the Industrial age's, on unless
    // turned off) to 9,000, 150 to 200, Medium to Hard.
    for setting in [Setting::Target, Setting::PopCap, Setting::Difficulty] {
        if !setup(&run, &|s| s.button(setting)).is_some_and(|b| click_node(&mut run, b)) {
            tracing::error!(?setting, "the setting's button is not on screen");
            return false;
        }
    }
    let Some(start) = setup(&run, &|s| Some(s.start())) else {
        tracing::error!("the match settings are not on screen");
        return false;
    };
    if !click_node(&mut run, start) {
        tracing::error!("the Start button is not on screen");
        return false;
    }
    for _ in 0..(2.0 / FRAME_DT) as u32 {
        run.frame(FRAME_DT, app::frame);
    }
    let mut ok = true;
    let nations = run
        .world
        .get_resource::<sim::Nations>()
        .map(|n| n.0.clone())
        .unwrap_or_default();
    let played: Vec<&str> = nations.values().map(String::as_str).collect();
    if played != PICKS {
        tracing::error!(?played, expected = ?PICKS, "the match did not start with the nations clicked");
        ok = false;
    }
    let rules = run
        .world
        .get_resource::<crate::data::GameData>()
        .map(|d| (d.rules.sovereignty.target, d.rules.pop_cap));
    if !run
        .world
        .get_resource::<crate::data::GameData>()
        .is_some_and(|d| d.ages.contains_key(&crate::data::Age::Industrial))
    {
        tracing::error!(
            "the match started without the Industrial age, which is on unless turned off"
        );
        ok = false;
    }
    if rules != Some((9000, 200)) {
        tracing::error!(
            ?rules,
            "the match did not start with the target and cap clicked (9,000 and 200)"
        );
        ok = false;
    }
    let difficulty = run
        .world
        .get_resource::<sim::settings::MatchSettings>()
        .and_then(|s| s.difficulty.clone());
    if difficulty.as_deref() != Some("hard") {
        tracing::error!(
            ?difficulty,
            "the match did not start at the difficulty clicked (hard)"
        );
        ok = false;
    }
    if run.world.get_resource::<MatchSetup>().is_some() {
        tracing::error!("the match settings stayed on screen after Start");
        ok = false;
    }
    let steps = run
        .world
        .get_resource::<sim::SimClock>()
        .map_or(0, |c| c.step);
    if steps == 0 {
        tracing::error!("the match did not run after Start");
        ok = false;
    }
    tracing::info!(?played, ?rules, ?difficulty, steps, "match settings");
    ok
}

/// Ten balance changes, each made two minutes into the 15-minute economy through the live reload
/// path, against the match with none: what each does to when the ages come. A probe for the
/// owner's balance work, not a check (`cargo test --release balance_probe -- --ignored --nocapture`;
/// results in `docs/measurements.md`).
#[cfg(test)]
mod balance_probe {
    use super::*;
    use crate::data::{Age, GameData};

    #[test]
    #[ignore = "a probe: ten 15-minute matches"]
    fn balance_probe() {
        let base = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        type Tweak = (&'static str, fn(&mut GameData));
        let tweaks: [Tweak; 10] = [
            ("villager speed 2.2 → 2.6", |d| {
                d.units.get_mut("villager").unwrap().speed = 2.6
            }),
            ("villager carries 10 → 15", |d| {
                d.units.get_mut("villager").unwrap().carry = Some(15)
            }),
            ("villager costs 50 → 40 food", |d| {
                d.units.get_mut("villager").unwrap().cost.food = 40
            }),
            ("berry bush 0.35 → 0.45 a second", |d| {
                d.resources.get_mut("berry_bush").unwrap().rate = 0.45
            }),
            ("deer 100 → 150 food", |d| {
                d.resources.get_mut("deer").unwrap().amount = 150
            }),
            ("farm 0.33 → 0.40 a second", |d| {
                d.resources.get_mut("farm_field").unwrap().rate = 0.40
            }),
            ("farm costs 60 → 40 wood", |d| {
                d.buildings.get_mut("farm").unwrap().cost.wood = 40
            }),
            ("tree 0.40 → 0.30 a second", |d| {
                d.resources.get_mut("tree").unwrap().rate = 0.30
            }),
            ("kingdom age 500 → 400 food", |d| {
                d.ages.get_mut(&Age::Kingdom).unwrap().cost.food = 400
            }),
            ("empire age 800 → 650 food", |d| {
                d.ages.get_mut(&Age::Empire).unwrap().cost.food = 650
            }),
        ];
        let row = |name: &str, r: &EconomyRun| {
            println!(
                "| {name} | {} | {} | {} |",
                clock(r.at(Age::Kingdom)),
                clock(r.at(Age::Empire)),
                r.villagers
            );
        };
        println!("| change, at 2:00 | kingdom age | empire age | villagers at 15:00 |\n|---|---|---|---|");
        row("none", &economy_run(base.clone(), None).unwrap());
        let runs: Vec<(&str, EconomyRun)> = std::thread::scope(|s| {
            let handles: Vec<_> = tweaks
                .iter()
                .map(|&(name, change)| {
                    let base = base.clone();
                    s.spawn(move || {
                        let mut changed = base.clone();
                        change(&mut changed);
                        (name, economy_run(base, Some((120, changed))).unwrap())
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for (name, r) in &runs {
            row(name, r);
        }
    }
}
