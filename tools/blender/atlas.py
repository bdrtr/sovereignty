"""Builds the shared palette atlas: a 1024 px texture of flat swatch cells.

Every model samples one atlas through one material (design document, section 10), so the whole army
draws with a handful of instanced draws. A face is coloured by placing its UVs inside a swatch's
cell; `cell_uv()` gives the centre of each.

    blender --background --factory-startup --python tools/blender/atlas.py

Writes assets/textures/atlas_common.png from data/palette.ron's materials. Nation atlases
(phase 2) add their own swatches to the same layout.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402

import sov  # noqa: E402

SIZE = 1024
#: Cells per side: 8 x 8 = 64 swatches of 128 px, far more than a nation needs.
CELLS = 8
OUT = sov.REPO / "assets/textures/atlas_common.png"


def swatch_names() -> list[str]:
    """Material swatches in palette.ron order; their position is their cell."""
    text = (sov.REPO / "data/palette.ron").read_text()
    materials = text[text.index("materials:"):]
    return re.findall(r'name: "([^"]+)"', materials)


def cell_uv(index: int) -> tuple[float, float]:
    """UV of the centre of cell `index`, counted left to right, top to bottom."""
    col, row = index % CELLS, index // CELLS
    return ((col + 0.5) / CELLS, 1.0 - (row + 0.5) / CELLS)


def build() -> Path:
    colours = sov.palette()
    names = swatch_names()
    if len(names) > CELLS * CELLS:
        raise SystemExit(f"atlas.py: {len(names)} swatches do not fit {CELLS * CELLS} cells")
    image = bpy.data.images.new("atlas_common", SIZE, SIZE, alpha=False)
    cell = SIZE // CELLS
    # Unused cells are magenta: a face UV-mapped outside the swatches shows at once in the game.
    pixels = [1.0, 0.0, 1.0, 1.0] * (SIZE * SIZE)
    for i, name in enumerate(names):
        h = colours[name].lstrip("#")
        rgb = [int(h[k:k + 2], 16) / 255.0 for k in (0, 2, 4)]
        col, row = i % CELLS, i // CELLS
        y0 = SIZE - (row + 1) * cell  # Blender images start at the bottom row
        for y in range(y0, y0 + cell):
            base = (y * SIZE + col * cell) * 4
            for x in range(cell):
                p = base + x * 4
                pixels[p:p + 4] = (*rgb, 1.0)
    image.pixels.foreach_set(pixels)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    image.filepath_raw = str(OUT)
    image.file_format = "PNG"
    image.save()
    print(f"atlas: {len(names)} swatches → {OUT.relative_to(sov.REPO)}")
    return OUT


if __name__ == "__main__":
    build()
