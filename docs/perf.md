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

