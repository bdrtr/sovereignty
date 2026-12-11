//! # Sovereignty on Android
//!
//! The game as an APK: `tools/android-apk.sh` (and `tools/android-apk.sh run` to install it on the
//! phone `adb` sees and start it). Android loads `libsovereignty_android.so` into a
//! `NativeActivity` and calls [`android_main`], which hands the activity to the engine, mounts the
//! game's files from the APK's three packs (`pack`) and opens the game on its match settings, as the desktop
//! binary does — or, with `adb shell setprop debug.sovereignty.bench 400` set before it starts,
//! the bench with about that many units (`sovereignty::bench`; its report in logcat, then the app
//! closes; `tools/android-bench.sh`).

/// The app's entry point: Android calls it on the activity's thread.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: gizmo::app::android::AndroidApp) {
    // Lifecycle lines and up; the spans the engine and the game enter every frame are `info` too,
    // and `log` sees each as a line of its own, so those are left out.
    let filter = android_logger::FilterBuilder::new()
        .parse("info,tracing::span=off")
        .build();
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_filter(filter)
            .with_tag("sovereignty"),
    );
    gizmo::app::android::set_app(app);
    // The game's files: there is no folder beside the game on a phone (`sovereignty::data::root`).
    for pack in ["data.pak", "assets.pak", "models.pak", "music.pak"] {
        match gizmo::app::android::mount_pack(pack) {
            Ok(files) => tracing::info!(pack, files, "asset pack mounted"),
            Err(error) => tracing::error!(%error, "an asset pack could not be mounted"),
        }
    }
    let run = match bench_units() {
        Some(units) => {
            tracing::info!(units, "the bench, not the game (debug.sovereignty.bench)");
            sovereignty::bench::run(Some(units), 0, false)
        }
        None => sovereignty::app::run_windowed(None, None),
    };
    if let Err(error) = run {
        tracing::error!(%error, "the game could not start");
    }
}

/// The system property `debug.sovereignty.bench`, a number of units: set (`adb shell setprop`), the
/// app runs the bench; unset, empty or `0`, the game.
#[cfg(target_os = "android")]
fn bench_units() -> Option<usize> {
    use std::ffi::{c_char, c_int};
    extern "C" {
        /// Bionic's: writes the property's value (at most `PROP_VALUE_MAX`, 92 bytes, with its
        /// terminating zero) and returns its length.
        fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
    }
    let mut value = [0u8; 92];
    // SAFETY: the name is a terminated string; the buffer is PROP_VALUE_MAX long.
    let len = unsafe {
        __system_property_get(
            c"debug.sovereignty.bench".as_ptr(),
            value.as_mut_ptr().cast(),
        )
    };
    let len = usize::try_from(len).ok()?.min(value.len());
    std::str::from_utf8(&value[..len])
        .ok()?
        .trim()
        .parse()
        .ok()
        .filter(|&n| n > 0)
}
