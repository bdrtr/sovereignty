"""What the icons show of the few things the game draws without a model of their own (roadmap
phase 7, "Son simge seti"): the Mongols' packed ger on its cart, a bridge, a stretch of wagon rail,
the siege workshop. Built only for their icons (`icons.py`), with the shared atlas's swatches, as
the decoration is (`decor.py`).
"""

import math

#: (x, z) points of an arch's outline, counter-clockwise from the front.
def arch(half_span, spring, rise, thickness, steps=10):
    outer = [(-(half_span + thickness) * math.cos(math.pi * i / steps), spring + (rise + thickness) * math.sin(math.pi * i / steps)) for i in range(steps + 1)]
    inner = [(half_span * math.cos(math.pi * i / steps), spring + rise * math.sin(math.pi * i / steps)) for i in range(steps + 1)]
    return outer + inner


def ger_cart(b):
    # A felt ger, packed whole, on a two-wheeled cart with its shafts forward.
    b.box((2.6, 1.6, 0.18), (0.0, 0.0, 0.85), "raw_wood")
    for y in (-0.88, 0.88):
        b.cylinder(0.72, 0.14, (0.0, y, 0.72), "dark_timber", rot=(90, 0, 0), segments=12)
        b.cylinder(0.18, 0.2, (0.0, y, 0.72), "iron", rot=(90, 0, 0), segments=8)
    for y in (-0.45, 0.45):
        b.box((2.2, 0.1, 0.1), (2.3, y, 0.62), "raw_wood", rot=(0, 12, 0))
    b.cylinder(1.0, 0.75, (0.0, 0.0, 1.32), "felt", segments=12)
    b.cylinder(1.02, 0.12, (0.0, 0.0, 1.5), "mongol_sky_blue", segments=12)
    b.cylinder(1.08, 0.55, (0.0, 0.0, 1.97), "felt", segments=12, top=0.22)
    b.cylinder(0.24, 0.12, (0.0, 0.0, 2.3), "raw_wood", segments=8)


def bridge(b):
    # A stone bridge of one arch over a stream: its deck, parapets, the arch's ring of voussoirs.
    span, spring, rise, wall = 2.6, 0.2, 1.3, 1.8
    for y in (-wall / 2, wall / 2):
        b.prism(arch(span, spring, rise, 0.35), 0.3, (0.0, y, 0.0), "cut_stone")
    b.box((7.2, wall + 0.3, 0.35), (0.0, 0.0, spring + rise + 0.55), "grey_ashlar")
    for x in (-3.3, 3.3):
        b.box((1.2, wall + 0.3, spring + rise + 0.4), (x, 0.0, (spring + rise + 0.4) / 2), "grey_ashlar")
    for y in (-(wall + 0.15) / 2, (wall + 0.15) / 2):
        b.box((7.2, 0.18, 0.45), (0.0, y, spring + rise + 0.95), "cut_stone")
    b.box((5.0, wall * 0.8, 0.06), (0.0, 0.0, 0.03), "ottoman_tile_blue")


def wagon_rail(b):
    # A stretch of wagon way: timber sleepers on a gravel bed, two iron-capped rails along it.
    # (short and broad, so it reads at the icon's size)
    b.box((3.6, 2.4, 0.2), (0.0, 0.0, 0.1), "grey_ashlar")
    for i in range(5):
        b.box((0.42, 2.1, 0.18), (-1.4 + i * 0.7, 0.0, 0.29), "dark_timber")
    for y in (-0.65, 0.65):
        b.box((3.8, 0.2, 0.2), (0.0, y, 0.48), "raw_wood")
        b.box((3.8, 0.14, 0.07), (0.0, y, 0.61), "iron")


def siege_workshop(b):
    # A timber shed open at its front, a treadwheel crane beside it, a ram's frame half built.
    b.box((4.2, 3.2, 0.2), (0.0, 0.4, 0.1), "cut_stone")
    for x in (-2.0, 2.0):
        b.box((0.24, 3.0, 2.4), (x, 0.4, 1.3), "dark_timber")
    b.box((4.2, 0.24, 2.4), (0.0, 1.9, 1.3), "dark_timber")
    b.prism([(-2.4, 2.5), (2.4, 2.5), (0.0, 3.7)], 3.6, (0.0, 0.4, 0.0), "thatch")
    # The crane: a treadwheel and its jib.
    b.cylinder(1.0, 0.3, (-3.1, -0.6, 1.15), "raw_wood", rot=(90, 0, 0), segments=12)
    b.cylinder(0.12, 0.5, (-3.1, -0.6, 1.15), "iron", rot=(90, 0, 0), segments=8)
    b.box((0.2, 0.2, 3.2), (-3.1, -0.95, 1.6), "dark_timber")
    b.box((2.2, 0.16, 0.16), (-2.2, -0.95, 3.1), "dark_timber", rot=(0, -15, 0))
    # The ram's frame before the shed.
    b.box((2.6, 0.16, 0.16), (0.3, -1.6, 0.9), "raw_wood")
    for x in (-0.8, 1.4):
        for y in (-2.1, -1.1):
            b.box((0.14, 0.14, 1.1), (x, y, 0.55), "raw_wood", rot=(0, 0, 0))
    b.cylinder(0.22, 2.6, (0.3, -1.6, 0.6), "dark_timber", rot=(0, 90, 0), segments=8)
    b.cylinder(0.26, 0.3, (1.7, -1.6, 0.6), "iron", rot=(0, 90, 0), segments=8)


PROPS = {f.__name__: f for f in (ger_cart, bridge, wagon_rail, siege_workshop)}
