"""Cuts a generated icon sheet into icons.

    python3 tools/ui/cut_icons.py <sheet.png> <name> [name ...] [--grid 4] [--out assets/ui/icons]

The sheet is a `grid` × `grid` layout of icons on a transparent background (see docs/art/icons.md
for how the sheets are made). The islands of opaque pixels are found and each joins the grid cell
its centre falls in, so an icon drawn in several pieces (a sword and its speed lines, two
footprints and an arrow) stays one icon. Cells are paired with the names row by row. Each icon is
centred on a square transparent canvas with a margin and written at 128 px (`<name>.png`, the
source size) and at 64 px (`<name>@64.png`, the design document's icon size). The script refuses a
sheet with an empty cell or a name count that does not fill the grid.
"""

import argparse
import sys
from pathlib import Path

from PIL import Image

#: Alpha above this counts as part of an icon.
SOLID = 24
#: Islands smaller than this (stray specks), in pixels of the downsampled mask, are ignored.
SPECK = 40
#: Share of the square left empty around the icon.
MARGIN = 0.06
SIZES = (128, 64)


def islands(alpha: Image.Image, scale: int):
    """Bounding boxes of the connected opaque regions, on a mask downsampled by `scale`."""
    small = alpha.resize((alpha.width // scale, alpha.height // scale), Image.Resampling.BOX)
    w, h = small.size
    px = small.load()
    seen = bytearray(w * h)
    boxes = []
    for y in range(h):
        for x in range(w):
            if seen[y * w + x] or px[x, y] <= SOLID:
                continue
            stack = [(x, y)]
            seen[y * w + x] = 1
            x0, y0, x1, y1, n = x, y, x, y, 0
            while stack:
                cx, cy = stack.pop()
                n += 1
                x0, y0, x1, y1 = min(x0, cx), min(y0, cy), max(x1, cx), max(y1, cy)
                # 8-connected, and bridging one-pixel gaps: a hammer's head and handle stay one.
                for dx in (-2, -1, 0, 1, 2):
                    for dy in (-2, -1, 0, 1, 2):
                        nx, ny = cx + dx, cy + dy
                        if 0 <= nx < w and 0 <= ny < h and not seen[ny * w + nx] and px[nx, ny] > SOLID:
                            seen[ny * w + nx] = 1
                            stack.append((nx, ny))
            if n >= SPECK:
                boxes.append((x0 * scale, y0 * scale, (x1 + 1) * scale, (y1 + 1) * scale))
    return boxes


def cells(boxes, width, height, grid):
    """The union of the islands in each grid cell, row by row; `None` for an empty cell."""
    out = [None] * (grid * grid)
    for b in boxes:
        cx, cy = (b[0] + b[2]) / 2, (b[1] + b[3]) / 2
        i = min(int(cy * grid / height), grid - 1) * grid + min(int(cx * grid / width), grid - 1)
        u = out[i]
        out[i] = b if u is None else (min(u[0], b[0]), min(u[1], b[1]), max(u[2], b[2]), max(u[3], b[3]))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("sheet")
    ap.add_argument("names", nargs="+")
    ap.add_argument("--grid", type=int, default=4)
    ap.add_argument("--out", default="assets/ui/icons")
    args = ap.parse_args()
    sheet = Image.open(args.sheet).convert("RGBA")
    if len(args.names) != args.grid * args.grid:
        sys.exit(f"{len(args.names)} names for a {args.grid}×{args.grid} sheet — refusing")
    found = cells(islands(sheet.getchannel("A"), 4), sheet.width, sheet.height, args.grid)
    if None in found:
        sys.exit(f"{args.sheet}: no icon in cell {found.index(None)} ({args.names[found.index(None)]}) — refusing")
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    for name, (x0, y0, x1, y1) in zip(args.names, found):
        icon = sheet.crop((x0, y0, x1, y1))
        side = int(max(icon.size) / (1 - 2 * MARGIN))
        square = Image.new("RGBA", (side, side))
        square.alpha_composite(icon, ((side - icon.width) // 2, (side - icon.height) // 2))
        for size in SIZES:
            path = out / (f"{name}.png" if size == SIZES[0] else f"{name}@{size}.png")
            square.resize((size, size), Image.Resampling.LANCZOS).save(path, optimize=True)
        print(f"{name}: {x1 - x0}×{y1 - y0} px")


if __name__ == "__main__":
    main()
