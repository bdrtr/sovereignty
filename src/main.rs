//! `sovereignty` opens the game; `sovereignty --test` plays it headless and exits 0 or 1;
//! `sovereignty --bench [units] [--ships n] [--headless]` opens it with about 150 units fighting
//! (or about `units`; with `--ships`, on the coast with two fleets of `n` ships in all fighting too)
//! and reports the frame rate; `--headless` plays it without a window, the game's own work alone. `sovereignty --nations mongol,england` skips choosing the nations: the player plays the
//! first, the opponent the second. `sovereignty --map coast` plays on the coast test map instead
//! of the duel's (`duel`), `--map river` on the river test map.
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
            let map = args.iter().position(|a| a == "--map").map(|i| args.get(i + 1).map_or("", String::as_str));
            match map.map_or(Some(sovereignty::sim::Scenario::test_duel()), sovereignty::sim::Scenario::named) {
                Some(scenario) => sovereignty::app::run_windowed(scenario, nations),
                None => {
                    let names: Vec<&str> = sovereignty::sim::Scenario::MAPS.iter().map(|(n, _)| *n).collect();
                    Err(format!("no map \"{}\"; the maps are {}", map.unwrap_or_default(), names.join(", ")).into())
                }
            }
        }
    };
    if let Err(e) = run {
        // Printed whatever the log level: the player has to see why the game did not open.
        eprintln!("sovereignty: {e}");
        std::process::exit(1);
    }
}
