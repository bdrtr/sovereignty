# Style guide v1

Low-poly, stylised, flat colour with soft gradients: a medieval world that reads on a phone at a
glance (design document, section 10). Every rule below is either checked by a tool or says why it
is not. The numbers come from the design document; where a rule is measured, the tool is named.

![The 13 common units as blockouts, through the game camera](blockouts-colour.png)

The nations' architecture and the overall look are set by the [moodboards](moodboards.md).

## Camera and scale

| | value | source of truth |
|---|---|---|
| Camera | perspective, 55° tilt, 35° vertical field of view, north up | `src/view/camera.rs` (Blender reads it) |
| Height | 18–45 m; phones open at 26 m, PC at 30 m | `src/view/camera.rs` |
| Grid | 2 m cells: placement, pathfinding and sight share it | `src/grid.rs` |
| Units | 1.3× real scale; a villager is 2.3 m to the crown | `tools/blender/blockout.py` |
| Buildings | ~60% of real scale; footprints house 4×4, town center 10×10, castle 14×14 m | `tools/blender/sov.py` |

![Scale sheet](scale-sheet.png)

## Colour

All colours live in [`data/palette.ron`](../../data/palette.ron); the game refuses to start if they
break the rules below.

**Player colours.** Eight, chosen by search for the widest separation under colour blindness while
each keeps its name and reads in shadow. Every pair stays at least 25 ΔE (CIE76) apart in normal
vision and under simulated protanopia, deuteranopia and tritanopia (Machado et al. 2009); the closest
pair is 26.1 ΔE. Checked on every load by `src/data/palette.rs`.

| player | colour |
|---|---|
| Blue | `#0443FF` |
| Red | `#B20303` |
| Green | `#05995A` |
| Yellow | `#F1D85F` |
| Cyan | `#51D9FF` |
| Purple | `#B33A98` |
| Orange | `#E16902` |
| White | `#FFFFFF` |

**Terrain** stays at or below 0.35 HSV saturation, so the eye finds units and buildings first
(checked on load): grass, dry grass, dirt, rock, sand, shallow water.

**Materials** (wood, thatch, plaster, stone, tile, brick, lead, felt, iron, steel, gold, skin, two
horse coats, and a few nation accents) are richer than the ground. Nations add their own swatches in
phases 2–3.

**The atlas.** Every model uses one material, `atlas`, sampling a 1024 px texture of flat swatch
cells (8 × 8 cells of 128 px) built from the material swatches by `tools/blender/atlas.py`
(`assets/textures/atlas_common.png`). A face takes a colour by putting its UVs inside that swatch's
cell. Unused cells are magenta, so a stray UV shows at once in the game.

**Player colour on models.** The second and only other material, `player_colour`, is white in the
file and tinted with the owner's colour by the game: banners, shields, cloaks, tunics, horse
blankets, painted siege timbers. At least 20% of a unit's surface carries it (measured by
`export_glb.py`). *Engine gap:* the glTF loader drops material names today, so the tint is not
applied yet — tracked in roadmap phase 2.

## Light

One warm late-afternoon sun, colour `(1.0, 0.93, 0.82)`, in both the template and the game
(`src/view/scene.rs`). The browser and phones draw a single shadow cascade, so the design document
adds a soft dark blob under every unit and a ring in the owner's colour when selected (phase 5).

## Models: the acceptance checklist

Start from [`assets/source/template.blend`](../../assets/source/template.blend). Put the model in
its `model` collection; leave `reference` alone. Then:

```bash
blender --background my_model.blend --python tools/blender/export_glb.py -- \
    --kind unit --out assets/models/my_model.glb [--rig human|horse]
cargo run --release --bin preview -- assets/models/my_model.glb
```

`export_glb.py` writes nothing and exits 1 unless every check passes:

| # | check | measured as |
|---|---|---|
| 1 | meshes in `model`, and an LOD 1 (objects named `*_lod1`) | count |
| 2 | triangles: unit ≤ 800 (LOD 1 ≤ 300), building ≤ 3000 (≤ 1000), prop ≤ 1500 (≤ 500) | after modifiers |
| 3 | scale and rotation applied; lowest point at z = 0; pivot on the origin — a unit's or prop's is the centre of what touches the ground (feet, hooves, wheels), a building's the centre of its footprint | ± 2 cm, ± 15 cm |
| 4 | only `atlas` and `player_colour`; every atlas face inside a used swatch | material names, UV cells |
| 5 | units: ≥ 20% of the surface in the player colour | face area |
| 6 | buildings: footprint reported in 2 m cells | bounds |
| 7 | rigged units: the shared skeleton's bones, by name | `tools/blender/rigs.py` |

The **silhouette test** stays a human judgement: look through the template's game cameras with
flat black shading. `tools/blender/silhouettes.py` renders the reference sheets:

![Silhouettes at 26 m](silhouettes-26m.png)

At 45 m (fully zoomed out) every common unit is still told apart by spear, banner, bow, lance,
shield, robe or siege frame: [silhouettes-45m.png](silhouettes-45m.png). Rules learned while making
them: give each unit one long or wide feature the others lack; put shields as broad plates, not
edge-on discs; cavalry is read side-on, so judge it turned.

## Skeletons

All common units bind to one of two shared skeletons in `assets/source/rigs.blend`, so one set of
animations serves them all. The figure faces −Y; its left is +X (`.L`). Bone names are a contract
with the game's animation code.

- `rig_human` (2.3 m): `root`, `hips`, `spine`, `chest`, `neck`, `head`, and per side
  `upper_arm`, `forearm`, `hand`, `thigh`, `shin`, `foot`; attachment bones `prop.R` (weapon hand)
  and `prop.L` (shield or bow hand), which do not deform.
- `rig_horse` (1.95 m at the withers): `root`, `pelvis`, `spine`, `chest`, `neck`, `head`, `tail`,
  `saddle` (a rider's `root` goes here), and per side `front_upper`, `front_lower`, `front_hoof`,
  `hind_upper`, `hind_lower`, `hind_hoof`.

Weapons are held in the right hand (−X), shields and bows in the left (+X).

## Animations

Clips are written once, on the shared skeleton, by `tools/blender/animations.py`: a clip is data —
for each bone, keyed rotations in its own space (and the hips' height) — so every unit on the
skeleton can play it. A blockout says which bone each of its parts follows
(`with b.bone("thigh.L"):` in `blockout.py`); `build_models.py` skins the units in its `ANIMATED`
list and writes every clip into their GLB, and `export_glb.py` refuses one with a vertex no bone
moves. 24 frames a second, every clip a loop.

v0, the villager's: `idle`, `walk` (one stride a second at 24 frames), `chop`, `gather`, `build`.
The grey box is rigid parts, so it swings and bends at the hip and the shoulder only; the real model
keeps the clips and gains its elbows and knees.

![The villager's clips, six poses each, seen from the left (it faces left)](villager-animations.png)

## Interface

The HUD's layout and sizes: [ui.md](ui.md). The icons and how they are made: [icons.md](icons.md).

## Grey boxes

Phase 1 plays with grey-box models: the blockouts taken through the whole pipeline
(`tools/blender/build_models.py`, into `assets/models/blockout/`). A building's blockout must also
fit the footprint `data/buildings.ron` gives it, so the art and the rules cannot disagree. The pivot
of a unit or prop is the centre of what touches the ground; a building's is the centre of its
footprint.

![Phase 1 grey boxes through the game camera](phase1-blockouts.png)

## Rebuilding everything

```bash
for s in atlas template rigs silhouettes scale_sheet build_models; do
  blender --background --factory-startup --python tools/blender/$s.py
done
# any set of blockouts side by side, through the game camera:
blender --background --factory-startup --python tools/blender/sheet.py -- out.png house barracks
```

A glTF export preset with the same settings is in `tools/blender/presets/` for exporting by hand; the
checks run only through `export_glb.py`.
