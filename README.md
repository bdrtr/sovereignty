# Sovereignty

A real-time strategy game where four nations — Ottomans, Mongols, Byzantium and England — fight
for regions and sovereignty from the Middle Ages to the early Industrial Age (1000–1800), in
matches of 20–25 minutes. You win by holding ground, not only by destroying your rival: regions
earn Sovereignty Points, and roads, rails and sea lanes tie an empire together.

Sovereignty is free and open source, and it is the showcase of the [Gizmo](https://github.com/bdrtr/Gizmo)
engine: ships that float on the engine's own physics, walls that shatter, deterministic replays, a
3D scene in the browser. It is planned for PC (Windows, Linux, macOS), Android and the web.

![A battle on the steppe, a village at work, a fleet going down, a wall breached, a locomotive, and the village as its player sees it: the engine's showcase](docs/art/showcase.jpg)

**Status:** in development, not yet released — phase 7 of the roadmap's 8 (content, the Industrial
Age, polish). Five ages, four nations, five maps, a tutorial, computer opponents at four
difficulties, replays, Turkish and English are in; multiplayer is the phase after. The design and
the roadmap are in [`docs/`](docs/README.md).

Found a bug? [Open an issue](https://github.com/bdrtr/sovereignty/issues/new/choose) and attach
the match's replay: a match is its orders played again, so the replay shows exactly what you saw.

## Building

The engine is a path dependency on a checkout beside this repository:

```
~/Documents/
├── sovereignty/      ← this repository
└── tools/Gizmo/      ← https://github.com/bdrtr/Gizmo
```

```bash
cargo run --release              # the game
cargo run --release -- --test    # plays headless and exits 0 or 1 (what CI runs)
cargo test                       # unit tests
cargo fmt --all                  # the code's layout (rustfmt.toml; CI checks it)
```

Logging goes to stderr; `GIZMO_LOG=info` (or `debug`, `trace`) shows more, `GIZMO_LOG=off` none.
Balance values live in [`data/`](data) as RON files; `SOVEREIGNTY_DATA=<dir>` loads another copy.

For Android (`aarch64`), with the Android SDK and NDK where Android Studio puts them,
`rustup target add aarch64-linux-android` and `cargo install cargo-apk`:

```bash
tools/android-apk.sh             # → target/release/apk/sovereignty.apk (the game's files packed in)
tools/android-apk.sh run         # build, install on the phone adb sees, start it
adb logcat -s sovereignty        # its log
```

For the browser (WebGPU), with `rustup target add wasm32-unknown-unknown` (the build installs the
`wasm-bindgen` it needs under `target/tools` if the one on PATH is another version):

```bash
tools/web-build.sh               # → target/web: the page, the module, the game's files packed
tools/web-build.sh serve         # build, then serve it at http://localhost:8080
node tools/web-shot.mjs http://localhost:8080/ shot.png --click 640 632 --after 15
                                 # a headless Chrome's picture of it (--firefox: Firefox's),
                                 # its console printed
```

On a server, `target/web` is served as it is; [`tools/web-nginx.conf`](tools/web-nginx.conf) is an
nginx block with what it needs (the compressed copies, the `.wasm` type, caching).

Linux needs `libasound2-dev libudev-dev pkg-config libwayland-dev libxkbcommon-dev` (Debian/Ubuntu
names). Game assets are stored with [Git LFS](https://git-lfs.com): run `git lfs install` once.

## License

Two licenses cover two different things:

- **Code** (`src/`, `data/`, build files): MIT or Apache-2.0, at your option — see
  [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
- **Assets** (`assets/`: models, textures, animations, icons, music, sounds): all rights reserved —
  see [`ASSETS-LICENSE`](ASSETS-LICENSE). A fork must bring its own.
