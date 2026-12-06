//! `sovereignty` opens the game; `sovereignty --test` plays it headless and exits 0 or 1;
//! `sovereignty --bench [units] [--ships n] [--headless]` opens it with about 150 units fighting
//! (or about `units`; with `--ships`, on the coast with two fleets of `n` ships in all fighting too)
//! and reports the frame rate; `--headless` plays it without a window, the game's own work alone. `sovereignty --nations mongol,england` skips choosing the nations: the player plays the
//! first, the opponent the second. `sovereignty --map coast` plays on the coast test map instead
//! of the duel's (`duel`), `--map river` on the river test map; `--map plateau` (or `steppe`, or
//! `coast` with `--size`) on a map made from that template (`data/maps.ron`), `--size 2v2` or
//! `--size 4` for more players (`1v1` the default) and `--seed 42` for another of its maps.
//!
//! Logging goes through the engine's console subscriber: `GIZMO_LOG` (or `RUST_LOG`) picks the
//! level — `error`, `warn` (the default), `info`, `debug`, `trace`, `off`.

fn main() {
    if std::env::args().any(|a| a == "--test") {
        gizmo::simple::run_self_test(sovereignty::selftest::run);
    }
    gizmo::core::logger::install_console_subscriber();
    let args: Vec<String> = std::env::args().collect();
    let run = match args.iter().position(|a| a == "--bench") {
        // `--bench 600`: about that many units instead of 150.
        Some(i) => {
            let ships = args.iter().position(|a| a == "--ships").and_then(|i| args.get(i + 1)).and_then(|n| n.parse().ok()).unwrap_or(0);
            sovereignty::bench::run(args.get(i + 1).and_then(|n| n.parse().ok()), ships, args.iter().any(|a| a == "--headless"))
        }
        None => {
            let nations = args.iter().position(|a| a == "--nations").and_then(|i| args.get(i + 1)).map(|n| n.split(',').map(str::to_string).collect());
            scenario(&args).and_then(|scenario| sovereignty::app::run_windowed(scenario, nations))
        }
    };
    if let Err(e) = run {
        // Printed whatever the log level: the player has to see why the game did not open.
        eprintln!("sovereignty: {e}");
        std::process::exit(1);
    }
}

/// The match `--map`, `--size` and `--seed` ask for: a test map by its name, or a map made from a
/// template; the test duel without `--map`. A template's name the test maps share (`coast`) is the
/// test map unless a size or a seed is given.
fn scenario(args: &[String]) -> Result<sovereignty::sim::Scenario, Box<dyn std::error::Error>> {
    use sovereignty::sim::{mapgen, Scenario};
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).map(String::as_str);
    let Some(map) = value("--map") else { return Ok(Scenario::test_duel()) };
    let (size, seed) = (value("--size"), value("--seed"));
    if size.is_none() && seed.is_none() {
        if let Some(test) = Scenario::named(map) {
            return Ok(test);
        }
    }
    let data = sovereignty::data::GameData::load(&sovereignty::data::default_dir())?;
    let seed = seed.map(str::parse::<u64>).transpose().map_err(|_| "--seed takes a whole number")?.unwrap_or(1);
    mapgen::generate(&data, map, size.unwrap_or("1v1"), seed).map_err(|e| {
        let tests: Vec<&str> = Scenario::MAPS.iter().map(|(n, _)| *n).collect();
        let templates: Vec<&str> = data.maps.templates.keys().map(String::as_str).collect();
        format!("{e}; the test maps are {}, the templates {}", tests.join(", "), templates.join(", ")).into()
    })
}
