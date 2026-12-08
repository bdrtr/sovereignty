//! Sovereignty — a real-time strategy game of regions and sovereignty, from the Middle Ages to the
//! early Industrial Age, built on the Gizmo engine.
//!
//! Layers, each depending only on the ones before it:
//!
//! | module | owns | may use |
//! |---|---|---|
//! | [`grid`] | the 2 m cell every system shares | — |
//! | [`prefs`] | the player's own settings, kept between runs: volumes, graphics, language, camera | — |
//! | [`data`] | balance values read from `data/*.ron` | `grid` |
//! | [`lang`] | the player's language: the interface's words, the names of things | `data`, `prefs` |
//! | [`sim`] | the fixed-step simulation and its command queue | `grid`, `data` |
//! | [`view`] | what is drawn: unit views, camera, scene | `grid`, `prefs`, `data`, `sim` (read only) |
//! | [`sound`] | what is heard: the battle where it happens, the interface, the music | `prefs`, `data`, `sim` (read only), `view` |
//! | [`ai`] | the computer opponents: what they know, what they pursue, their orders as simulation commands | `grid`, `data`, `sim` (read only) |
//! | [`tutorial`] | the tutorial mission: where the learner is, whether each step's goal holds, what to point at | `data`, `sim` (read only), `view` (read only) |
//! | [`control`] | the player's orders (from `gizmo::rts` and the command grid) as simulation commands | `sim`, `view`, `lang` |
//! | [`hud`] | what the player reads and clicks over the game: the main menu, strip, selection panel, command grid, the tutorial's tips, the match's end and statistics | `prefs`, `sim` (read only), `view`, `control`, `lang`, `sound`, `tutorial` |
//! | [`app`] | the engine loop, starting a match and taking it off the world for the menu | all of the above |
//! | [`selftest`], [`mod@bench`], [`night`] | `--test`, `--bench` and `--night`: playing and measuring the game | all of the above |
//!
//! The simulation never reaches into presentation, so it runs unchanged headless, in tests and
//! later on the authoritative server.
//!
//! These pages are the team's own: read with the private items in
//! (`cargo doc --no-deps --document-private-items`), so a module's notes may name what it keeps to
//! itself.
#![allow(rustdoc::private_intra_doc_links)]

pub mod ai;
pub mod app;
pub mod bench;
pub mod control;
pub mod data;
pub mod grid;
pub mod hud;
pub mod lang;
pub mod night;
pub mod prefs;
pub mod selftest;
pub mod sim;
pub mod sound;
pub mod tutorial;
pub mod view;
