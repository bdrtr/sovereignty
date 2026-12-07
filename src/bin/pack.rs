//! `pack [out]` writes the game's files as asset packs for a phone and the browser, where there is
//! no folder beside the game to read them from: `data.pak` (the balance data, `data/`) and
//! `assets.pak` (the models, the interface's images, the fonts, the ground and road textures —
//! what the game loads, not the Blender sources or the references), into `out` (`target/pack`
//! without). The game mounts them at the start (`gizmo::core::vfs`) and reads every file at the
//! path it has in the repository. `tools/android-apk.sh` runs it before it builds the APK.

use std::path::{Path, PathBuf};

fn main() {
    let root = sovereignty::data::root();
    let out = std::env::args().nth(1).map_or_else(|| root.join("target/pack"), PathBuf::from);
    if let Err(e) = write(&root, &out) {
        eprintln!("pack: {e}");
        std::process::exit(1);
    }
}

fn write(root: &Path, out: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(out)?;
    for (name, dir, keep) in [("data.pak", "data", is_data as fn(&str) -> bool), ("assets.pak", "assets", is_shipped)] {
        let path = out.join(name);
        let mut file = std::io::BufWriter::new(std::fs::File::create(&path)?);
        let files = gizmo::core::vfs::write_pack_where(&root.join(dir), dir, &mut file, keep)?;
        std::io::Write::flush(&mut file)?;
        let size = std::fs::metadata(&path)?.len();
        println!("{}: {files} files, {:.1} MB", path.display(), size as f64 / 1_048_576.0);
    }
    Ok(())
}

/// A file of `data/` the game reads (by its path in `data/`).
fn is_data(rel: &str) -> bool {
    rel.ends_with(".ron")
}

/// A file of `assets/` the game loads (by its path in `assets/`): every model, the 64-pixel icons
/// and the HUD's fittings (the sizes it draws), the fonts with their licence, the textures.
fn is_shipped(rel: &str) -> bool {
    let (dir, file) = rel.rsplit_once('/').unwrap_or(("", rel));
    match dir {
        "ui/icons" | "ui/frame" => file.ends_with("@64.png"),
        "textures" => file.ends_with(".png"),
        "fonts" => file.ends_with(".ttf") || file == "OFL.txt",
        _ => dir.starts_with("models/") && file.ends_with(".glb"),
    }
}

#[cfg(test)]
mod tests {
    use super::{is_data, is_shipped};

    #[test]
    fn only_what_the_game_loads_is_packed() {
        for kept in ["models/blockout/tree_2.glb", "models/ottoman/house_lod1.glb", "ui/icons/farm@64.png", "ui/frame/corner@64.png", "fonts/NotoSerif-Bold.ttf", "fonts/OFL.txt", "textures/road_rail.png"] {
            assert!(is_shipped(kept), "{kept} is packed");
        }
        for left in ["source/house.blend", "reference/castle.jpg", "ui/icons/farm.png", "ui/frame/corner.svg", "ui/motifs/knot.png", "audio/horn.ogg", "models/ottoman/notes.txt"] {
            assert!(!is_shipped(left), "{left} is left out");
        }
        assert!(is_data("nations/ottoman.ron") && !is_data("README.md"));
    }
}
