"""Finishes the icons drawn from the models (`tools/blender/icons.py`): each render cropped to what
it shows, set on a square with a margin, given a soft dark edge so it reads on the command grid's
lit button and on the wood, and written to `assets/ui/icons/<name>.png` (128 px) and `@64`.

    python3 tools/ui/model_icons.py <render_dir> [name ...]

With no names, every render in the folder.
"""

import sys
from pathlib import Path

from PIL import Image, ImageFilter

ICONS = Path(__file__).resolve().parents[2] / "assets/ui/icons"
SIZES = (128, 64)
#: Share of the square left empty around the icon (the painted set's, `cut_icons.py`).
MARGIN = 0.06
#: The soft edge: how far it reaches, pixels at 128, and its colour.
EDGE = 2.0
EDGE_COLOUR = (24, 16, 9)


def finish(render: Image.Image) -> Image.Image:
    box = render.getbbox()
    if box is None:
        raise ValueError("an empty render")
    icon = render.crop(box)
    w, h = icon.size
    side = int(max(w, h) / (1 - 2 * MARGIN))
    square = Image.new("RGBA", (side, side))
    square.alpha_composite(icon, ((side - w) // 2, (side - h) // 2))
    big = square.resize((SIZES[0] * 4, SIZES[0] * 4), Image.Resampling.LANCZOS)
    # The edge: the alpha grown and blurred, in the wood's dark, under the icon.
    alpha = big.getchannel("A").filter(ImageFilter.MaxFilter(int(EDGE * 4) * 2 + 1)).filter(ImageFilter.GaussianBlur(EDGE * 2))
    edge = Image.new("RGBA", big.size, EDGE_COLOUR + (0,))
    edge.putalpha(alpha.point(lambda a: int(a * 0.85)))
    edge.alpha_composite(big)
    return edge.resize((SIZES[0], SIZES[0]), Image.Resampling.LANCZOS)


def main():
    if len(sys.argv) < 2:
        raise SystemExit("usage: model_icons.py <render_dir> [name ...]")
    renders = Path(sys.argv[1])
    names = sys.argv[2:] or sorted(p.stem for p in renders.glob("*.png"))
    for name in names:
        icon = finish(Image.open(renders / f"{name}.png").convert("RGBA"))
        for size in SIZES:
            path = ICONS / (f"{name}.png" if size == SIZES[0] else f"{name}@{size}.png")
            icon.resize((size, size), Image.Resampling.LANCZOS).save(path, optimize=True)
        print(f"{name}: written")


if __name__ == "__main__":
    main()
