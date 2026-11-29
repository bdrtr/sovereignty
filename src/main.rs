//! `sovereignty` opens the game; `sovereignty --test` plays it headless and exits 0 or 1.
//!
//! Logging goes through the engine's console subscriber: `GIZMO_LOG` (or `RUST_LOG`) picks the
//! level — `error`, `warn` (the default), `info`, `debug`, `trace`, `off`.

fn main() {
    if std::env::args().any(|a| a == "--test") {
        gizmo::simple::run_self_test(sovereignty::selftest::run);
    }
    gizmo::core::logger::install_console_subscriber();
    if let Err(e) = sovereignty::app::run_windowed() {
        // Printed whatever the log level: the player has to see why the game did not open.
        eprintln!("sovereignty: {e}");
        std::process::exit(1);
    }
}
