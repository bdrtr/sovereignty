//! `sovereignty` opens the game; `sovereignty --test` plays it headless and exits 0 or 1;
//! `sovereignty --bench [units] [--ships n] [--headless]` opens it with about 150 units fighting
//! (or about `units`; with `--ships`, on the coast with two fleets of `n` ships in all fighting too)
//! and reports the frame rate; `--headless` plays it without a window, the game's own work alone;
//! `--sim` times the simulation's steps alone, nothing drawn.
//! `sovereignty --night [matches] [--minutes m] [--out dir] [--threads n] [--difficulty id]
//! [--replays]` plays that many computer-against-computer matches headless (100, of up to 45
//! minutes, into `target/night`, at the default difficulty) and writes their records for the balance
//! report — and with `--replays` each match's replay, to watch; it fails on any error logged, as
//! `--test` does.
//!
//! The window opens on the main menu; Play shows the match settings. `--map coast` picks the coast test map there first
//! (`duel`, `river` the others); `--map plateau` (or `steppe`, or `coast` or `river` with `--size` or `--seed`) a map made
//! from that template (`data/maps.ron`), `--size 2v2` or `--size 4` for more players (`1v1` the
//! default) and `--seed 42` for another of its maps. `sovereignty --nations mongol,england` skips
//! the settings: the players play those nations in turn, on the test duel or on the `--map` given,
//! with the rules' own settings. The main menu's Tutorial plays the six-chapter tutorial;
//! `sovereignty --tutorial` goes straight into it.
//!
//! Every match played in the window is kept as a replay when it ends (`~/.local/share/sovereignty/
//! replays/` on Linux; the match's end says where), and listed under the main menu's Replays to be
//! watched again; `sovereignty --replay <file>` watches one at once. A replay plays at ×1, ×2 or
//! ×4, paused with Space. The match's end shows its statistics, and goes back to the main menu.
//!
//! The game speaks the system's language if it speaks it (English or Turkish), else English;
//! `--lang tr` or `--lang en` picks one.
//!
//! Logging goes through the engine's console subscriber: `GIZMO_LOG` (or `RUST_LOG`) picks the
//! level — `error`, `warn` (the default), `info`, `debug`, `trace`, `off`.

fn main() {
    if std::env::args().any(|a| a == "--test") {
        gizmo::simple::run_self_test(sovereignty::selftest::run);
    }
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--night") {
        let value = |flag: &str| {
            args.iter()
                .position(|a| a == flag)
                .and_then(|i| args.get(i + 1))
        };
        let threads = std::thread::available_parallelism()
            .map_or(2, |n| n.get() / 2)
            .max(1);
        let night = sovereignty::night::Night {
            matches: args.get(i + 1).and_then(|n| n.parse().ok()).unwrap_or(100),
            minutes: value("--minutes")
                .and_then(|m| m.parse().ok())
                .unwrap_or(sovereignty::night::MINUTES),
            out: value("--out").map_or_else(|| "target/night".into(), Into::into),
            threads: value("--threads")
                .and_then(|n| n.parse().ok())
                .unwrap_or(threads),
            difficulty: value("--difficulty").cloned(),
            replays: args.iter().any(|a| a == "--replays"),
        };
        gizmo::simple::run_self_test(|| sovereignty::night::run(&night));
    }
    gizmo::core::logger::install_console_subscriber();
    let replay = args
        .iter()
        .position(|a| a == "--replay")
        .and_then(|i| args.get(i + 1));
    let run = match args.iter().position(|a| a == "--bench") {
        _ if replay.is_some() => replay.map_or(Ok(()), |path| {
            sovereignty::app::run_replay(std::path::Path::new(path))
        }),
        // `--bench 600`: about that many units instead of 150.
        Some(i) => {
            let ships = args
                .iter()
                .position(|a| a == "--ships")
                .and_then(|i| args.get(i + 1))
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            let units = args.get(i + 1).and_then(|n| n.parse().ok());
            if args.iter().any(|a| a == "--sim") {
                sovereignty::bench::run_sim(units, ships)
            } else {
                sovereignty::bench::run(units, ships, args.iter().any(|a| a == "--headless"))
            }
        }
        None => {
            let nations = args
                .iter()
                .position(|a| a == "--nations")
                .and_then(|i| args.get(i + 1))
                .map(|n| n.split(',').map(str::to_string).collect());
            let language = args
                .iter()
                .position(|a| a == "--lang")
                .and_then(|i| args.get(i + 1))
                .cloned();
            let tutorial = args.iter().any(|a| a == "--tutorial");
            let host = sovereignty::app::Host {
                language,
                tutorial,
                ..Default::default()
            };
            map_choice(&args).and_then(|map| sovereignty::app::run_windowed_on(map, nations, host))
        }
    };
    if let Err(e) = run {
        // Printed whatever the log level: the player has to see why the game did not open.
        eprintln!("sovereignty: {e}");
        std::process::exit(1);
    }
}

/// The map `--map`, `--size` and `--seed` ask for: a test map by its name, or a map made from a
/// template; `None` without `--map`. A template's name the test maps share (`coast`) is the test
/// map unless a size or a seed is given.
fn map_choice(
    args: &[String],
) -> Result<Option<sovereignty::sim::MapChoice>, Box<dyn std::error::Error>> {
    use sovereignty::sim::{MapChoice, Scenario};
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .map(String::as_str)
    };
    let Some(map) = value("--map") else {
        return Ok(None);
    };
    let (size, seed) = (value("--size"), value("--seed"));
    if size.is_none() && seed.is_none() && Scenario::named(map).is_some() {
        return Ok(Some(MapChoice::Test(map.to_string())));
    }
    let data = sovereignty::data::GameData::load(&sovereignty::data::default_dir())?;
    if !data.maps.templates.contains_key(map) {
        let tests: Vec<&str> = Scenario::MAPS.iter().map(|(n, _)| *n).collect();
        let templates: Vec<&str> = data.maps.templates.keys().map(String::as_str).collect();
        return Err(format!(
            "no map \"{map}\"; the test maps are {}, the templates {}",
            tests.join(", "),
            templates.join(", ")
        )
        .into());
    }
    let seed = seed
        .map(str::parse::<u64>)
        .transpose()
        .map_err(|_| "--seed takes a whole number")?
        .unwrap_or(1);
    Ok(Some(MapChoice::Made {
        template: map.to_string(),
        size: size.unwrap_or("1v1").to_string(),
        seed,
    }))
}
