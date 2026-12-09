"""The game's own icon — what a phone's launcher, the store and a browser tab show: the
Sovereignty age's wreath and crown (`orders.sovereignty_age`, the HUD's icon) on the main menu's
deep slate, lit at the middle as the menu and the browser's loading page are.

    python3 tools/ui/flat/app_icon.py              # writes every file below
    python3 tools/ui/flat/app_icon.py --sheet out.png   # and a sheet of them at their sizes

Writes:
- `docs/store/icon-512.png`: the store's icon, a full square (the store rounds its corners).
- `android/res/mipmap-<density>/ic_launcher_{background,foreground,monochrome}.png` and
  `android/res/mipmap-anydpi-v26/ic_launcher.xml`: the launcher's adaptive icon, its layers 108 dp
  square, the wreath inside the 66 dp circle every launcher's mask keeps. The monochrome layer is
  what Android 13's themed icons tint.
- `web/favicon.png`: the browser tab's, 64 px: the crown alone, as a tab shows it at 16.
- `assets/ui/app-icon.png`: the desktop window's, 256 px (built into the game).

Needs rsvg-convert (librsvg) and Pillow, as the HUD's icons do.
"""

import argparse
import math

from PIL import ImageChops

import kit
import orders  # noqa: F401  (registers the drawings)
from orders import closed_crown
from registry import ICONS

STORE = kit.REPO / "docs/store"
RES = kit.REPO / "android/res"
WEB = kit.REPO / "web"

# The menu's slate (`hud::BACKDROP_MIDDLE` and `_EDGE` in sRGB; the browser's loading page).
MIDDLE, EDGE = "#1d2635", "#07090d"
# Android's densities: a 108 dp layer in pixels.
DENSITIES = {"mdpi": 108, "hdpi": 162, "xhdpi": 216, "xxhdpi": 324, "xxxhdpi": 432}
# How much of the square the wreath spans: in the store's square, and inside an adaptive layer
# (its 66 dp safe circle is 61 % of the 108 dp layer; a little less, so no leaf touches the mask).
STORE_SPAN, LAYER_SPAN = 0.84, 0.58


def slate():
    """The backdrop: the slate lit a little above the middle, darkening to the corners."""
    return ('<defs><radialGradient id="slate" cx="64" cy="54" r="96" gradientUnits="userSpaceOnUse">'
            f'<stop offset="0" stop-color="{MIDDLE}"/><stop offset="1" stop-color="{EDGE}"/>'
            '</radialGradient></defs><rect width="128" height="128" fill="url(#slate)"/>')


# The branches' radius: inside the leaves' ring (52), so they show between the leaves' roots.
STEM = 46


def stems():
    """The wreath's two branches, under its leaves, meeting at the bottom: at the HUD's 64 px the
    leaves read as a wreath alone; at a launcher's size they float apart without them."""
    out = []
    for side in (-1, 1):
        a0, a1 = math.pi / 2, math.pi / 2 + side * 2.42
        x0, y0 = 64 + STEM * math.cos(a0), 66 + STEM * math.sin(a0)
        x1, y1 = 64 + STEM * math.cos(a1), 66 + STEM * math.sin(a1)
        out.append(kit.stroke(f"M {x0:.1f},{y0:.1f} A {STEM} {STEM} 0 0 {1 if side > 0 else 0} {x1:.1f},{y1:.1f}", kit.GOLD.dark, 3.5))
    return out


def tie():
    """Where the branches meet, tied: a ribbon's two ends hanging from a knot, in the crown's red."""
    x, y = 64, 66 + STEM
    tails = [kit.poly([(x + side * 1, y - 1), (x + side * 12, y + 9), (x + side * 9, y + 14), (x + side * 6, y + 10), (x - side * 2, y + 4)], kit.RED.base, 1.5)
             for side in (-1, 1)]
    return [tails, kit.ellipse(x, y + 1, 6.5, 5, kit.RED.dark), kit.ellipse(x, y, 4.5, 3.5, kit.RED.base)]


def emblem(span):
    """The wreath and crown, scaled to span `span` of the square about its middle. The HUD's icon
    spans 126 of its 128 units, its middle at (64, 66)."""
    scale = span * 128 / 126
    return kit.place([stems(), ICONS["sovereignty_age"](), tie()], dy=-2 * scale, scale=scale, about=(64, 64))


def crown():
    """The crown alone, filling the square: a browser tab's 16 px has no room for the wreath."""
    return kit.place(closed_crown(orb=True), dy=17, scale=1.0, about=(64, 64))


def monochrome(image):
    """The image's shape in white, for a themed icon: the launcher keeps the alpha, not the colour.
    The darker parts (the crown's red cap) are left half clear, so its gold arches still show."""
    lightness = image.convert("L").point(lambda v: min(255, max(0, (v - 90) * 255 // 90)))
    alpha = ImageChops.multiply(image.getchannel("A"), lightness.point(lambda v: 110 + v * 145 // 255))
    white = kit.Image.new("RGBA", image.size, (255, 255, 255, 0))
    white.putalpha(alpha)
    return white


def write():
    STORE.mkdir(parents=True, exist_ok=True)
    store = kit.render([slate(), emblem(STORE_SPAN)], 512).convert("RGB")
    store.save(STORE / "icon-512.png")
    written = [STORE / "icon-512.png"]
    for density, px in DENSITIES.items():
        folder = RES / f"mipmap-{density}"
        folder.mkdir(parents=True, exist_ok=True)
        layers = {
            "background": kit.render([slate()], px).convert("RGB"),
            "foreground": kit.render([emblem(LAYER_SPAN)], px),
        }
        layers["monochrome"] = monochrome(layers["foreground"])
        for name, image in layers.items():
            image.save(folder / f"ic_launcher_{name}.png", optimize=True)
            written.append(folder / f"ic_launcher_{name}.png")
    anydpi = RES / "mipmap-anydpi-v26"
    anydpi.mkdir(parents=True, exist_ok=True)
    (anydpi / "ic_launcher.xml").write_text(
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<!-- Written by tools/ui/flat/app_icon.py. -->\n'
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        '    <background android:drawable="@mipmap/ic_launcher_background"/>\n'
        '    <foreground android:drawable="@mipmap/ic_launcher_foreground"/>\n'
        '    <monochrome android:drawable="@mipmap/ic_launcher_monochrome"/>\n'
        '</adaptive-icon>\n')
    written.append(anydpi / "ic_launcher.xml")
    kit.render([slate(), crown()], 64).save(WEB / "favicon.png", optimize=True)
    written.append(WEB / "favicon.png")
    kit.render([slate(), emblem(STORE_SPAN)], 256).save(kit.REPO / "assets/ui/app-icon.png", optimize=True)
    written.append(kit.REPO / "assets/ui/app-icon.png")
    return written


def sheet(path):
    """The icon as the places it goes show it: the store's square rounded, a launcher's circle and
    squircle cut from the adaptive layers, the themed icon, a browser tab's, each at its size."""
    from PIL import ImageDraw
    big = 192
    store = kit.Image.open(STORE / "icon-512.png").convert("RGBA").resize((big, big), kit.Image.LANCZOS)
    rounded = kit.Image.new("L", (big, big), 0)
    ImageDraw.Draw(rounded).rounded_rectangle((0, 0, big - 1, big - 1), radius=big * 0.2, fill=255)
    store.putalpha(rounded)
    # A launcher shows the 108 dp layers' middle 72 dp, cut by its mask.
    layer = RES / "mipmap-xxxhdpi"
    adaptive = kit.Image.alpha_composite(kit.Image.open(layer / "ic_launcher_background.png").convert("RGBA"),
                                         kit.Image.open(layer / "ic_launcher_foreground.png"))
    cut = (432 - 288) // 2
    shown = adaptive.crop((cut, cut, cut + 288, cut + 288)).resize((big, big), kit.Image.LANCZOS)
    circle = kit.Image.new("L", (big, big), 0)
    ImageDraw.Draw(circle).ellipse((0, 0, big - 1, big - 1), fill=255)
    round_icon = shown.copy()
    round_icon.putalpha(circle)
    squircle = shown.copy()
    squircle.putalpha(rounded)
    mono = kit.Image.open(layer / "ic_launcher_monochrome.png").crop((cut, cut, cut + 288, cut + 288)).resize((big, big), kit.Image.LANCZOS)
    themed = kit.Image.new("RGBA", (big, big), (0, 0, 0, 0))
    plate = kit.Image.new("RGBA", (big, big), (214, 227, 255, 255))
    plate.putalpha(circle)
    themed.alpha_composite(plate)
    ink = kit.Image.new("RGBA", (big, big), (31, 52, 98, 255))
    ink.putalpha(mono.getchannel("A"))
    themed.alpha_composite(ink)
    small = [round_icon.resize((48, 48), kit.Image.LANCZOS), kit.Image.open(WEB / "favicon.png").convert("RGBA").resize((16, 16), kit.Image.LANCZOS)]
    out = kit.Image.new("RGBA", (4 * (big + 24) + 120, big + 48), (238, 240, 244, 255))
    for i, image in enumerate([store, round_icon, squircle, themed]):
        out.alpha_composite(image, (24 + i * (big + 24), 24))
    out.alpha_composite(small[0], (4 * (big + 24) + 20, 24))
    out.alpha_composite(small[1], (4 * (big + 24) + 36, 96))
    out.convert("RGB").save(path)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--sheet")
    args = ap.parse_args()
    for path in write():
        print(path.relative_to(kit.REPO))
    if args.sheet:
        sheet(args.sheet)
        print(args.sheet)


if __name__ == "__main__":
    main()
