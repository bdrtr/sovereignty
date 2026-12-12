#!/usr/bin/env bash
# Builds a copy of the game to hand to a player: the release binary with the data and the assets
# it reads beside it (the game looks for them next to itself first: data::root).
#
#     tools/package.sh            → dist/sovereignty-<os>-<arch>/ and an archive of it
#                                   (.zip on Windows, .tar.gz elsewhere)
#
# Only what the game loads goes in: data/, the models, the interface's icons, drawings and the
# nations' motifs, the textures, the fonts with their licence, the sound effects and the music —
# not the Blender sources, the references or the docs. The interface's words are built into the
# binary (src/lang.rs). (The phone's and the browser's packs: src/bin/pack.rs.) Runs on Linux,
# macOS and Windows (Git Bash, as GitHub's runners have it: .github/workflows/release.yml).
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release

os="$(uname -s | tr '[:upper:]' '[:lower:]')"
case "$os" in
    mingw* | msys* | cygwin*) os=windows exe=.exe ;;
    *) exe= ;;
esac
arch="$(uname -m)"
case "$arch" in
    arm64) arch=aarch64 ;;
esac
name="sovereignty-$os-$arch"
out="dist/$name"
rm -rf "$out"
mkdir -p "$out"
cp "target/release/sovereignty$exe" "$out/"
cp -r data "$out/data"

# The shared models and every nation's own (assets/models/<nation>/).
mkdir -p "$out/assets/models"
for d in assets/models/*/; do cp -r "$d" "$out/assets/models/"; done
# The HUD: the icons, its drawings (the cog, the arrows), the nations' motifs — the sizes it draws.
for d in icons frame motifs; do
    mkdir -p "$out/assets/ui/$d"
    cp assets/ui/$d/*@64.png "$out/assets/ui/$d/"
done
# The nations' artworks behind the menus.
mkdir -p "$out/assets/ui/art"
cp assets/ui/art/*.jpg "$out/assets/ui/art/"
# The ground's and the roads' textures.
mkdir -p "$out/assets/textures"
cp assets/textures/*.png "$out/assets/textures/"
# Its two faces, with their licence.
mkdir -p "$out/assets/fonts"
cp assets/fonts/*.ttf assets/fonts/OFL.txt "$out/assets/fonts/"
# What is heard: the sound effects, each nation's music and, once recorded, its units' voices.
mkdir -p "$out/assets/audio/sfx"
cp assets/audio/sfx/*.ogg "$out/assets/audio/sfx/"
for d in assets/audio/music/*/; do
    nation="$(basename "$d")"
    mkdir -p "$out/assets/audio/music/$nation"
    cp "$d"*.ogg "$out/assets/audio/music/$nation/"
done
if [ -d assets/audio/voice ]; then
    cp -r assets/audio/voice "$out/assets/audio/voice"
fi
cp ASSETS-LICENSE CREDITS.md LICENSE-MIT LICENSE-APACHE "$out/"

cat > "$out/README.txt" <<'TXT'
Sovereignty — beta

Run sovereignty (sovereignty.exe on Windows) from this folder. The main menu's Tutorial teaches
the game in six chapters; F1 shows the controls in a match, F9 the settings.

Every match played to its end is kept as a replay, listed under the main menu's Replays.
Found a bug? https://github.com/bdrtr/sovereignty/issues — attach the match's replay.

The code is MIT or Apache-2.0 (LICENSE-MIT, LICENSE-APACHE); the assets are not free to reuse
(ASSETS-LICENSE).
TXT

if [ "$os" = windows ]; then
    (cd dist && 7z a -tzip "$name.zip" "$name" >/dev/null)
    echo "packaged $out ($(du -sh "$out" | cut -f1)), dist/$name.zip"
else
    tar -C dist -czf "dist/$name.tar.gz" "$name"
    echo "packaged $out ($(du -sh "$out" | cut -f1)), dist/$name.tar.gz"
fi
