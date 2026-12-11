# CLAUDE.md

Guidance for Claude Code working in this repository.

## What this is

Sovereignty, a real-time strategy game on the Gizmo engine. The design document (link in
`docs/README.md`) says what the game is; `docs/yol-haritasi/` says in which order it is built. Work
follows the roadmap: one phase file at a time, its boxes ticked as work lands, no next phase before
its gate.

The engine is a path dependency on `../tools/Gizmo`. Engine work (`[MOTOR]` items) is done **in that
repository, under its own CLAUDE.md** — feature → regression test → demo with `--test` →
`docs/STATUS.md` and `docs/CAPABILITY_GAPS.md` — and only what the current phase needs.

## Language

Everything in this repository is English: code, comments, data, commit messages, docs. The roadmap
files under `docs/yol-haritasi/` are the owner's Turkish planning documents and stay as they are.
In-game text in other languages comes through localisation, never hard-coded strings.

## Gates (all must pass before a commit)

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release && env -u DISPLAY -u WAYLAND_DISPLAY ./target/release/sovereignty --test
```

Run `cargo fmt --all` before committing. The style is `rustfmt.toml`'s, as the engine's: the
defaults, 100 columns, `style_edition` pinned; a hand-laid table keeps its layout under
`#[rustfmt::skip]`. The whole tree was formatted in one commit, listed in `.git-blame-ignore-revs`;
`git config blame.ignoreRevsFile .git-blame-ignore-revs` once per clone makes `git blame` skip it.

`--test` plays headless and fails on its own checks **or on any error logged during the run**, by
the engine or the game. To look at a frame:
`GIZMO_SCREENSHOT=/path/frame.png GIZMO_SCREENSHOT_FRAME=120 GIZMO_SCREENSHOT_EXIT=1 ./target/release/sovereignty`.

The machine has ~13 GB RAM: `.cargo/config.toml` caps `jobs = 4` and `[profile.dev]` keeps
`codegen-units = 4`. Do not lift them.

## Architecture

Layers, each depending only on those above it (also in `src/lib.rs`):

| module | owns | may use |
|---|---|---|
| `grid` | the 2 m cell shared by placement, pathfinding and sight | — |
| `prefs` | the player's own settings, kept between runs: volumes, graphics quality, language, camera | — |
| `data` | balance values from `data/*.ron`, parsed and cross-checked | `grid` |
| `lang` | the player's language: the interface's words (`assets/locale/*.json`), the names of things | `data`, `prefs` |
| `sim` | fixed 20 Hz step, command queue, units, map, scenario | `grid`, `data` |
| `view` | what is drawn: unit views, camera, scene | the above, `sim` read-only |
| `sound` | what is heard: the battle where it happens (only where the viewer sees), the interface, the music, the units' voices | `prefs`, `data`, `sim` read-only, `view` |
| `ai` | the computer opponents: what they know (their own sight), what they pursue, their orders as commands | `grid`, `data`, `sim` read-only |
| `tutorial` | the tutorial mission: where the learner is, whether each step's goal holds, what to point at | `data`, `sim` read-only, `view` read-only |
| `control` | the player's orders (`gizmo::rts`, the command grid) → simulation commands | `sim`, `view`, `lang` |
| `hud` | what the player reads and clicks: the main menu, strip, selection panel, command grid, the tutorial's tips, the match's end and statistics | `prefs`, `sim` read-only, `view`, `control`, `lang`, `sound`, `tutorial` |
| `app` | engine loop, starting a match and taking it off the world for the menu | everything |

Rules that keep it that way:

- **`sim` never imports `view` or `app`, never touches render types**, and runs without a window.
  It will run on the authoritative server unchanged.
- **The simulation changes only through `CommandQueue`.** Input, AI and network all become
  `Command`s; nothing else writes simulation state. Same commands → same `sim::state_hash`.
- **Simulation identity is `UnitId`, never `Entity`.** Commands, replays and the network refer to
  `UnitId`; entities are local to one process.
- **No player-facing words in code.** What the player reads is a key in `assets/locale/en.json` and
  `tr.json` (`lang::text`), every key in both; the names and one-line descriptions of things are
  the data's, with their Turkish in `tr.json` (`lang::name`, `lang::described`). Words are written
  every frame, so a change of language shows at once. `--test` fails on a key no table has.
- **No balance number in code.** It goes in `data/` with its schema in `src/data/schema.rs`
  (`deny_unknown_fields`, so a typo is an error). A value the design document does not give yet is
  left out (`Option`) and noted, not invented.
- **Time is exact.** The clock accumulates integer nanoseconds; never sum frame times in `f32`.
- **Data reloads while the game runs, as a development tool.** `app::DataFiles` watches `data/`;
  a saved file reaches the simulation through `sim::replace_data` between two steps, outside the
  command queue — so never in a multiplayer or recorded match. A refused file keeps the last good
  data and shows its message.
- One job per module; when a file starts doing two things, split it.

## Art pipeline

You are also the team's artist. Models, rigs, renders and the atlas are made by the scripts in
`tools/blender/` (Blender 5.2, run headless) and generated images come from Artlist. Rules and
commands are in `docs/art/style-guide.md`. A model goes in only through
`tools/blender/export_glb.py` (it refuses anything that breaks the acceptance checklist) and is
looked at with `cargo run --release --bin preview -- <file.glb>`. Grey boxes are built with
`tools/blender/build_models.py`; `tools/blender/sheet.py` renders a set side by side. Look at every render you make before
calling it done, and say what is wrong with it.

## Logging

Through `tracing`, printed by the engine's console subscriber (`GIZMO_LOG` = `error` | `warn`
(default) | `info` | `debug` | `trace` | `off`). Do not install another subscriber: the engine's
counts errors, which is how `--test` fails on them.

| level | when | example |
|---|---|---|
| `error` | something is wrong and what was asked did not happen; fails `--test` | data file does not parse, a check in `--test` failed |
| `warn` | recovered, but someone should look | an order for another player's units, the clock dropping a backlog |
| `info` | lifecycle, a few lines per match | data loaded with counts, match started |
| `debug` | each decision worth replaying in your head | every command applied |
| `trace` | per step or per frame detail | — |

Every event carries structured fields (`step`, `player`, `unit`, counts) rather than values
formatted into the message, and the message says what happened in plain words.
