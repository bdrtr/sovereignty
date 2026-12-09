//! The settings menu, used: the test duel with its HUD, the player's settings at their defaults
//! (kept nowhere: a test has no window). F9 opens the menu; two clicks on the language take it from
//! the system's to English, then to Turkish, and the menu says "Ayarlar" from that frame; a click
//! a fifth of the way along the music's slider sets the music to a fifth; the graphics go round to
//! Low and the edge's panning off; Escape shuts the menu, and the cog opens it again. Then the
//! technology page: F2 opens it, Escape shuts it. Every word they showed is in the tables.

use std::path::Path;

use gizmo::core::input::mouse;
use gizmo::prelude::*;

use super::{click_node, headless_match, press, FRAME_DT};
use crate::prefs::{self, Graphics, Prefs};
use crate::{app, hud, lang, sim};

pub(super) fn settings(dir: &Path) -> bool {
    let Some(mut run) = headless_match(dir) else {
        return false;
    };
    run.world.insert_resource(Prefs::default());
    hud::spawn(
        &mut run.world,
        hud::Fonts::NONE,
        &sim::Scenario::test_duel().map,
    );
    run.frame(FRAME_DT, app::frame);
    let mut ok = true;
    let mut fail = |what: String| {
        tracing::error!("settings menu: {what}");
        ok = false;
    };
    press(&mut run, "f9", false);
    if !hud::settings::is_open(&run.world) {
        fail("F9 did not open it".into());
        return ok;
    }
    let Some((cog, controls)) = hud::settings::controls(&run.world) else {
        fail("there is no menu".into());
        return ok;
    };
    let control = |key: &str| controls.iter().find(|(k, _)| *k == key).map(|(_, b)| *b);
    let (Some(language), Some(music), Some(graphics), Some(edge)) = (
        control("settings.name.language"),
        control("settings.name.music"),
        control("settings.name.graphics"),
        control("settings.name.edge_pan"),
    ) else {
        fail(format!("a control is missing: {controls:?}"));
        return ok;
    };

    for _ in 0..2 {
        click_node(&mut run, language);
    }
    // (the language is followed at the start of a frame, the click read at its end)
    run.frame(FRAME_DT, app::frame);
    let speaking = run
        .world
        .get_resource::<gizmo::app::locale::Locale>()
        .map(|l| l.language().to_string());
    let title = lang::text(&run.world, "settings.title");
    if prefs::get(&run.world).language.as_deref() != Some("tr")
        || speaking.as_deref() != Some("tr")
        || title != "Ayarlar"
    {
        fail(format!(
            "two clicks on the language: {:?}, speaking {speaking:?}, titled {title:?}",
            prefs::get(&run.world).language
        ));
    }

    // A fifth of the way along the slider.
    let along = run
        .world
        .query::<&gizmo::ui::Node>()
        .get(music)
        .map(|n| n.position + Vec2::new(n.size.x * 0.2, n.size.y / 2.0));
    match along {
        Some(at) => {
            run.input.set_mouse_position(at.x, at.y);
            run.frame(FRAME_DT, app::frame);
            run.input.on_mouse_button_pressed(mouse::LEFT);
            run.frame(FRAME_DT, app::frame);
            run.input.on_mouse_button_released(mouse::LEFT);
            run.frame(FRAME_DT, app::frame);
        }
        None => fail("the music's slider is not laid out".into()),
    }
    let music_level = prefs::get(&run.world).volume.music;
    if (music_level - 0.2).abs() > 0.05 {
        fail(format!(
            "a click a fifth of the way along the music's slider set it to {music_level}"
        ));
    }

    // High → Low, and the edge's panning off.
    click_node(&mut run, graphics);
    click_node(&mut run, edge);
    let now = prefs::get(&run.world);
    if now.graphics != Graphics::Low || now.edge_pan {
        fail(format!(
            "the graphics clicked from High went to {:?}; the edge's panning clicked is {}",
            now.graphics, now.edge_pan
        ));
    }

    press(&mut run, "escape", false);
    let shut = !hud::settings::is_open(&run.world);
    click_node(&mut run, cog);
    if !shut || !hud::settings::is_open(&run.world) {
        fail(format!(
            "Escape shut it: {shut}; the cog opened it again: {}",
            hud::settings::is_open(&run.world)
        ));
    }
    // The technology page, the menu shut first.
    press(&mut run, "escape", false);
    press(&mut run, "f2", false);
    run.frame(FRAME_DT, app::frame);
    let opened = hud::techs_open(&run.world);
    press(&mut run, "escape", false);
    if !opened || hud::techs_open(&run.world) {
        fail(format!(
            "F2 opened the technology page: {opened}; Escape shut it: {}",
            !hud::techs_open(&run.world)
        ));
    }
    let missing = lang::missing(&run.world);
    if !missing.is_empty() {
        fail(format!("it asked for words no table has: {missing:?}"));
    }
    if ok {
        println!("settings menu: Turkish after two clicks on the language, the music at {music_level:.2}, the graphics Low, the edge's panning off");
    }
    ok
}
