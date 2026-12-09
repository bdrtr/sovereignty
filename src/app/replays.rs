//! Replays kept on disk: a match's recording ([`crate::sim::replay`]) written to the player's
//! replay folder when the match ends, listed on the main menu ([`list`]), and one read back to be
//! watched (from the menu, or `sovereignty --replay`).
//!
//! The folder is `replays/` beside the game's saved values (`gizmo::app::save`: on Linux
//! `~/.local/share/sovereignty/replays/`). Only a window on the desktop keeps replays — the
//! headless test and the bench play matches nobody asked to keep, and the browser and the phone
//! have no folder of the player's to write to yet.

use std::path::{Path, PathBuf};

use gizmo::prelude::*;

use crate::hud;
use crate::sim::replay::{self, MatchReplay};
use crate::sim::Outcome;

/// Where this window keeps its matches' replays (a resource).
pub struct ReplayFolder(pub PathBuf);

/// The player's replay folder, where the platform has one.
pub fn folder() -> Option<PathBuf> {
    #[cfg(any(target_arch = "wasm32", target_os = "android"))]
    {
        None
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        let save = gizmo::app::save::SaveData::open("sovereignty");
        save.path()
            .and_then(Path::parent)
            .map(|dir| dir.join("replays"))
    }
}

/// Once the match has a winner: its recording ended and written to the folder, and the HUD told
/// where. Nothing without a folder or a recording.
pub fn keep(world: &mut World) {
    if !world
        .get_resource::<Outcome>()
        .is_some_and(|o| o.winner.is_some())
    {
        return;
    }
    let Some(dir) = world.get_resource::<ReplayFolder>().map(|f| f.0.clone()) else {
        return;
    };
    let Some(replay) = replay::finish(world) else {
        return;
    };
    let path = dir.join(file_name(gizmo::core::time::unix_time() as u64, &replay));
    let written = replay::to_text(&replay)
        .map_err(|e| e.to_string())
        .and_then(|text| {
            std::fs::create_dir_all(&dir)
                .and_then(|()| std::fs::write(&path, text))
                .map_err(|e| e.to_string())
        });
    match written {
        Ok(()) => {
            tracing::info!(path = %path.display(), steps = replay.last_step, commands = replay.commands.len(), "the match's replay was kept");
            let name = path
                .file_name()
                .map_or(String::new(), |n| n.to_string_lossy().into_owned());
            let words = crate::lang::text_with(
                world,
                "replay.kept",
                &[("name", &name), ("folder", &homely(&dir))],
            );
            hud::show_replay_kept(world, &words);
        }
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "the match's replay could not be written");
            let words = crate::lang::text(world, "replay.not_kept");
            hud::show_replay_kept(world, &words);
        }
    }
}

/// `dir` with the home folder written `~`, as a player reads it.
fn homely(dir: &Path) -> String {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    match home.as_deref().and_then(|h| dir.strip_prefix(h).ok()) {
        Some(rest) => format!("~/{}/", rest.display()),
        None => format!("{}/", dir.display()),
    }
}

/// The replays kept in `dir`, newest first, at most `most`, as the main menu lists them. A file
/// that cannot be read is passed over, and warned of.
pub fn list(dir: &Path, most: usize) -> Vec<hud::main_menu::KeptReplay> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|d| {
            d.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "ron"))
                .collect()
        })
        .unwrap_or_default();
    // (named by when they ended: the newest last)
    paths.sort();
    paths
        .into_iter()
        .rev()
        .filter_map(|path| match load(&path) {
            Ok(replay) => Some(hud::main_menu::KeptReplay {
                when: when(&path),
                map: replay
                    .header
                    .scenario
                    .map
                    .template
                    .as_deref()
                    .map(str::to_owned),
                nations: replay
                    .header
                    .scenario
                    .players
                    .iter()
                    .map(|p| p.nation.clone())
                    .collect(),
                steps: replay.last_step,
                path,
            }),
            Err(error) => {
                tracing::warn!(%error, "a kept replay cannot be read: the menu leaves it out");
                None
            }
        })
        .take(most)
        .collect()
}

/// When a replay's match ended, from its file's name ([`file_name`]): `2026-12-08 14:30 UTC`; the
/// name itself if it is not one of ours.
fn when(path: &Path) -> String {
    let stem = path
        .file_stem()
        .map_or(String::new(), |s| s.to_string_lossy().into_owned());
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    match (stem.get(..10), stem.get(11..13), stem.get(13..15)) {
        (Some(date), Some(hour), Some(minute))
            if digits(&date.replace('-', "")) && digits(hour) && digits(minute) =>
        {
            format!("{date} {hour}:{minute} UTC")
        }
        _ => stem,
    }
}

/// The replay at `path`.
pub fn load(path: &Path) -> Result<MatchReplay, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    replay::from_text(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// A replay's file name: when it ended, in UTC, and its map — `2026-12-08-1430-plateau.ron`.
fn file_name(unix: u64, replay: &MatchReplay) -> String {
    let (year, month, day) = civil(unix / 86_400);
    let (hour, minute) = (unix % 86_400 / 3_600, unix % 3_600 / 60);
    let map = replay
        .header
        .scenario
        .map
        .template
        .as_deref()
        .unwrap_or("test");
    format!("{year:04}-{month:02}-{day:02}-{hour:02}{minute:02}-{map}.ron")
}

/// The date `days` after 1970-01-01 (Howard Hinnant's `civil_from_days`).
fn civil(days: u64) -> (i64, u64, u64) {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe as i64 + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replay_is_named_by_when_it_ended_and_its_map() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(11_016), (2000, 2, 29));
        // 2026-12-08 14:30 UTC.
        let unix = 1_796_740_200;
        let mut replay = MatchReplay::new(replay::Header {
            game: "0".into(),
            data: 0,
            scenario: crate::sim::Scenario::test_duel(),
            viewer: crate::sim::PlayerId(0),
        });
        assert_eq!(file_name(unix, &replay), "2026-12-08-1430-test.ron");
        replay.header.scenario.map.template = Some("plateau".into());
        assert_eq!(file_name(unix, &replay), "2026-12-08-1430-plateau.ron");
        assert_eq!(
            when(Path::new("/r/2026-12-08-1430-plateau.ron")),
            "2026-12-08 14:30 UTC"
        );
        assert_eq!(when(Path::new("/r/mine.ron")), "mine");
    }

    #[test]
    fn the_menu_lists_the_kept_replays_newest_first_and_passes_over_one_it_cannot_read() {
        let dir = std::env::temp_dir().join(format!("sovereignty-replays-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let replay = MatchReplay::new(replay::Header {
            game: "0".into(),
            data: 0,
            scenario: crate::sim::Scenario::test_duel(),
            viewer: crate::sim::PlayerId(0),
        });
        let text = replay::to_text(&replay).unwrap();
        for name in ["2026-12-07-0900-test.ron", "2026-12-08-1430-test.ron"] {
            std::fs::write(dir.join(name), &text).unwrap();
        }
        std::fs::write(dir.join("2026-12-09-1000-test.ron"), "not a replay").unwrap();
        std::fs::write(dir.join("notes.txt"), "not listed").unwrap();
        let listed = list(&dir, 8);
        std::fs::remove_dir_all(&dir).ok();
        let when: Vec<&str> = listed.iter().map(|k| k.when.as_str()).collect();
        assert_eq!(when, ["2026-12-08 14:30 UTC", "2026-12-07 09:00 UTC"]);
        assert_eq!(listed[0].nations.len(), 2);
        assert_eq!(listed[0].map, None, "a test map has no template");
    }
}
