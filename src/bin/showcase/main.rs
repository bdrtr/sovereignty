//! `showcase <scene>… | all [--out DIR] [--frame W H] [--fps N] [--stills-only] [--hud]`: the engine's
//! showcase (roadmap, phase 7: "Tanıtım sahneleri: gemi batışı, sur yıkımı, lokomotif, büyük
//! savaş"). Each scene is a match set up to be looked at — its armies, walls and rails put on the
//! map by its scenario, its orders sent through the command queue as a player's would be — drawn
//! with no window, seen by no player (no fog, no HUD), the camera flown along the scene's path.
//! The frames go to `ffmpeg` as a film, `DIR/<scene>.mp4`, and the scene's stills to
//! `DIR/<scene>-<n>.png` (`target/showcase` by default; 1920 × 1080 at 30 frames a second).
//!
//! `--stills-only` plays the scene the same way but writes only the stills. `--hud` plays it as
//! its first player sees it on a phone — their fog, their HUD with their army selected, the game's
//! strategy camera — into `<scene>-hud…` (the store's screenshots). `ffmpeg` must be on the path.
//! Nothing is written anywhere else: no replay is kept with no window.

mod film;
mod scenes;

use std::path::PathBuf;

fn main() {
    gizmo::core::logger::install_console_subscriber();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let names: Vec<&str> = args
        .iter()
        .take_while(|a| !a.starts_with("--"))
        .map(String::as_str)
        .collect();
    let after = |flag: &str, n: usize| -> Option<Vec<u32>> {
        let i = args.iter().position(|a| a == flag)?;
        args.get(i + 1..i + 1 + n)?
            .iter()
            .map(|v| v.parse().ok())
            .collect()
    };
    let all = scenes::all();
    let chosen: Vec<&scenes::Scene> = if names == ["all"] {
        all.iter().collect()
    } else {
        all.iter().filter(|s| names.contains(&s.name)).collect()
    };
    if chosen.is_empty() || chosen.len() != names.len() && names != ["all"] {
        eprintln!("usage: showcase <scene>… | all [--out DIR] [--frame W H] [--fps N] [--stills-only] [--hud]");
        for scene in &all {
            eprintln!("  {:<11} {}", scene.name, scene.about);
        }
        std::process::exit(2);
    }
    let out = args
        .iter()
        .position(|a| a == "--out")
        .and_then(|i| args.get(i + 1))
        .map_or_else(|| PathBuf::from("target/showcase"), PathBuf::from);
    let frame = after("--frame", 2).unwrap_or(vec![1920, 1080]);
    let flag = |f: &str| args.iter().any(|a| a == f);
    let take = film::Take {
        width: frame[0],
        height: frame[1],
        fps: after("--fps", 1).map_or(30, |f| f[0]),
        film: !flag("--stills-only"),
        hud: flag("--hud"),
    };
    if let Err(e) = std::fs::create_dir_all(&out) {
        eprintln!("showcase: cannot make {}: {e}", out.display());
        std::process::exit(1);
    }
    for scene in chosen {
        match film::shoot(scene, &take, &out) {
            Ok(written) => {
                for path in written {
                    println!("showcase: {}", path.display());
                }
            }
            Err(e) => {
                eprintln!("showcase: {}: {e}", scene.name);
                std::process::exit(1);
            }
        }
    }
}
