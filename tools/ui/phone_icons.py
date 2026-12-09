#!/usr/bin/env python3
"""Every HUD icon as a phone shows it, for the legibility check (roadmap, phase 6).

On a Redmi Note 12 Pro held sideways (`src/bin/phone_shot.rs`'s phone) a 64 px button is drawn
78 frame pixels across at the touch screen's least scale (0.75 x 1.636); the button shows the
icon's @64 file stretched to it. This draws each icon so — the @64 file stretched to `--size`
pixels, bilinear as the GPU samples it — on a button as the HUD fills it, its name under it, in
rows of `--columns`, at 1:1. A second sheet at half that size is the squint test: what tells an
icon from its neighbours at a glance is its outline, which must survive it.

    python3 tools/ui/phone_icons.py out.png [--size 78] [--columns 12] [--only name,name,...]
"""

import argparse
import pathlib

from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parents[2]
ICONS = ROOT / "assets/ui/icons"
FONT = ROOT / "assets/fonts/NotoSans-Regular.ttf"
# The glass, a button on it (`src/hud/mod.rs`, BUTTON_FILL over the glass) and its edge, in sRGB.
GLASS = (20, 25, 34)
BUTTON = (40, 48, 64)
EDGE = (64, 72, 88)


def sheet(names, size, columns, label):
    font = ImageFont.truetype(str(FONT), 11) if FONT.exists() else ImageFont.load_default()
    gap, text = 8, 16 if label else 0
    rows = (len(names) + columns - 1) // columns
    cell = (size + gap, size + text + gap)
    out = Image.new("RGB", (columns * cell[0] + gap, rows * cell[1] + gap), GLASS)
    draw = ImageDraw.Draw(out)
    fill = Image.new("RGB", (size, size), BUTTON)
    for i, name in enumerate(names):
        x, y = gap + (i % columns) * cell[0], gap + (i // columns) * cell[1]
        draw.rectangle([x - 1, y - 1, x + size, y + size], outline=EDGE)
        out.paste(fill, (x, y))
        icon = Image.open(ICONS / f"{name}@64.png").convert("RGBA").resize((size, size), Image.BILINEAR)
        out.paste(icon, (x, y), icon)
        if label:
            shown = name if draw.textlength(name, font=font) <= size + gap else name[: max(1, size // 7)] + "…"
            draw.text((x + size / 2, y + size + 2), shown, fill=(200, 208, 220), font=font, anchor="mt")
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("out")
    parser.add_argument("--size", type=int, default=78)
    parser.add_argument("--columns", type=int, default=12)
    parser.add_argument("--only", help="comma-separated icon names, in this order")
    args = parser.parse_args()
    names = args.only.split(",") if args.only else sorted(p.name[: -len("@64.png")] for p in ICONS.glob("*@64.png"))
    full = sheet(names, args.size, args.columns, True)
    squint = sheet(names, args.size // 2, args.columns, False)
    out = Image.new("RGB", (full.width, full.height + squint.height), GLASS)
    out.paste(full, (0, 0))
    out.paste(squint, (0, full.height))
    out.save(args.out)
    print(f"{len(names)} icons at {args.size} px and {args.size // 2} px: {args.out}")


if __name__ == "__main__":
    main()
