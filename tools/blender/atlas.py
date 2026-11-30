"""Builds the shared palette atlas: a 1024 px texture of flat swatch cells.

Every model samples one atlas through one material (design document, section 10), so the whole army
draws with a handful of instanced draws. A face is coloured by placing its UVs inside a swatch's
cell; `cell_uv()` gives the centre of each.

    blender --background --factory-startup --python tools/blender/atlas.py

Writes assets/textures/atlas_common.png from data/palette.ron's shared materials, and
atlas_<nation>.png for each nation it gives swatches: the shared ones in the same cells, the
nation's own from cell 40.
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
#: The cell a nation's first own swatch takes (src/data/palette.rs NATION_FIRST_CELL): the shared
#: swatches keep their cells in every nation's atlas.
NATION_FIRST = 40
OUT = sov.REPO / "assets/textures/atlas_common.png"


def out(nation: str | None = None) -> Path:
    """The atlas file: the shared one, or a nation's."""
    return OUT if nation is None else sov.REPO / f"assets/textures/atlas_{nation}.png"


def _section(text: str, start: str) -> str:
    """The bracketed list after `start`."""
    i = text.index("[", text.index(start))
    depth = 0
    for j in range(i, len(text)):
        depth += {"[": 1, "]": -1}.get(text[j], 0)
        if depth == 0:
            return text[i:j + 1]
    raise SystemExit(f"atlas.py: unclosed list after {start}")


def nations() -> list[str]:
    """The nations palette.ron gives swatches, in its order."""
    text = (sov.REPO / "data/palette.ron").read_text()
    if "nations:" not in text:
        return []
    return re.findall(r'nation: "([^"]+)"', _section(text, "nations:"))


def swatch_cells(nation: str | None = None) -> dict[str, int]:
    """Swatch name -> its atlas cell: the shared materials in palette.ron order, then the nation's
    own from NATION_FIRST."""
    text = (sov.REPO / "data/palette.ron").read_text()
    shared = re.findall(r'name: "([^"]+)"', _section(text, "materials:"))
    cells = {name: i for i, name in enumerate(shared)}
    if nation is not None:
        block = text[text.index(f'nation: "{nation}"'):]
        own = re.findall(r'name: "([^"]+)"', _section(block, "materials:"))
        cells.update({name: NATION_FIRST + i for i, name in enumerate(own)})
    return cells


def swatch_names() -> list[str]:
    """Shared material swatches in palette.ron order; their position is their cell."""
    return list(swatch_cells())


def cell_uv(index: int) -> tuple[float, float]:
    """UV of the centre of cell `index`, counted left to right, top to bottom."""
    col, row = index % CELLS, index // CELLS
    return ((col + 0.5) / CELLS, 1.0 - (row + 0.5) / CELLS)


def build(nation: str | None = None) -> Path:
    colours = sov.palette()
    cells = swatch_cells(nation)
    if max(cells.values(), default=0) >= CELLS * CELLS:
        raise SystemExit(f"atlas.py: {len(cells)} swatches do not fit {CELLS * CELLS} cells")
    name = "atlas_common" if nation is None else f"atlas_{nation}"
    image = bpy.data.images.new(name, SIZE, SIZE, alpha=False)
    cell = SIZE // CELLS
    # Unused cells are magenta: a face UV-mapped outside the swatches shows at once in the game.
    pixels = [1.0, 0.0, 1.0, 1.0] * (SIZE * SIZE)
    for swatch, i in cells.items():
        h = colours[swatch].lstrip("#")
        rgb = [int(h[k:k + 2], 16) / 255.0 for k in (0, 2, 4)]
        col, row = i % CELLS, i // CELLS
        y0 = SIZE - (row + 1) * cell  # Blender images start at the bottom row
        for y in range(y0, y0 + cell):
            base = (y * SIZE + col * cell) * 4
            for x in range(cell):
                p = base + x * 4
                pixels[p:p + 4] = (*rgb, 1.0)
    image.pixels.foreach_set(pixels)
    path = out(nation)
    path.parent.mkdir(parents=True, exist_ok=True)
    image.filepath_raw = str(path)
    image.file_format = "PNG"
    image.save()
    print(f"atlas: {len(cells)} swatches → {path.relative_to(sov.REPO)}")
    return path


if __name__ == "__main__":
    build()
    for n in nations():
        build(n)
