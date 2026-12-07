//! # Sovereignty in the browser
//!
//! The game as WebAssembly: `tools/web-build.sh` builds it and its page (`web/index.html`) into
//! `target/web`, and `tools/web-build.sh serve` serves that folder at <http://localhost:8080>.
//!
//! The page does the loading, as it can show it: it downloads this module and the game's files —
//! the two packs the phone carries too (`data.pak`, `assets.pak`, written by the `pack` binary) —
//! with a progress bar, hands each pack to [`mount`](browser::mount), then calls
//! [`play`](browser::play), which opens the game on its match settings as the desktop binary does.

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::prelude::*;

    /// Runs as the module loads: a panic and the game's log go to the page's console.
    #[wasm_bindgen(start)]
    pub fn loaded() {
        gizmo::app::setup_panic_hook();
    }

    /// Puts one asset pack the page downloaded into the engine's file system, where the game reads
    /// its files (there is no folder beside the game in a browser: `sovereignty::data::root`). How
    /// many files it held.
    #[wasm_bindgen]
    pub fn mount(name: &str, bytes: &[u8]) -> Result<usize, JsError> {
        let files = gizmo::core::vfs::mount_pack(bytes).map_err(|e| JsError::new(&format!("{name}: {e}")))?;
        tracing::info!(pack = name, files, "asset pack mounted");
        Ok(files)
    }

    /// Opens the game, once its packs are mounted; `touch_screen` when the screen is first of all a
    /// touch screen (the page's `(pointer: coarse)`: a phone's or a tablet's), so the HUD is laid out
    /// for fingers from the first frame — elsewhere it turns to fingers while one is used. Returns
    /// as soon as the engine has its canvas: the frames come from the browser's animation callbacks
    /// after it.
    #[wasm_bindgen]
    pub fn play(touch_screen: bool) -> Result<(), JsError> {
        tracing::info!(touch_screen, "the game opens in the browser");
        sovereignty::app::run_windowed_on(None, None, touch_screen).map_err(|e| JsError::new(&e.to_string()))
    }
}
