//! # Sovereignty on Android
//!
//! The game as an APK: `tools/android-apk.sh` (and `tools/android-apk.sh run` to install it on the
//! phone `adb` sees and start it). Android loads `libsovereignty_android.so` into a
//! `NativeActivity` and calls [`android_main`], which hands the activity to the engine, mounts the
//! game's files from the APK's packs and opens the game on its match settings, as the desktop
//! binary does.

/// The app's entry point: Android calls it on the activity's thread.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: gizmo::app::android::AndroidApp) {
    // Lifecycle lines and up; the spans the engine and the game enter every frame are `info` too,
    // and `log` sees each as a line of its own, so those are left out.
    let filter = android_logger::FilterBuilder::new().parse("info,tracing::span=off").build();
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_filter(filter).with_tag("sovereignty"));
    gizmo::app::android::set_app(app);
    // The game's files: there is no folder beside the game on a phone (`sovereignty::data::root`).
    for pack in ["data.pak", "assets.pak"] {
        match gizmo::app::android::mount_pack(pack) {
            Ok(files) => tracing::info!(pack, files, "asset pack mounted"),
            Err(error) => tracing::error!(%error, "an asset pack could not be mounted"),
        }
    }
    if let Err(error) = sovereignty::app::run_windowed(None, None) {
        tracing::error!(%error, "the game could not start");
    }
}
