#!/usr/bin/env bash
# Builds a copy of the game to hand to a player: the release binary with the data and the assets
# it reads beside it (the game looks for them next to itself first: data::root).
#
#     tools/package.sh            → dist/sovereignty-<os>-<arch>/ and a .tar.gz of it
#
# Only what the game loads goes in: data/, the models, the interface icons, the textures — not the
# Blender sources, the references or the docs. (The phone's and the browser's packs: src/bin/pack.rs.)
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release
name="sovereignty-$(uname -s | tr '[:upper:]' '[:lower:]')-$(uname -m)"
out="dist/$name"
rm -rf "$out"
mkdir -p "$out/assets/models" "$out/assets/ui"
cp target/release/sovereignty "$out/"
cp -r data "$out/data"
# The shared models and every nation's own (assets/models/<nation>/).
for d in assets/models/*/; do cp -r "$d" "$out/assets/models/"; done
mkdir -p "$out/assets/ui/icons"
cp assets/ui/icons/*.png "$out/assets/ui/icons/"
# The ground's and the roads' textures.
mkdir -p "$out/assets/textures"
cp assets/textures/*.png "$out/assets/textures/"
# The HUD's brass fittings and its two faces, with their licence.
mkdir -p "$out/assets/ui/frame" "$out/assets/fonts"
cp assets/ui/frame/*.png "$out/assets/ui/frame/"
cp assets/fonts/*.ttf assets/fonts/OFL.txt "$out/assets/fonts/"
cp ASSETS-LICENSE "$out/" 2>/dev/null || true
cat > "$out/README.txt" <<'TXT'
Sovereignty — playtest build

Run ./sovereignty (from this folder). F1 shows the controls.
Raids come at the times along the top of the screen; lose your town center and you lose.
TXT
tar -C dist -czf "dist/$name.tar.gz" "$name"
echo "packaged $out ($(du -sh "$out" | cut -f1)), dist/$name.tar.gz"
