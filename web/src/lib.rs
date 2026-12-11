//! # Sovereignty in the browser
//!
//! The game as WebAssembly: `tools/web-build.sh` builds it and its page (`web/index.html`) into
//! `target/web`, and `tools/web-build.sh serve` serves that folder at <http://localhost:8080>.
//!
//! The page does the loading, as it can show it. It downloads this module and the packs the match
//! settings need (`data.pak`, `assets.pak`, written by the `pack` binary) with a progress bar, hands
//! each to [`mount`](browser::mount) and calls [`play`](browser::play), which opens the game on its
//! match settings as the desktop binary does. Then it downloads the models (`models.pak`, most of
//! the bytes) while the player chooses, telling the game how far it is
//! ([`loading`](browser::loading)) and mounting them when they are in: the settings' Start waits for
//! them ([`sovereignty::view::PacksComing`]). The music (`music.pak`) comes last, with nothing
//! waiting for it: it is played once it is there (`sovereignty::sound`).

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;

    use sovereignty::view::PacksComing;
    use wasm_bindgen::prelude::*;

    thread_local! {
        /// The packs [`play`] was told are still coming, counted in by [`mount`].
        static COMING: RefCell<Option<PacksComing>> = const { RefCell::new(None) };
    }

    /// Runs as the module loads: a panic and the game's log go to the page's console.
    #[wasm_bindgen(start)]
    pub fn loaded() {
        gizmo::app::setup_panic_hook();
    }

    /// Puts one asset pack the page downloaded into the engine's file system, where the game reads
    /// its files (there is no folder beside the game in a browser: `sovereignty::data::root`). How
    /// many files it held. After [`play`], the first to come are the packs it was told of.
    #[wasm_bindgen]
    pub fn mount(name: &str, bytes: &[u8]) -> Result<usize, JsError> {
        let files = gizmo::core::vfs::mount_pack(bytes)
            .map_err(|e| JsError::new(&format!("{name}: {e}")))?;
        tracing::info!(pack = name, files, "asset pack mounted");
        COMING.with_borrow(|coming| coming.as_ref().map(PacksComing::arrived));
        Ok(files)
    }

    /// How much of the packs still coming the page has downloaded, 0 to 1.
    #[wasm_bindgen]
    pub fn loading(fraction: f32) {
        COMING.with_borrow(|coming| coming.as_ref().map(|c| c.progress(fraction)));
    }

    /// Opens the game, once the packs the match settings need are mounted; `packs_coming` more are
    /// on their way ([`mount`]). `touch_screen` when the screen is first of all a touch screen (the
    /// page's `(pointer: coarse)`: a phone's or a tablet's), so the HUD is laid out for fingers from
    /// the first frame — elsewhere it turns to fingers while one is used. Returns as soon as the
    /// engine has its canvas: the frames come from the browser's animation callbacks after it.
    #[wasm_bindgen]
    pub fn play(touch_screen: bool, packs_coming: usize) -> Result<(), JsError> {
        tracing::info!(touch_screen, packs_coming, "the game opens in the browser");
        let coming = (packs_coming > 0).then(|| PacksComing::new(packs_coming));
        COMING.with_borrow_mut(|c| c.clone_from(&coming));
        // (the page's language is the browser's `navigator.language`, the game's own default)
        let host = sovereignty::app::Host {
            touch_screen,
            packs_coming: coming,
            language: None,
            tutorial: false,
        };
        sovereignty::app::run_windowed_on(None, None, host)
            .map_err(|e| JsError::new(&e.to_string()))
    }
}
