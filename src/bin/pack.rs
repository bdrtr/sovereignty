//! `pack [out]` writes the game's files as asset packs for a phone and the browser, where there is
//! no folder beside the game to read them from — what the game loads, not the Blender sources or
//! the references — into `out` (`target/pack` without):
//!
//! - `data.pak`: the balance data, `data/`;
//! - `assets.pak`: the interface's images and the nations' artworks, the fonts, the ground and
//!   road textures, the sound effects and the units' voices — what the match settings need, and
//!   the battle's sounds (a quarter of a megabyte) and the voices (about one);
//! - `models.pak`: the models, most of the bytes, which a browser downloads while the match settings
//!   are open (`web/index.html`);
//! - `music.pak`: the nations' music, which a browser downloads last, with the match under way if
//!   need be: the music starts when it is there (`sovereignty::sound`).
//!
//! The game mounts them (`gizmo::core::vfs`) and reads every file at the path it has in the
//! repository. `tools/android-apk.sh` and `tools/web-build.sh` run it.

use std::path::{Path, PathBuf};

fn main() {
    let root = sovereignty::data::root();
    let out = std::env::args()
        .nth(1)
        .map_or_else(|| root.join("target/pack"), PathBuf::from);
    if let Err(e) = write(&root, &out) {
        eprintln!("pack: {e}");
        std::process::exit(1);
    }
}

fn write(root: &Path, out: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(out)?;
    let packs = [
        ("data.pak", "data", is_data as fn(&str) -> bool),
        ("assets.pak", "assets", is_shipped),
        ("models.pak", "assets/models", is_model),
        ("music.pak", "assets/audio/music", is_music),
    ];
    for (name, dir, keep) in packs {
        let path = out.join(name);
        let mut file = std::io::BufWriter::new(std::fs::File::create(&path)?);
        let files = gizmo::core::vfs::write_pack_where(&root.join(dir), dir, &mut file, keep)?;
        std::io::Write::flush(&mut file)?;
        let size = std::fs::metadata(&path)?.len();
        println!(
            "{}: {files} files, {:.1} MB",
            path.display(),
            size as f64 / 1_048_576.0
        );
    }
    Ok(())
}

/// A file of `data/` the game reads (by its path in `data/`).
fn is_data(rel: &str) -> bool {
    rel.ends_with(".ron")
}

/// A file of `assets/` the game loads, but for the models and the music (by its path in
/// `assets/`): the 64-pixel icons, the HUD's drawings (the cog, the arrows) and the nations' motifs
/// (the sizes it draws), the nations' artworks behind the menus, the fonts with their licence, the
/// textures, the sound effects and the units' voices.
fn is_shipped(rel: &str) -> bool {
    let (dir, file) = rel.rsplit_once('/').unwrap_or(("", rel));
    match dir {
        "ui/icons" | "ui/frame" | "ui/motifs" => file.ends_with("@64.png"),
        "ui/art" => file.ends_with(".jpg"),
        "textures" => file.ends_with(".png"),
        "fonts" => file.ends_with(".ttf") || file == "OFL.txt",
        "audio/sfx" => file.ends_with(".ogg"),
        _ if dir.starts_with("audio/voice/") => file.ends_with(".ogg"),
        _ => false,
    }
}

/// A model the game loads (by its path in `assets/models/`): a nation's or the shared ones.
fn is_model(rel: &str) -> bool {
    rel.contains('/') && rel.ends_with(".glb")
}

/// A theme of a nation's music (by its path in `assets/audio/music/`).
fn is_music(rel: &str) -> bool {
    rel.contains('/') && rel.ends_with(".ogg")
}

#[cfg(test)]
mod tests {
    use super::{is_data, is_model, is_music, is_shipped};

    #[test]
    fn only_what_the_game_loads_is_packed() {
        for kept in [
            "ui/icons/farm@64.png",
            "ui/frame/settings@64.png",
            "ui/motifs/ottoman@64.png",
            "ui/art/ottoman.jpg",
            "fonts/NotoSans-Bold.ttf",
            "fonts/OFL.txt",
            "textures/road_rail.png",
            "audio/sfx/clash_1.ogg",
            "audio/voice/ottoman/rider_sent_1.ogg",
        ] {
            assert!(is_shipped(kept), "{kept} is packed");
        }
        for left in [
            "source/house.blend",
            "reference/castle.jpg",
            "ui/icons/farm.png",
            "ui/frame/settings.svg",
            "ui/motifs/knot.png",
            "audio/horn.ogg",
            "audio/music/ottoman/start.ogg",
            "models/blockout/tree_2.glb",
        ] {
            assert!(!is_shipped(left), "{left} is left out of assets.pak");
        }
        // The models' pack, by their paths in `assets/models/`.
        for kept in ["blockout/tree_2.glb", "ottoman/house_lod1.glb"] {
            assert!(is_model(kept), "{kept} is packed");
        }
        for left in ["ottoman/notes.txt", "README.md", "loose.glb"] {
            assert!(!is_model(left), "{left} is left out of models.pak");
        }
        assert!(is_music("ottoman/start.ogg") && !is_music("ottoman/start.mp3"));
        assert!(is_data("nations/ottoman.ron") && !is_data("README.md"));
    }
}
