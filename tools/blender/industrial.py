"""Pieces the Industrial Age adds to every nation's town (design document, section 3: brick
factories, smoke rising from the stacks, iron), each in the swatches the nation passes: a smokestack,
a clock, an iron railing, a gas lamp, a pit's headframe and its wheel, rails and an ore cart, a sash
window, a pediment, a field gun. A nation's `<kind>_industrial` models are its own kit's walls and roofs with
these among them (tools/blender/*_buildings.py).

Every piece is built at the position it is given, its front to -Y (the camera), like a kit piece.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

IRON = "iron"


def smokestack(b, at, height, radius=0.4, swatch="brick", crown=IRON):
    """A round stack tapering up from a square plinth, its iron crown at the top; `at` is its foot.
    Returns the top, where its smoke would leave."""
    x, y, z = at
    b.box((radius * 2.6, radius * 2.6, 1.0), (x, y, z + 0.5), swatch)
    shaft = height - 1.0
    b.cylinder(radius, shaft, (x, y, z + 1.0 + shaft / 2), swatch, segments=8, top=radius * 0.72)
    b.cylinder(radius * 0.9, 0.3, (x, y, z + height + 0.1), crown, segments=8)
    return (x, y, z + height + 0.25)


def clock(b, at, radius=0.45, face="whitewash", rim=IRON, turn=0.0):
    """A clock face on a wall facing -Y (turned `turn` degrees about Z), the hands at ten to two."""
    with b.at(at, turn):
        b.cylinder(radius + 0.07, 0.06, (0, 0, 0), rim, rot=(90, 0, 0), segments=12)
        b.cylinder(radius, 0.06, (0, -0.04, 0), face, rot=(90, 0, 0), segments=12)
        for angle, length in ((60, radius * 0.85), (-60, radius * 0.6)):
            a = math.radians(angle)
            b.box((0.06, 0.03, length), (math.sin(a) * length / 2, -0.09, math.cos(a) * length / 2), rim, rot=(0, angle, 0))


def railing(b, x0, x1, y, height=1.0, swatch=IRON, spacing=0.6):
    """An iron railing along X from `x0` to `x1` at `y`: two rails and the bars between them."""
    w = x1 - x0
    b.box((w, 0.06, 0.07), ((x0 + x1) / 2, y, height), swatch)
    b.box((w, 0.06, 0.07), ((x0 + x1) / 2, y, 0.15), swatch)
    n = max(1, round(w / spacing))
    for i in range(n + 1):
        b.box((0.05, 0.05, height), (x0 + w * i / n, y, height / 2), swatch)


def gas_lamp(b, at, height=2.6, swatch=IRON, light="gold_trim"):
    """A street lamp: an iron post, a glazed lantern and its cap."""
    x, y = at
    b.cylinder(0.05, height, (x, y, height / 2), swatch, segments=5)
    b.cylinder(0.14, 0.34, (x, y, height + 0.17), light, segments=4, top=0.19)
    b.cylinder(0.24, 0.14, (x, y, height + 0.41), swatch, segments=4, top=0.02)


def wheel(b, at, radius, swatch=IRON, spokes=3, segments=10, thickness=0.12):
    """A spoked wheel facing -Y: its rim in short straight pieces, its spokes across."""
    x, y, z = at
    piece = 2 * radius * math.sin(math.pi / segments) + 0.04
    for k in range(segments):
        a = 2 * math.pi * (k + 0.5) / segments
        b.box((piece, thickness, thickness), (x + radius * math.cos(a), y, z + radius * math.sin(a)), swatch, rot=(0, -math.degrees(a) + 90, 0))
    for k in range(spokes):
        b.box((0.06, thickness * 0.7, 2 * radius), (x, y, z), swatch, rot=(0, 180 * k / spokes, 0))


def headframe(b, at, height=6.0, swatch=IRON, wheel_swatch=IRON, side=1, run=None):
    """A pit's winding tower over its shaft: four legs leaning in, braced, a head with the sheave
    wheel facing the camera, a raking stay toward the engine house on `side` (+1: +X), landing
    `run` metres away (three quarters of the height by default)."""
    x, y = at
    lean = 0.35
    for sx in (-1, 1):
        for sy in (-1, 1):
            b.box((0.16, 0.16, height), (x + sx * (0.75 - lean / 2), y + sy * (0.6 - lean / 2), height / 2 + 0.02), swatch,
                  rot=(sy * math.degrees(math.atan2(lean, height)), -sx * math.degrees(math.atan2(lean, height)), 0))
    for z in (height * 0.33, height * 0.66):
        for sy in (-1, 1):
            b.box((1.3, 0.1, 0.1), (x, y + sy * 0.5, z), swatch)
    b.box((1.2, 1.0, 0.2), (x, y, height), swatch)  # the head
    wheel(b, (x, y - 0.2, height + 0.9), 0.8, wheel_swatch)
    run = height * 0.75 if run is None else run
    # Its foot lifted by its slanted thickness, so no corner dips under the ground.
    b.box((0.14, 0.14, math.hypot(run, height)), (x + side * run / 2, y, height / 2 + 0.05), swatch, rot=(0, -side * math.degrees(math.atan2(run, height)), 0))
    b.box((0.05, 0.05, height), (x, y - 0.2, height / 2 + 0.3), swatch)  # the cable down the shaft


def rails(b, x, y0, y1, gauge=0.8, rail=IRON, sleeper="dark_timber"):
    """A light track along Y from `y0` to `y1` at `x`: two rails on sleepers."""
    length = y1 - y0
    for sx in (-gauge / 2, gauge / 2):
        b.box((0.06, length, 0.06), (x + sx, (y0 + y1) / 2, 0.11), rail)
    n = max(1, round(length / 0.7))
    for i in range(n + 1):
        b.box((gauge + 0.3, 0.16, 0.08), (x, y0 + length * i / n, 0.04), sleeper)


def ore_cart(b, at, swatch=IRON, load="cut_stone"):
    """A tub on two axles, heaped with ore; on rails of the default gauge."""
    x, y = at
    b.box((0.9, 1.2, 0.5), (x, y, 0.5), swatch)
    b.box((0.75, 1.0, 0.2), (x, y, 0.8), load)
    for dy in (-0.35, 0.35):
        b.cylinder(0.16, 0.92, (x, y + dy, 0.2), swatch, rot=(0, 90, 0), segments=6)


def sash_window(b, at, w=0.8, h=1.3, frame="whitewash", glass=IRON, turn=0.0):
    """A tall sash window on a wall facing -Y: its frame, the glass, the glazing bars."""
    with b.at(at, turn):
        b.box((w + 0.16, 0.06, h + 0.16), (0, -0.03, 0), frame)
        b.box((w, 0.06, h), (0, -0.06, 0), glass)
        b.box((w, 0.05, 0.06), (0, -0.1, 0), frame)
        b.box((0.05, 0.05, h), (0, -0.1, 0), frame)


def field_gun(b, at, carriage="dark_timber", barrel=IRON, turn=0.0):
    """A field gun on its two-wheeled carriage, its muzzle to -Y (turned `turn` about Z)."""
    with b.at((at[0], at[1], 0.0), turn):
        for x in (-0.45, 0.45):
            b.cylinder(0.42, 0.1, (x, 0.2, 0.42), carriage, rot=(0, 90, 0), segments=8)
        b.box((0.4, 1.4, 0.22), (0, 0.7, 0.35), carriage, rot=(-12, 0, 0))
        b.cylinder(0.14, 1.6, (0, -0.2, 0.7), barrel, rot=(90, 0, 0), segments=8, top=0.1)


def pediment(b, width, rise, at, swatch, depth=0.3):
    """A triangular gable over a portico or a window, `width` across its base at `at`."""
    b.prism([(-width / 2, 0), (width / 2, 0), (0, rise)], depth, at, swatch)
