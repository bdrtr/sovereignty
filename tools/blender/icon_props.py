"""What the icons show of the few things the game draws without a model of their own (roadmap
phase 7, "Son simge seti"): the Mongols' packed ger on its cart, a bridge, a stretch of wagon rail,
the siege workshop; and the four ages' emblems, of no nation's faith (the painted kingdom crown
bore a cross, the empire's a crescent). Built only for their icons (`icons.py`), with the shared atlas's swatches, as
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


def _cushion(b, z=0.0):
    """A cushion for a crown to rest on, gold buttons at its corners."""
    with b.at((0.0, 0.0, z), 45, (1.5, 1.5, 0.5)):
        b.ball(0.85, (0, 0, 0.85), "ottoman_tile_blue")
    for a in (0, 90, 180, 270):
        x, y = 1.2 * math.cos(math.radians(a)), 1.2 * math.sin(math.radians(a))
        b.ball(0.12, (x, y, z + 0.42), "gold_trim")


def _band(b, z, radius=0.78, height=0.34, gems=8):
    """A crown's gold band with gems set round it, red and blue in turn."""
    b.cylinder(radius, height, (0.0, 0.0, z + height / 2), "gold_trim", segments=16)
    for i in range(gems):
        a = math.radians(i * 360 / gems + 22.5)
        b.ball(0.07, (radius * math.cos(a), radius * math.sin(a), z + height / 2), "berry" if i % 2 else "ottoman_tile_blue")


def _points(b, z, count=6, radius=0.74, height=0.55):
    """A crown's points round its band: broad gold leaves, a pearl on each."""
    for i in range(count):
        a = i * 360 / count + 90
        x, y = radius * math.cos(math.radians(a)), radius * math.sin(math.radians(a))
        with b.at((x, y, z), a - 90):
            b.prism([(-0.26, 0.0), (0.26, 0.0), (0.0, height)], 0.06, (0, 0, 0), "gold_trim")
        b.ball(0.09, (x * 1.02, y * 1.02, z + height + 0.04), "whitewash")


def kingdom_age(b):
    # A king's open crown on a cushion: a gold band set with gems, six broad points each with a
    # pearl, a crimson cap within — no faith's sign.
    _cushion(b)
    z = 0.7
    with b.at((0.0, 0.0, z + 0.1), 0, (1.0, 1.0, 0.55)):
        b.ball(0.7, (0, 0, 0.0), "berry")
    _band(b, z)
    _points(b, z + 0.32)


def empire_age(b):
    # An emperor's closed crown on a cushion: the band, four arches meeting over a crimson cap, a
    # gold orb on top — no faith's sign.
    _cushion(b)
    z = 0.62
    _band(b, z, gems=10)
    with b.at((0.0, 0.0, z + 0.3), 0, (1.0, 1.0, 0.8)):
        b.ball(0.7, (0, 0, 0.0), "berry")
    for turn in (0, 45, 90, 135):
        with b.at((0.0, 0.0, z + 0.3), turn):
            b.prism([(x, zz) for x, zz in [(-0.76, 0.0), (-0.66, 0.0)]] + [(-0.66 * math.cos(math.radians(t)), 0.66 * math.sin(math.radians(t)) * 0.9) for t in range(10, 171, 20)] + [(0.66, 0.0), (0.76, 0.0)] + [(0.76 * math.cos(math.radians(t)), 0.76 * math.sin(math.radians(t)) * 0.9) for t in range(170, 9, -20)], 0.08, (0, 0, 0), "gold_trim")
    b.ball(0.16, (0.0, 0.0, z + 1.07), "gold_trim")
    b.ball(0.07, (0.0, 0.0, z + 1.27), "ottoman_tile_blue")


def sovereignty_age(b):
    # The sovereign's: two sceptres crossed behind a closed crown — over every nation, of none.
    for turn in (35, -35):
        with b.at((0.0, 0.35, 0.0), 0):
            with b.at((0.0, 0.0, 0.0)):
                rad = math.radians(turn)
                length = 2.0
                cx, cz = math.sin(rad) * length / 2, math.cos(rad) * length / 2
                b.cylinder(0.06, length, (cx, 0.0, cz + 0.1), "gold_trim", segments=6, rot=(0, turn, 0))
                b.ball(0.15, (math.sin(rad) * length, 0.0, math.cos(rad) * length + 0.1), "gold_trim")
                b.ball(0.07, (math.sin(rad) * (length + 0.16), 0.0, math.cos(rad) * (length + 0.16) + 0.1), "berry")
    z = 0.3
    _band(b, z, gems=10)
    with b.at((0.0, 0.0, z + 0.3), 0, (1.0, 1.0, 0.8)):
        b.ball(0.7, (0, 0, 0.0), "byzantine_purple")
    for turn in (0, 60, 120):
        with b.at((0.0, 0.0, z + 0.3), turn):
            b.prism([(-0.76, 0.0), (-0.66, 0.0)] + [(-0.66 * math.cos(math.radians(t)), 0.66 * math.sin(math.radians(t)) * 0.9) for t in range(10, 171, 20)] + [(0.66, 0.0), (0.76, 0.0)] + [(0.76 * math.cos(math.radians(t)), 0.76 * math.sin(math.radians(t)) * 0.9) for t in range(170, 9, -20)], 0.08, (0, 0, 0), "gold_trim")
    b.ball(0.18, (0.0, 0.0, z + 1.07), "gold_trim")


def industrial_age(b):
    # A cogwheel of iron, a small gold crown on its hub: the age of the machine.
    with b.at((0.0, 0.0, 1.3), 0):
        b.cylinder(1.0, 0.3, (0, 0, 0), "steel", rot=(90, 0, 0), segments=24)
        for i in range(12):
            a = i * 30
            b.box((0.3, 0.3, 0.32), (1.08 * math.cos(math.radians(a)), 0.0, 1.08 * math.sin(math.radians(a))), "steel", rot=(0, -a, 0))
        b.cylinder(0.5, 0.36, (0, 0, 0), "iron", rot=(90, 0, 0), segments=16)
        with b.at((0.0, -0.3, -0.42), 0, (0.62, 0.62, 0.62)):
            with b.at((0.0, 0.0, 0.1), 0, (1.0, 1.0, 0.55)):
                b.ball(0.7, (0, 0, 0.0), "berry")
            _band(b, 0.0, gems=6)
            _points(b, 0.32, count=5)


PROPS = {f.__name__: f for f in (ger_cart, bridge, wagon_rail, siege_workshop, kingdom_age, empire_age, sovereignty_age, industrial_age)}
#: How each age's emblem is seen: turned and raised, degrees (the rest as their kind).
VIEWS = {"kingdom_age": (25.0, 26.0), "empire_age": (25.0, 24.0), "sovereignty_age": (12.0, 16.0), "industrial_age": (10.0, 8.0)}
