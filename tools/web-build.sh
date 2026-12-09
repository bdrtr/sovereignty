#!/usr/bin/env bash
# Builds the browser version (`web/`) into `target/web`: the page, the WebAssembly module with its
# JavaScript glue (`pkg/`), the game's files as the packs the phone carries (`cargo run --release
# --bin pack`) and `files.json`, which the page reads to show its progress — the models marked to
# come later, while the match settings are open. With `serve`, serves the folder at
# http://localhost:8080 (any static server does; the browser needs WebGPU).
#
# Every file also goes in compressed beside itself, `.br` and `.gz`, for a server that sends those
# as they are (nginx's `brotli_static` and `gzip_static`): brotli with a 16 MB window, which finds
# the palette atlas every model embeds again in the models before it — the packs are 81 MB, 5 MB so
# (docs/perf.md, "The browser's download").
#
# `wasm-bindgen` must be the version `Cargo.lock` resolves; when the one on PATH is not, the right
# one is installed under `target/tools` (once), so the engine's own, which may differ, stays as it is.
# One-time setup: `rustup target add wasm32-unknown-unknown`.
#
#   tools/web-build.sh          → target/web
#   tools/web-build.sh serve    # build, then serve it
set -euo pipefail
cd "$(dirname "$0")/.."
out=target/web

version="$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"$/\1/p')"
bindgen=wasm-bindgen
if [ "$(wasm-bindgen --version 2>/dev/null | cut -d' ' -f2)" != "$version" ]; then
    bindgen="target/tools/wasm-bindgen-$version/bin/wasm-bindgen"
    if [ ! -x "$bindgen" ]; then
        echo "web-build: installing wasm-bindgen-cli $version into target/tools (once)"
        cargo install wasm-bindgen-cli --version "$version" --locked --root "target/tools/wasm-bindgen-$version"
    fi
fi

cargo run --release --bin pack
cargo build -p sovereignty-web --target wasm32-unknown-unknown --profile web
rm -rf "$out"
mkdir -p "$out"
# The functions' names stay in (5 MB, 0.24 MB of the download): a panic's trace names them.
"$bindgen" --target web --no-typescript --out-dir "$out/pkg" target/wasm32-unknown-unknown/web/sovereignty_web.wasm
cp web/index.html web/favicon.png "$out/"
cp target/pack/data.pak target/pack/assets.pak target/pack/models.pak "$out/"

# The module first: the page starts it with the first file it downloaded.
size() { stat -c %s "$1"; }
stamp="$(date +%s)"
cat > "$out/files.json" <<JSON
{
  "version": "$stamp",
  "files": [
    { "name": "pkg/sovereignty_web_bg.wasm", "bytes": $(size "$out/pkg/sovereignty_web_bg.wasm") },
    { "name": "data.pak", "bytes": $(size "$out/data.pak") },
    { "name": "assets.pak", "bytes": $(size "$out/assets.pak") },
    { "name": "models.pak", "bytes": $(size "$out/models.pak"), "later": true }
  ]
}
JSON
for file in "$out"/index.html "$out"/files.json "$out"/pkg/* "$out"/*.pak; do
    brotli -q 11 -w 24 -f -o "$file.br" "$file"
    gzip -9 -k -f "$file"
done
du -h "$out"/pkg/*.wasm* "$out"/*.pak* | sort -h

if [ "${1:-}" = "serve" ]; then
    echo "web-build: http://localhost:8080"
    python3 -m http.server -d "$out" 8080
fi
