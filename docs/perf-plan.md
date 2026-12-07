# Performance plan

The owner's guidance (2026-11-30), kept as the plan for making Sovereignty fast. In short: **measure
first, then do less work, then make that work cheaper.** The load comes from two places — the
simulation (hundreds of units searching for targets, finding routes, fighting) and drawing (hundreds
of animated units).

**When:** serious optimisation starts once the stress scene exists (end of phase 2). Before that,
only the decisions that shape the architecture — the spatial query, flow fields — are taken; the
rest follows what the measurements show.

Status: **done** — in the code; **planned** — a roadmap item covers it; **to do** — not on the
roadmap yet; **check** — to verify before deciding.

## 1. Measuring first

| what | status |
|---|---|
| Budget: a simulation step ≤ 4 ms and 60 fps on PC; ≤ 8 ms and 30 fps on Android (design document). Every optimisation is judged against these. | planned (phase 2 gate: 150 units at 60 fps; mobile in phase 6) |
| Profiling: `tracing-tracy`, already in Gizmo's demo, switched on in the game; the engine's `gpu_timer` for the GPU side. | to do (the GPU's and the engine's laps are in `--bench --headless`; the simulation's step alone in `--bench --sim`) |
| A stress scene: 4 players × 150 units in a large battle, 30 ships, working railway lines — run in `--test` on CI, the build red when its time passes a threshold, so a slowdown is caught at once. (The engine has one, `sinama`; `sovereignty --bench` is the first step.) | to do (`--bench` exists: 151 units, `docs/perf.md`) |

## 2. The simulation (CPU)

| what | status |
|---|---|
| A fixed 20 Hz step; the 60 fps frames between steps interpolated. | done (`sim::clock`, `view` blends positions) |
| Not every system every step: target search every 4th step, units spread over the steps by id so they do not all land on one; fog 5 times a second; strategic AI and connected-region work once a second. | to do (target search: no longer needed for now — at 400 units a step is 2.2 ms since a kind's combat numbers are worked out once a step, `docs/perf.md`), planned (fog phase 4, AI phase 4) |
| Spatial query (engine #4): "nearest enemy" comparing every unit with every unit is 360 000 checks a step at 600 units; a grid brings it to a few dozen per unit. | done (`gizmo_rts::PointGrid`, `combat::UnitGrid`: 99 µs a step at 600 units) |
| Pathfinding: one flow field for 50 units going to one place instead of 50 A* searches (engine #3); frequent destinations (town center, camps) cached. | done (`gizmo_ai::FlowField`: a field for a goal 8+ agents ask for at once, the latest 8 kept until the grid changes; a group move shares one; `alay`: 300 soldiers, one field) |
| Physics kept narrow: units are not rigid bodies; full physics only for demolition and ships sinking. | done for units (agents on a grid) |
| ECS layout: the components read every step (position, velocity, health) small; names, descriptions, icons stay in the data tables, a component holds only the kind's id. Tags switched on and off often (`Selected`) in sparse-set storage. | mostly done (data tables; `Selection` is a resource, not a tag) |
| Parallelism and determinism: Gizmo runs systems with disjoint access in parallel. When a parallel system merges results, a different summing order changes the result to the bit and breaks replays and server sync — merge in a fixed order (by id). | rule; kept so far (everything walks `SimIndex` in id order) |

## 3. Drawing (GPU)

| what | status |
|---|---|
| Batches: Gizmo groups draws by (mesh, material, skeleton). One palette atlas per nation is therefore a direct gain: a nation's buildings share one material and fall in one batch. | planned (palette atlas, phase 2) |
| **Player colour risk:** a material per player colour splits batches by up to 8, the material being part of the key. Give the colour as per-instance data, not a material; verify in the engine that a per-instance colour does not split a batch — if it does, that is the first engine job. | **check** — `view/models.rs` sets `Material::albedo` per entity today |
| Not drawing what is not seen: the RTS camera sees a small part of the map. The engine's `RenderAabbTree` (spatial index) is 1240× faster when almost everything is off screen and 2.7× slower when everything is on — the RTS camera is near the first case; measure on the real map. | to do |
| Fog of war (engine #6) culls for free: a unit in the fog is not drawn. | planned (phase 4) |
| Far things drawn cheaply: `LodGroup` and LOD transitions exist in the engine; the far models plug in there. `animation_lod` updates small units' skeletons less often — still 3.5–4 ms for 127 characters by the engine's own measure, so 600 units need crowd animation (engine #5: GPU skinning or animation textures). | crowd animation done (Gizmo `CrowdAnimation`: clips baked once, units posed on the GPU, a kind in one draw; posing 2.9 → 0.3 ms at 586 units, `docs/perf.md`); LOD models made (every model has a `_lod1`, 61 % fewer triangles); drawing them waits for the phone's measurement — 400 units are ~80 k triangles, an RTS camera sees everything at about one distance, and crowds have no LOD in the engine yet (2026-12-08) |
| Mobile and web: the reduced render path, population cap 100, blob shadows instead of real ones, volumetric light off; a cap on particles; a 30 fps lock option for phones that heat up. | planned (phase 6) |
| Interface: minimap and fog texture updated a few times a second, not every frame; HUD text re-laid out only when its value changes. | partly done (`hud::set_text` writes only on change); minimap planned (phase 4) |

## 4. For the engine

The engine being ours, these go in Gizmo, not the game:

| what | status |
|---|---|
| Per-instance colour: a player colour or tint field that does not split a batch (the risk above). | check first |
| Adaptive spatial index: `RenderAabbTree` is switched on by hand; a heuristic choosing the index when last frame's visible share was low and the flat scan when it was high. | to do |
| A time-sliced system helper: "run this system every N steps, spreading the entities over the steps" — for target search, fog and AI, not rewritten in every game. | to do |
| A general fixed step with interpolation: `FixedPhysics` exists for physics; generalise it for a game's simulation. | to do (the game has its own, `sim::clock`) |
| Tracy as an engine feature: today only in the demo; a profiling feature any game turns on in one line. | to do |
| Compressed GPU textures: KTX2/Basis if the engine lacks them — much less memory and download on mobile and web. | check |
