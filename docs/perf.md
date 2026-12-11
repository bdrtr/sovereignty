# Performance

Measured with `cargo run --release -- --bench`: the window, with each player starting with 38
villagers and a wave of 75 units (40 militia, 20 archers, 15 light cavalry) coming at the first player
at second 5 — walking 136 m, then fighting. After 10 s of warm-up, 50 s of frames are taken
(`src/bench.rs`, `app::FrameStats`).

| date | units (most / mean / least) | fps (mean) | frame: mean / 95th percentile / worst | machine |
|---|---|---|---|---|
| 2026-11-29 | 151 / 138 / 113 | 128 | 7.8 / 15.0 / 22–25 ms | 16 threads; GeForce RTX 3050 Laptop + Radeon (HawkPoint) integrated; Linux, two runs |
| 2026-11-29 | 151 / 138 / 113 | 138–141 | 7.1–7.3 / 9.4–10.5 / 18–23 ms | the same; with hit sparks and arrow trails, and units' replans spread by their own ids (below); two runs |
| 2026-11-29 | 151 / 140 / 113 | 90 | 11.2 / 16.5 / 50 ms | the same; units drawn as their skinned, animated models (`view/models.rs`); one run — two more were held at exactly 60 fps (3000 frames in 50 s) by the display's sync, the window being behind others, and measure nothing |
| 2026-11-29 | 151 / 138 / 113 | 128–140 | 7.2–7.8 / 9.0–10.6 / 16–17 ms | the same; buildings and resource nodes drawn as their models too, the scout as its own; two runs back to back |
| 2026-11-30 | 151 / 136 / 113 | 135–136 | 7.3–7.4 / 8.9–9.1 / 14.5–15.3 ms | the same, at the end of phase 2: flow fields and formations, the Ottoman buildings and their damage states, farms, roads and the logistics step; two runs back to back. No frame over 16.7 ms |

Placeholder boxes, no models yet; the phase 1 gate's "150 units" (roadmap) is met at 60 fps with room
on this machine. The worst frames (over 16.7 ms) are rare and not yet looked into: the route searches
a whole wave asks for on one step are the first suspect (the engine spreads replans, not the first
search).

The second row is faster though it draws more: units' route replans had been spread over the replan
interval by their *entity* ids, and units trained one after another at one door have consecutive
ones — with effects taking ids in between, or not, the spread came out differently from run to run.
They are now spread by their simulation ids (`gizmo_ai::NavAgent::with_phase_key`), which is also
what made the simulation independent of the view's entities.

That 90 was not the models' cost: the next row, with every object drawn as its model, measured 128
and 140 fps. Runs on this desktop swing with what else is on the screen — read a single run as a
rough figure, and compare runs made back to back. The worst frames come as units are trained or a
wave arrives, a model being built on the first frame it is drawn.

**Where the worst frames come from** (2026-11-30, every frame over 20 ms of a bench logged with the
models built in it): the match's first drawn frame, building 154 models (49 ms), and the bench's
75-unit wave arriving (36.5 ms) — about 0.45 ms a model, its entities and its skeleton made in one
frame. Three other frames passed 20 ms in 50 s. The game's own waves are 3 to 9 units (1.5–4 ms) and
a trained unit is one; nothing to do yet. If waves grow, the engine's model building could be spread
over a few frames.

## About 600 units, no window (phase 4's crowd)

`cargo run --release -- --bench 600 --headless`: every count of the bench scaled to about 600 units,
drawn on the GPU at 1600 × 900 into a texture nobody sees (`gizmo::simple::GpuFrames`). Its frames
are serial — the game, the sync point, recording the draw, waiting for the GPU — so a frame is the
sum of its parts, longer than a window's, which overlaps the draw with the next update. The wave
takes the first player's town center at 0:24, after which about 450 units stay. Same machine, the
draw on the Radeon 780M; runs back to back.

| date | units (most / mean) | fps | frame: mean / 95th / worst | posing skeletons | recording the draw | the GPU | notes |
|---|---|---|---|---|---|---|---|
| 2026-12-01 | 586 / 462 | 43 | 23.5 / 32.0 / 54.1 ms | 2.9 ms | 3.7 ms | 8.7 ms | every skeleton posed on the CPU (with the engine's `animation_lod`), each unit its own draw |
| 2026-12-01 | 586 / 462 | 49–57 | 17.6–20.4 / 23.0–29.7 / 34–41 ms | 0.3 ms | 2.1–2.6 ms | 7.0–8.0 ms | units as crowds (Gizmo's `CrowdAnimation`, `view/models.rs`): each model's clips baked once, its units posed from the bake on the GPU, a kind in one draw; two runs |

Posing is no longer a cost. What is left of the frame is the GPU's full-screen passes (haze, SSAO,
lighting, TAA, about 1 ms each at this size, as much at 150 units as at 600), the simulation
(2.1–2.3 ms) and the engine's sync point (3.3–3.9 ms).

## 600 units and 30 ships, in the window (phase 4's gate)

`cargo run --release -- --bench 600 --ships 30`: the 600-unit bench on the coast map, each player
also starting with 15 galleys afloat before their base (`start_ships`), the second player's fleet
sent at the first's at second 5 (through the command queue). A wave of hundreds now forms a block as
near square as rows of four allow: in rows of four it ran 150 m out, into the sea and off the map,
and 32 of its units found no route (`sim::waves`). Same machine, two runs back to back.

| date | units (most / mean / least) | fps (mean) | frame: mean / 95th / worst | simulation | the engine |
|---|---|---|---|---|---|
| 2026-12-06 | 604 / 510–514 / 478 | 97–101 | 9.9–10.3 / 20.8–21.3 / 50 ms | 2.5–2.7 ms | 4.6 ms |

Without a window (`--headless`, serial frames on the integrated Radeon) the same match is 42 fps,
23.7 ms a frame: the GPU 9.2 ms (haze 1.7, shadow maps 1.5, SSAO 1.3), the sync point 4.1, the
simulation 4.3. The gate's 60 fps holds on average with room; about one frame in twenty is still
over 16.7 ms and the worst reach 50 ms — as before, most likely a wave's route searches and models
built on their first frame. Not looked into yet: the performance plan's optimisation starts with the
stress scene in CI (phase 5).


## The simulation's step, alone (phase 6)

`cargo run --release -- --bench 400 --sim`: the bench's match with nothing drawn and no window,
10 s of steps, then 1000 steps (50 s) each timed by the wall clock (`bench::run_sim`). The design
document's budget is a step of 4 ms on PC, 8 ms on Android. The report ends with the match's
`state_hash`: an optimisation that should change nothing must leave it as it was. Same machine.

| date | units | step: mean / median / 95th / worst | state hash | what changed |
|---|---|---|---|---|
| 2026-12-08 | 151 | 2.04 / 1.95 / 2.68 / 6.1 ms | `bfaf9030f19c75e4` | — |
| 2026-12-08 | 401 | 7.99 / 7.61 / 9.79 / 22.3 ms | `be9ce1f3cf2b52a4` | — |
| 2026-12-08 | 600 | 14.90 / 14.76 / 18.65 / 28.2 ms | — | — |
| 2026-12-08 | 151 | 0.93 / 0.88 / 1.26 / 5.2 ms | `bfaf9030f19c75e4` | combat's numbers once a step per kind and player, buildings listed |
| 2026-12-08 | 401 | 2.16 / 1.91 / 2.91 / 15.4 ms | `be9ce1f3cf2b52a4` | the same |
| 2026-12-08 | 600 | 3.26 / 2.87 / 7.08 / 16.3 ms | `6b390faeb74eba83` | the same |

The step grew faster than the units: 400 took four times 150. Timed part by part, combat was 5.7 of
its 7.9 ms, and of combat, 3.5 ms went on every fighter working out its own numbers every step —
its kind's definition cloned whole, its tags gathered as strings twice, its owner's research looked
up six times — and 1.8 ms on looking for a target: a unit that saw no enemy unit looked for the
nearest enemy building through every object of the match, the trees and the rocks with them.

Now a kind's numbers for a player are worked out once a step and shared (`combat::Stats`), the
aura and the supply cut are reckoned only when a unit strikes, and a step lists its buildings for
the search. The same hashes: the matches are bit for bit what they were. What is left of a step at
400 units is mostly movement (1.2 ms: the routes and the steering). The worst steps (15 ms) are the
wave's route searches as it sets out.

**On a phone:** `tools/android-bench.sh 400` runs the windowed bench on the phone `adb` sees (the
app reads `debug.sovereignty.bench`; its report goes to logcat). Not run yet.

## Textures on a phone (phase 6)

Checked 2026-12-08 for the roadmap's "texture size for mobile". What the game draws with:

| what | size | on the GPU |
|---|---|---|
| a model's palette atlas (`assets/textures/atlas_*.png`; 8 × 8 flat cells, 33 colours) | 1024² | 5.6 MB with its mips |
| the ground's two textures | 107–130 KB files | small |
| the HUD's icons, at 64 px (`@64`) | 89 × 64² | 1.4 MB |

**Every model file embeds its atlas** (958 files, 32 KB each), and the engine uploaded each file's
images as its own: 5.6 MB of GPU memory for every model file loaded — 62 MB in the 400-unit bench,
hundreds of MB over a match with every age's and every damage state's model of two nations. The
engine now shares an image several files embed (Gizmo `98f47f47`: keyed by its pixels): in the
bench, 10 of 11 files shared the first one's atlas. What is left is one atlas per nation and the
shared one — at most five, 28 MB.

**The atlas could be smaller,** 128² holding the same 64 cells; but faces are unwrapped across their
whole cell, edge to edge, and at 16 texels a cell the bilinear filter would bleed the next cell's
colour (magenta, for an unused one) into every face's edge. A smaller atlas needs the pipeline to
inset the UVs first (`tools/blender/export_glb.py`); not worth it for the GPU now that the atlas is
held once, but the **download** still carries 958 copies of it, 30 MB of the 81 MB asset pack —
for the web build (weeks 5–6), a model referring to one atlas file is the fix.

## The browser's download (phase 6)

Measured 2026-12-08 on `tools/web-build.sh`'s output — what a first visit downloads:

| file | as built | gzip -9 | brotli -q 11 -w 24 |
|---|---|---|---|
| `pkg/sovereignty_web_bg.wasm` | 25.6 MB | 7.6 MB | 4.9 MB |
| `assets.pak` | 81.1 MB | 12.6 MB | 5.1 MB |
| `data.pak` | 0.13 MB | 0.03 MB | 0.03 MB |
| `pkg/sovereignty_web.js`, page, `files.json` | 0.17 MB | 0.03 MB | 0.02 MB |
| **all** | **107 MB** | **20.3 MB** | **10.0 MB** |

Brotli's 16 MB window is what halves the packs again: it finds the palette atlas every model embeds
(958 copies of 32 KB, "Textures on a phone") in the models just before it, where gzip's 32 KB window
cannot. So the server should send the `.br` files the build writes beside each file (nginx:
`brotli_static on;` with `gzip_static on;` for a browser without brotli), and give `.wasm` the
`application/wasm` type, which streaming compilation needs.

**In two parts,** since the same day: what the match settings need first — the module, `data.pak`
and `assets.pak` (the interface, the fonts, the textures) — and the models (`models.pak`) after,
downloaded while the settings are open, their Start showing how far it is:

| part | as built | gzip -9 | brotli |
|---|---|---|---|
| to the match settings: module, `data.pak`, `assets.pak` | 24.5 MB | 9.0 MB | 6.5 MB |
| the models, `models.pak` | 78.2 MB | 10.6 MB | 3.2 MB |

On a 10 Mbit/s line that is the menu in about 5 s and the models 3 s later, where it was 8 s for
everything before the menu.

The music comes after both (`music.pak`, 7.7 MB, which no compression helps; 2026-12-11) with nothing
waiting for it: a match started before it is in begins in silence and its theme comes in with the
pack. Twenty more themes ([music.md](art/music.md)) would make it some 35 MB: by then the page
should fetch the viewer's nation's alone.

The module is built with the `web` profile (release, fat LTO, one codegen unit): 21.4 MB, 4.65 MB
with brotli, from release's 25.6 and 4.86. Of it, 16 MB is code and 5 MB the functions' names, which
stay — a panic's trace in the console names its functions; without them it is 4.41 MB. `wasm-opt`
is not run (not installed here).

**In a browser,** 2026-12-08, this machine (Radeon 780M), headless, a 1280 × 720 page, the first
ten seconds of a match on the plateau (`node tools/web-shot.mjs … --eval` counting animation
frames for 5 s): Chrome 60.1 fps (worst frame 16.8 ms), Firefox 161 59.7 fps (worst 50 ms) — both
at the display's 60. Firefox on Linux has WebGPU only behind `dom.webgpu.enabled` (on Windows it is
on by default); its adapter allows 8 bind groups where Chrome's allows 4, and the game ran the same
in both. A match with 400 units in a browser is not measured yet.
