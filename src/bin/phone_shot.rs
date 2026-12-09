//! `phone_shot <out.png> [--frame W H] [--density D] [--safe L T R B] [--select home|idle|none] [--settings | --menu] [--mouse]`:
//! the test duel drawn with no window as a phone shows it, and a picture of it — to look at the
//! HUD's phone layout (its scale, its safe area, the touch screen's folded grid) without a phone.
//!
//! The defaults are a Redmi Note 12 Pro held sideways (2026-12-07): a 1428 × 642 frame at 1.64 frame
//! pixels per logical one, and a camera hole covering 80 frame pixels at the left; a touch screen
//! first, as on Android. A finger taps the ground first; then the town center is selected (`home`),
//! a villager (`idle`) or nothing. `--settings` shows the match settings instead, as the phone's
//! game opens; `--menu` the main menu, as a computer's or the browser's does. `--mouse` takes the
//! touch screen away: a computer's screen, its roomy layouts. The game is as it
//! ships, in the system's language (`LANG`), not with the settings this machine's player kept.

use gizmo::core::input::touch::TouchPhase;
use gizmo::core::window::{DisplayScale, SafeArea};
use sovereignty::app;
use sovereignty::control::quick::{self, Quick};
use sovereignty::sim::{MapChoice, Scenario};

const FRAME_DT: f32 = 1.0 / 60.0;
/// Frames played before the picture: the scene settled, the selection shown.
const FRAMES: u32 = 90;

fn main() {
    gizmo::core::logger::install_console_subscriber();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(out) = args.first().filter(|a| !a.starts_with("--")).cloned() else {
        eprintln!("usage: phone_shot <out.png> [--frame W H] [--density D] [--safe L T R B] [--select home|idle|none] [--settings | --menu] [--mouse]");
        std::process::exit(2);
    };
    let after = |flag: &str, n: usize| -> Option<Vec<f32>> {
        let i = args.iter().position(|a| a == flag)?;
        args.get(i + 1..i + 1 + n)?
            .iter()
            .map(|v| v.parse().ok())
            .collect()
    };
    let frame = after("--frame", 2).unwrap_or(vec![1428.0, 642.0]);
    let density = after("--density", 1).map_or(1.636, |d| d[0]);
    let safe = after("--safe", 4).unwrap_or(vec![80.0, 0.0, 0.0, 0.0]);
    let select = args
        .iter()
        .position(|a| a == "--select")
        .and_then(|i| args.get(i + 1))
        .map_or("home", String::as_str);
    // The picture is taken by the engine's capture, from the environment.
    // SAFETY: set before any thread is started.
    unsafe {
        std::env::set_var("GIZMO_SCREENSHOT", &out);
        std::env::set_var("GIZMO_SCREENSHOT_FRAME", FRAMES.to_string());
    }
    let files = match app::load_data() {
        Ok(files) => files,
        Err(e) => {
            eprintln!("phone_shot: {e}");
            std::process::exit(1);
        }
    };
    let flag = |f: &str| args.iter().any(|a| a == f);
    let (settings, menu) = (flag("--settings"), flag("--menu"));
    let map = MapChoice::Made {
        template: "plateau".into(),
        size: "1v1".into(),
        seed: 1,
    };
    let start = if settings {
        app::Start::Settings(map)
    } else if menu {
        app::Start::Menu(map)
    } else {
        app::Start::Now(Box::new(Scenario::test_duel()), app::Opponents::Nobody)
    };
    let on_screens = settings || menu;
    let mut files = Some(files);
    let built = gizmo::simple::GpuFrames::new(frame[0] as u32, frame[1] as u32, |scene, _| {
        app::build_scene(
            scene,
            files.take().expect("the scene is built once"),
            &start,
            None,
        );
    });
    let mut run = match built {
        Ok(run) => run.add_plugin(gizmo::ui::UiPlugin),
        Err(e) => {
            eprintln!("phone_shot: no GPU to draw on: {e}");
            std::process::exit(1);
        }
    };
    // A frame `density` times a logical pixel: as a window of that many physical pixels at a scale
    // factor of `density` would give.
    run.world
        .insert_resource(DisplayScale::from_window(frame[0], frame[0], density));
    run.world.insert_resource(SafeArea {
        left: safe[0],
        top: safe[1],
        right: safe[2],
        bottom: safe[3],
    });
    if !flag("--mouse") {
        run.world.insert_resource(sovereignty::hud::TouchScreen);
    }
    app::as_shipped(&mut run.world);
    for i in 0..=FRAMES + 2 {
        match i {
            // A finger on open ground: nothing selected (not on the menus, where it would press a
            // button).
            5 if !on_screens => {
                run.input
                    .on_touch(1, TouchPhase::Started, frame[0] * 0.2, frame[1] * 0.45)
            }
            6 if !on_screens => {
                run.input
                    .on_touch(1, TouchPhase::Ended, frame[0] * 0.2, frame[1] * 0.45)
            }
            30 => match select {
                "home" => quick::perform(&mut run.world, Quick::Home),
                "idle" => quick::perform(&mut run.world, Quick::Idle),
                _ => {}
            },
            _ => {}
        }
        run.frame(FRAME_DT, app::frame);
    }
    println!("phone_shot: {out}");
}
