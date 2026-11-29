//! `sovereignty --bench`: the window, with about 150 units walking and fighting, and its frame
//! times measured (roadmap, core prototype: "measure the frame rate with 150 units"). Each player
//! starts with [`VILLAGERS`] villagers, and a wave of [`WAVE`] units comes at the first player at
//! second 5; after 10 s of warm-up, 50 s of frames are taken and reported, and the window closes.
//!
//! The match is the repository's data with those two rules changed, in a temporary copy.

use std::path::PathBuf;

use crate::app;

const VILLAGERS: usize = 38;
/// The wave: militia, archers, light cavalry.
const WAVE: [(&str, u32); 3] = [("militia", 40), ("archer", 20), ("light_cavalry", 15)];
const WARMUP_S: f32 = 10.0;
const MEASURE_S: f32 = 50.0;

/// Runs the measurement; the report is printed.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let dir = bench_data()?;
    let files = app::load_data_from(&dir)?;
    let result = app::run_window(files, Some(app::FrameStats::new(WARMUP_S, MEASURE_S)));
    let _ = std::fs::remove_dir_all(&dir);
    result
}

/// A copy of `data/` with the bench's start and wave.
fn bench_data() -> std::io::Result<PathBuf> {
    let from = crate::data::default_dir();
    let to = std::env::temp_dir().join(format!("sovereignty-bench-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&to);
    std::fs::create_dir_all(to.join("nations"))?;
    for entry in std::fs::read_dir(&from)? {
        let path = entry?.path();
        if path.is_file() {
            std::fs::copy(&path, to.join(path.file_name().expect("a file has a name")))?;
        }
    }
    for entry in std::fs::read_dir(from.join("nations"))? {
        let path = entry?.path();
        std::fs::copy(&path, to.join("nations").join(path.file_name().expect("a file has a name")))?;
    }
    let rules = to.join("match.ron");
    let text = std::fs::read_to_string(&rules)?;
    let bad = || std::io::Error::new(std::io::ErrorKind::InvalidData, "match.ron is not as the bench expects");
    let start = text.find("start_units:").ok_or_else(bad)?;
    let start_end = start + text[start..].find(']').ok_or_else(bad)? + 1;
    let waves = text.find("waves: [").ok_or_else(bad)?;
    let waves_end = waves + text[waves..].find("\n    ],").ok_or_else(bad)? + 7;
    let villagers = vec!["\"villager\""; VILLAGERS].join(", ");
    let wave = WAVE.iter().map(|(u, n)| format!("(\"{u}\", {n})")).collect::<Vec<_>>().join(", ");
    let text = format!(
        "{}start_units: [{villagers}]{}waves: [(at: 5, units: [{wave}])],{}",
        &text[..start],
        &text[start_end..waves],
        &text[waves_end..]
    );
    std::fs::write(&rules, text)?;
    Ok(to)
}
