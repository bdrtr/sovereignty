//! The main menu, the match's end and the way back (roadmap, phase 7: "Ana menü, maç sonu
//! istatistik ekranı"), used through the game's frame: the window's first screen is the main menu;
//! Play shows the match settings and Back the menu again; Play and Start a match on the test duel
//! against the computer. Half a minute in, the player gives up (F10, Enter): the banner offers
//! Statistics and Main menu; the statistics show a row for each thing counted and a column for
//! each player — the player surrendered, the computer won and trained villagers and gathered food;
//! Escape closes them. Main menu takes the match off the world — no simulation, no HUD, the
//! world's entities as many as the menu had — and a second match started from it runs from its
//! first step, nobody's surrender carried over. That one is left from the settings menu (F9):
//! Leave the match asks again, and the second click gives it up and goes to the main menu.

use std::path::Path;

use gizmo::prelude::*;
use gizmo::simple::HeadlessFrames;
use gizmo::ui::UiPlugin;

use super::{click_node, press, FRAME_DT};
use crate::hud::main_menu::{Item, MainMenu};
use crate::hud::match_setup::MatchSetup;
use crate::{app, hud, lang, sim};

/// How long the first match is played before the player gives up, seconds.
const PLAYED_S: f32 = 30.0;

pub(super) fn main_menu(dir: &Path) -> bool {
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
    app::open_menu(
        &mut world,
        files,
        hud::Fonts::NONE,
        &sim::MapChoice::Test("duel".into()),
    );
    let mut run = HeadlessFrames::new(world).add_plugin(UiPlugin);
    for _ in 0..2 {
        run.frame(FRAME_DT, app::frame);
    }
    let menu_entities = run.world.iter_alive_entities().len();
    let mut ok = true;
    let mut fail = |what: String| {
        tracing::error!("main menu: {what}");
        ok = false;
    };
    let play = |run: &mut HeadlessFrames| {
        let clicked = run
            .world
            .get_resource::<MainMenu>()
            .and_then(|m| m.button(Item::Play))
            .is_some_and(|b| click_node(run, b));
        shown(run);
        clicked
    };

    // Credits, and Back to the column.
    let credits = run
        .world
        .get_resource::<MainMenu>()
        .and_then(|m| m.button(Item::Credits))
        .is_some_and(|b| click_node(&mut run, b));
    shown(&mut run);
    let back = run
        .world
        .get_resource::<MainMenu>()
        .and_then(|m| m.credits_back());
    if !credits || back.is_none() {
        fail(format!(
            "Credits did not show the credits: clicked {credits}"
        ));
        return ok;
    }
    let went_back = back.is_some_and(|b| click_node(&mut run, b));
    shown(&mut run);
    if !went_back
        || run
            .world
            .get_resource::<MainMenu>()
            .is_none_or(|m| m.credits_back().is_some())
    {
        fail("Back on the credits did not show the menu's column again".into());
        return ok;
    }

    // Play, Back, Play.
    if !play(&mut run)
        || run.world.get_resource::<MatchSetup>().is_none()
        || run.world.get_resource::<MainMenu>().is_some()
    {
        fail("Play did not show the match settings in the menu's place".into());
        return ok;
    }
    let back = run.world.get_resource::<MatchSetup>().map(|s| s.back());
    let went_back = back.is_some_and(|b| click_node(&mut run, b));
    shown(&mut run);
    if !went_back
        || run.world.get_resource::<MainMenu>().is_none()
        || run.world.get_resource::<MatchSetup>().is_some()
    {
        let (menu, setup) = (
            run.world.get_resource::<MainMenu>().is_some(),
            run.world.get_resource::<MatchSetup>().is_some(),
        );
        let placed = back.and_then(|b| {
            run.world
                .query::<&gizmo::ui::Node>()
                .get(b)
                .map(|n| (n.position, n.size, n.visible))
        });
        fail(format!("Back on the match settings did not show the main menu: clicked {went_back} ({placed:?}), menu {menu}, settings {setup}"));
        return ok;
    }
    if !start(&mut run) {
        fail("Play and Start did not start a match".into());
        return ok;
    }
    for _ in 0..(PLAYED_S / FRAME_DT) as u32 {
        run.frame(FRAME_DT, app::frame);
    }

    // Given up: the end, its buttons, the statistics.
    press(&mut run, "f10", false);
    press(&mut run, "enter", false);
    for _ in 0..2 {
        run.frame(FRAME_DT, app::frame);
    }
    let Some(((statistics, leave), _)) = hud::match_end(&run.world) else {
        fail("there is no HUD".into());
        return ok;
    };
    if !run.world.get_resource::<sim::Outcome>().is_some_and(|o| {
        o.surrendered.contains(&sim::PlayerId(0)) && o.winner == Some(sim::PlayerId(1))
    }) {
        fail("F10 and Enter did not give the match up to the computer".into());
        return ok;
    }
    if !hud::may_leave(&run.world) || !click_node(&mut run, statistics) {
        fail("the match's end offers no Statistics".into());
        return ok;
    }
    let lines = hud::match_end(&run.world)
        .map(|(_, l)| l)
        .unwrap_or_default();
    let row = |key: &str| {
        let name = lang::text(&run.world, key);
        lines
            .iter()
            .find(|l| l.starts_with(&format!("{name} |")))
            .map(|l| {
                l.split(" | ")
                    .skip(1)
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
    };
    let (result, trained, food) = (row("stats.result"), row("stats.trained"), row("stats.food"));
    let (surrendered, won) = (
        lang::text(&run.world, "stats.surrendered"),
        lang::text(&run.world, "stats.won"),
    );
    let number = |v: &str| v.replace([',', '.'], "").parse::<u64>().unwrap_or(0);
    if result.as_deref() != Some(&[surrendered, won][..]) {
        fail(format!("the statistics' result row: {result:?}"));
    }
    if !trained
        .as_ref()
        .is_some_and(|t| t.get(1).is_some_and(|v| number(v) >= 1))
        || !food
            .as_ref()
            .is_some_and(|f| f.get(1).is_some_and(|v| number(v) > 0))
    {
        fail(format!("in {PLAYED_S} s the computer trained nobody or gathered no food, as the statistics say: {lines:?}"));
    }
    println!(
        "sovereignty --test: the match's statistics after {PLAYED_S} s, given up:\n  {}",
        lines.join("\n  ")
    );
    press(&mut run, "escape", false);
    shown(&mut run);
    if !hud::match_end(&run.world).is_some_and(|(_, l)| l.is_empty()) {
        fail("Escape did not close the statistics".into());
    }

    // Back to the menu: the match gone.
    if !click_node(&mut run, leave) {
        fail("the banner's Main menu is not on screen once the statistics are closed".into());
        return ok;
    }
    shown(&mut run);
    let left = run.world.get_resource::<sim::SimClock>().is_none()
        && run.world.get_resource::<sim::SimIndex>().is_none()
        && hud::match_end(&run.world).is_none();
    if !left || run.world.get_resource::<MainMenu>().is_none() {
        fail("Main menu did not take the match off the world and show the menu".into());
        return ok;
    }
    let entities = run.world.iter_alive_entities().len();
    if entities != menu_entities {
        fail(format!("the menu after a match has {entities} entities, the first one {menu_entities}: the match left some behind"));
    }

    // A second match, from its first step.
    if !start(&mut run) {
        fail("a second match did not start from the menu".into());
        return ok;
    }
    let step = run
        .world
        .get_resource::<sim::SimClock>()
        .map_or(0, |c| c.step);
    let given_up = run
        .world
        .get_resource::<sim::Outcome>()
        .is_none_or(|o| !o.surrendered.is_empty() || o.winner.is_some());
    let records = run
        .world
        .get_resource::<sim::stats::Records>()
        .map(|r| r.0.len());
    if step == 0 || step > u64::from(sim::HZ) * 3 || given_up || records != Some(2) {
        fail(format!(
            "the second match is at step {step}, given up {given_up}, with {records:?} records"
        ));
    }
    if !lang::missing(&run.world).is_empty() {
        fail(format!(
            "words missing from the tables: {:?}",
            lang::missing(&run.world)
        ));
    }

    // Left from the settings menu: asked again, then given up and gone.
    press(&mut run, "f9", false);
    shown(&mut run);
    let Some(leave) = hud::settings::leave_button(&run.world) else {
        fail("the settings menu has no way out of the match".into());
        return ok;
    };
    let once = click_node(&mut run, leave);
    shown(&mut run);
    let still = run
        .world
        .get_resource::<sim::Outcome>()
        .is_some_and(|o| o.surrendered.is_empty())
        && hud::settings::is_open(&run.world);
    let twice = click_node(&mut run, leave);
    for _ in 0..(1.0 / FRAME_DT) as u32 {
        run.frame(FRAME_DT, app::frame);
    }
    let gone = run.world.get_resource::<sim::SimClock>().is_none()
        && run.world.get_resource::<MainMenu>().is_some();
    if !once || !still || !twice || !gone {
        fail(format!("Leave the match: the first click asked again {once} {still}, the second gave it up and went to the main menu {twice} {gone}"));
    }
    ok
}

/// Two frames, for a screen just shown to be placed (in the first) and laid out (in the second),
/// so its buttons can be clicked.
fn shown(run: &mut HeadlessFrames) {
    for _ in 0..2 {
        run.frame(FRAME_DT, app::frame);
    }
}

/// Play on the main menu, then Start on the match settings, and two seconds of the match.
fn start(run: &mut HeadlessFrames) -> bool {
    let Some(play) = run
        .world
        .get_resource::<MainMenu>()
        .and_then(|m| m.button(Item::Play))
    else {
        return false;
    };
    if !click_node(run, play) {
        return false;
    }
    shown(run);
    let Some(start) = run.world.get_resource::<MatchSetup>().map(|s| s.start()) else {
        return false;
    };
    if !click_node(run, start) {
        return false;
    }
    for _ in 0..(2.0 / FRAME_DT) as u32 {
        run.frame(FRAME_DT, app::frame);
    }
    run.world
        .get_resource::<sim::SimClock>()
        .is_some_and(|c| c.step > 0)
        && run.world.get_resource::<hud::Hud>().is_some()
}
