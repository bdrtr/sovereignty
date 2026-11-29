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

Placeholder boxes, no models yet; the phase 1 gate's "150 units" (roadmap) is met at 60 fps with room
on this machine. The worst frames (over 16.7 ms) are rare and not yet looked into: the route searches
a whole wave asks for on one step are the first suspect (the engine spreads replans, not the first
search).

The second row is faster though it draws more: units' route replans had been spread over the replan
interval by their *entity* ids, and units trained one after another at one door have consecutive
ones — with effects taking ids in between, or not, the spread came out differently from run to run.
They are now spread by their simulation ids (`gizmo_ai::NavAgent::with_phase_key`), which is also
what made the simulation independent of the view's entities.

Models cost about 4 ms a frame over boxes at 150 units: each is some 25 entities (bones, parts) with
its own skeleton and clip. The worst frames (50 ms) come as units are trained or a wave arrives —
a model is built on the first frame it is drawn. Both are the next things to look at if 60 fps on a
phone needs the room.
