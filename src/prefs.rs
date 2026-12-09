//! The player's own settings (roadmap, phase 7: "Ayarlar menüsü"): how loud each sound channel is,
//! how much the graphics draw, the language, how the camera moves. Not the match's settings
//! ([`crate::sim::settings`]): these are the player's, whatever is played.
//!
//! A window reads them from the game's saved values when it opens and writes them there when the
//! player changes one ([`keep`]): `gizmo::app::save`, `~/.local/share/sovereignty/save.json` on
//! Linux, the browser's local storage. A run with no window, and the bench, play with the defaults
//! and keep nothing. What each one does is the module's that answers it: the volumes
//! `crate::sound`'s, the quality `crate::view::graphics`'s, the language `crate::lang::follow`'s,
//! the camera `crate::view::camera`'s.

use gizmo::prelude::*;
use serde::{Deserialize, Serialize};

/// The game's name among the saved values, and the key its settings are under.
const GAME: &str = "sovereignty";
const KEY: &str = "settings";

/// The camera's pan speed, slowest and fastest, × the usual.
pub const CAMERA_SPEEDS: (f32, f32) = (0.5, 2.0);

/// The player's settings (a resource).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub volume: Volume,
    pub graphics: Graphics,
    /// The language the game speaks, one of `crate::lang::LANGUAGES` (another is English); `None`,
    /// the system's.
    pub language: Option<String>,
    /// How fast the keys and the screen's edge pan the camera, × the usual ([`CAMERA_SPEEDS`]).
    pub camera_speed: f32,
    /// Whether the pointer at the screen's edge pans the camera.
    pub edge_pan: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            volume: Volume::default(),
            graphics: Graphics::default(),
            language: None,
            camera_speed: 1.0,
            edge_pan: true,
        }
    }
}

/// Each sound channel's level, `0..=1`, and all of them together.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Volume {
    pub master: f32,
    pub music: f32,
    pub effects: f32,
    pub interface: f32,
    pub voices: f32,
}

/// The music under the battle; the interface under both.
impl Default for Volume {
    fn default() -> Self {
        Self {
            master: 1.0,
            music: 0.45,
            effects: 0.9,
            interface: 0.7,
            voices: 1.0,
        }
    }
}

/// How much the graphics draw.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Graphics {
    Low,
    Medium,
    #[default]
    High,
}

impl Graphics {
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];

    /// The next quality up, from the highest back to the lowest.
    pub fn next(self) -> Self {
        Self::ALL[(Self::ALL.iter().position(|&g| g == self).unwrap_or(0) + 1) % Self::ALL.len()]
    }
}

/// The window keeps the player's settings (a resource): [`keep`] writes them.
pub struct Kept;

impl Prefs {
    /// The settings kept by an earlier run, or the defaults; anything out of its range brought back
    /// into it.
    pub fn load() -> Self {
        Self::read(&gizmo::app::save::SaveData::open(GAME))
    }

    /// The settings in `save`, or the defaults.
    fn read(save: &gizmo::app::save::SaveData) -> Self {
        match save.get::<Self>(KEY) {
            Some(kept) => {
                tracing::info!("the player's settings are read");
                kept.within_range()
            }
            None => Self::default(),
        }
    }

    /// Puts these settings in `save`, and writes it.
    fn write(
        &self,
        save: &mut gizmo::app::save::SaveData,
    ) -> Result<(), gizmo::app::save::SaveError> {
        save.set(KEY, self)?;
        save.save()
    }

    /// Each value within its range: a file edited by hand, or kept by another version, plays.
    fn within_range(mut self) -> Self {
        let v = &mut self.volume;
        for level in [
            &mut v.master,
            &mut v.music,
            &mut v.effects,
            &mut v.interface,
            &mut v.voices,
        ] {
            *level = if level.is_finite() {
                level.clamp(0.0, 1.0)
            } else {
                1.0
            };
        }
        self.camera_speed = if self.camera_speed.is_finite() {
            self.camera_speed.clamp(CAMERA_SPEEDS.0, CAMERA_SPEEDS.1)
        } else {
            1.0
        };
        self
    }
}

/// The world's settings: the player's, or the defaults.
pub fn get(world: &World) -> Prefs {
    world
        .get_resource::<Prefs>()
        .map(|p| p.clone())
        .unwrap_or_default()
}

/// Changes the world's settings by `f`; [`keep`] writes them.
pub fn change(world: &mut World, f: impl FnOnce(&mut Prefs)) {
    let mut prefs = get(world);
    f(&mut prefs);
    world.insert_resource(prefs);
}

/// Writes the world's settings to the saved values, where the window keeps them ([`Kept`]).
pub fn keep(world: &World) {
    if world.get_resource::<Kept>().is_none() {
        return;
    }
    let prefs = get(world);
    match prefs.write(&mut gizmo::app::save::SaveData::open(GAME)) {
        Ok(()) => tracing::debug!(?prefs, "the player's settings are kept"),
        Err(e) => {
            tracing::warn!(%e, "the player's settings could not be kept: they last until the game closes")
        }
    }
}

#[cfg(test)]
mod tests;
