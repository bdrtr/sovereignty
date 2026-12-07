#!/usr/bin/env python3
"""Every HUD icon as a phone shows it, for the legibility check (roadmap, phase 6).

On a Redmi Note 12 Pro held sideways (`src/bin/phone_shot.rs`'s phone) a 64 px button is drawn
78 frame pixels across at the touch screen's least scale (0.75 x 1.636); the button shows the
icon's @64 file stretched to it. This draws each icon so — the @64 file stretched to `--size`
pixels, bilinear as the GPU samples it — on a button as the HUD fills it (the ink, lit behind the
icon: `src/hud/mod.rs`, BACKLIGHT), its name under it, in rows of `--columns`, at 1:1. `--bare`
leaves the light out, for comparing. A second sheet at half that size is the squint test: what tells an icon from
its neighbours at a glance is its outline, which must survive it.

    python3 tools/ui/phone_icons.py out.png [--size 78] [--columns 12] [--only name,name,...] [--bare]
"""

import argparse
import pathlib

from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parents[2]
ICONS = ROOT / "assets/ui/icons"
FONT = ROOT / "assets/fonts/NotoSans-Regular.ttf"
# The buttons' ink (`src/hud/mod.rs`, INK, linear 0.0242 0.0152 0.0091) in sRGB, and the ink with
# BACKLIGHT added (linear 0.1382 0.0802 0.0341): a button's centre, fading to ink at its corners.
INK = (44, 33, 24)
LIT = (104, 80, 52)
PANEL = (28, 18, 11)
BRASS = (176, 138, 74)


def button(size, lit):
    """A button's fill: the engine's radial gradient, from the centre to the farthest corner, mixed
    in sRGB."""
    out = Image.new("RGB", (size, size), INK)
    if not lit:
        return out
    reach = (size / 2) * 2 ** 0.5
    pixels = out.load()
    for y in range(size):
        for x in range(size):
            t = min(1.0, ((x + 0.5 - size / 2) ** 2 + (y + 0.5 - size / 2) ** 2) ** 0.5 / reach)
            pixels[x, y] = tuple(round(a + (b - a) * t) for a, b in zip(LIT, INK))
    return out


def sheet(names, size, columns, label, lit):
    font = ImageFont.truetype(str(FONT), 11) if FONT.exists() else ImageFont.load_default()
    gap, text = 8, 16 if label else 0
    rows = (len(names) + columns - 1) // columns
    cell = (size + gap, size + text + gap)
    out = Image.new("RGB", (columns * cell[0] + gap, rows * cell[1] + gap), PANEL)
    draw = ImageDraw.Draw(out)
    fill = button(size, lit)
    for i, name in enumerate(names):
        x, y = gap + (i % columns) * cell[0], gap + (i // columns) * cell[1]
        draw.rectangle([x - 1, y - 1, x + size, y + size], outline=BRASS)
        out.paste(fill, (x, y))
        icon = Image.open(ICONS / f"{name}@64.png").convert("RGBA").resize((size, size), Image.BILINEAR)
        out.paste(icon, (x, y), icon)
        if label:
            shown = name if draw.textlength(name, font=font) <= size + gap else name[: max(1, size // 7)] + "…"
            draw.text((x + size / 2, y + size + 2), shown, fill=(220, 205, 170), font=font, anchor="mt")
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("out")
    parser.add_argument("--size", type=int, default=78)
    parser.add_argument("--columns", type=int, default=12)
    parser.add_argument("--only", help="comma-separated icon names, in this order")
    parser.add_argument("--bare", action="store_true", help="the buttons unlit")
    args = parser.parse_args()
    names = args.only.split(",") if args.only else sorted(p.name[: -len("@64.png")] for p in ICONS.glob("*@64.png"))
    full = sheet(names, args.size, args.columns, True, not args.bare)
    squint = sheet(names, args.size // 2, args.columns, False, not args.bare)
    out = Image.new("RGB", (full.width, full.height + squint.height), PANEL)
    out.paste(full, (0, 0))
    out.paste(squint, (0, full.height))
    out.save(args.out)
    print(f"{len(names)} icons at {args.size} px and {args.size // 2} px: {args.out}")


if __name__ == "__main__":
    main()
