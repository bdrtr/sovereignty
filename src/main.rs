//! `sovereignty` opens the game; `sovereignty --test` plays it headless and exits 0 or 1;
//! `sovereignty --bench` opens it with about 150 units fighting and reports the frame rate.
//!
//! Logging goes through the engine's console subscriber: `GIZMO_LOG` (or `RUST_LOG`) picks the
//! level — `error`, `warn` (the default), `info`, `debug`, `trace`, `off`.

fn main() {
    if std::env::args().any(|a| a == "--test") {
        gizmo::simple::run_self_test(sovereignty::selftest::run);
    }
    gizmo::core::logger::install_console_subscriber();
    let run = if std::env::args().any(|a| a == "--bench") { sovereignty::bench::run() } else { sovereignty::app::run_windowed() };
    if let Err(e) = run {
        // Printed whatever the log level: the player has to see why the game did not open.
        eprintln!("sovereignty: {e}");
        std::process::exit(1);
    }
}
