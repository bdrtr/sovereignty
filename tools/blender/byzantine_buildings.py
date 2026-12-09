"""The Byzantine buildings of every age, assembled from the kit (kit_byzantine.py).

The tribal age is a provincial town: plain brick on a stone plinth, low orange tile roofs, timber
sheds, a squat stone watchtower. The kingdom age goes up a storey in brick banded with pale stone
(the nation's striped wall), gains domes on windowed drums, arcades and the owner's labarum
(design document, sections 3 and 10; docs/art/moodboards.md, "Byzantium": the striped wall and the
low dome). The Industrial Age is a Byzantium that lived on: the banded wall three storeys high, iron
balconies, a campanile with its clock, brick stacks; its own kinds (factory, telegraph tower,
star fort) one model each. A building's footprint centre is its origin
and its door faces -Y (the camera); `<kind>` is its tribal model, `<kind>_kingdom` its kingdom one,
`<kind>_industrial` its Industrial one. The sea buildings stand on the shore, their
land half to -X and their water half to +X.

    blender --background --factory-startup --python tools/blender/byzantine_buildings.py -- [name ...]
    blender --background --factory-startup --python tools/blender/byzantine_buildings.py -- --sheet out.png [--row N] name ...

Builds through build_models.py's pipeline (footprint, budget, acceptance checks) into
assets/models/byzantine/ and assets/source/byzantine/; with no names, all of them. Exits 1 if any
fails.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import blockout  # noqa: E402
import build_models  # noqa: E402
import damage  # noqa: E402
import industrial as ind  # noqa: E402
import kit_byzantine as kit  # noqa: E402
from blockout import PLAYER, Builder  # noqa: E402

S = kit.STOREY
W = kit.WALL


# --- helpers -----------------------------------------------------------------------------------------

def block(b, w, d, storeys=1, z=0.0, bands=kit.BANDS, body=kit.BRICK, band=kit.STONE, corners=True):
    """The mass of a `w` x `d` building, `storeys` high: one block of `body` with the `bands` of
    `band` round every storey, stone piers at its corners. Its openings are kit bays set on its
    front (`facade`); its other sides are seen little from the camera and stay plain."""
    h = S * storeys
    b.box((w, d, h), (0, 0, z + h / 2), body)
    for k in range(storeys):
        for bz, bh in bands:
            ring(b, w + 0.04, d + 0.04, z + k * S + bz - bh / 2, bh, band)
    if corners:
        for x in (-w / 2 + W / 2, w / 2 - W / 2):
            for y in (-d / 2 + W / 2, d / 2 - W / 2):
                b.box((W + 0.12, W + 0.12, h - 0.1), (x, y, z + (h - 0.1) / 2), band)  # under the eaves


def ring(b, w, d, z, h, swatch):
    """A band `h` high round a `w` x `d` block from `z` up: its four sides only, open above and
    below, so a roof fallen in (damage.py) opens on the block's brick, not on a stone floor."""
    x, y = w / 2, d / 2
    verts = [(-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z)]
    verts += [(vx, vy, z + h) for vx, vy, _ in verts]
    b.mesh(verts, [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], swatch)


def facade(b, w, d, bays, z=0.0):
    """Kit wall bays along the front of a `w` x `d` block, left to right, each stretched or narrowed
    to its share of the width; None leaves that bay to the block."""
    bx = w / len(bays)
    for i, piece in enumerate(bays):
        if piece is not None:
            with b.at((-w / 2 + bx / 2 + bx * i, -d / 2 + W / 2, z), 0, (bx / kit.BAY, 1, 1)):
                piece(b)


def low_wall(b, x0, y0, x1, y1, h=1.3, body=kit.BRICK, cap=kit.STONE, t=0.4):
    """A yard wall from (x0, y0) to (x1, y1), along X or along Y, under a stone coping."""
    along_x = abs(x1 - x0) >= abs(y1 - y0)
    length = abs(x1 - x0) if along_x else abs(y1 - y0)
    mid = ((x0 + x1) / 2, (y0 + y1) / 2)
    size = (length, t, h) if along_x else (t, length, h)
    b.box(size, (mid[0], mid[1], h / 2), body)
    b.box((size[0] + 0.1, size[1] + 0.1, 0.14), (mid[0], mid[1], h + 0.07), cap)


def fence(b, points, h=1.2):
    """Posts and two rails in timber along the corners `points`."""
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        along_x = abs(x1 - x0) >= abs(y1 - y0)
        length = abs(x1 - x0) if along_x else abs(y1 - y0)
        n = max(1, round(length / 1.2))
        for k in range(n + 1):
            t = k / n
            b.box((0.14, 0.14, h), (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, h / 2), kit.DARK)
        for z in (0.45, h - 0.15):
            size = (length, 0.07, 0.09) if along_x else (0.07, length, 0.09)
            b.box(size, ((x0 + x1) / 2, (y0 + y1) / 2, z), kit.WOOD)


def awning(b, at, w=2.0, depth=1.0, z=2.2):
    """A striped awning in the owner's colour off a wall at `at` (its back edge, on the wall's
    face), sloping down toward -Y to two posts on the ground."""
    x, y = at
    drop = depth * 0.3
    with b.at((x, y, z)):
        b.box((w, depth + 0.1, 0.06), (0, -depth / 2, -drop / 2), PLAYER, rot=(-17, 0, 0))
        for k in range(-1, 2):
            b.box((w / 7, depth + 0.12, 0.02), (k * w / 3.2, -depth / 2, -drop / 2 + 0.04), kit.STONE, rot=(-17, 0, 0))
        for px in (-w / 2 + 0.06, w / 2 - 0.06):
            b.cylinder(0.04, z - drop, (px, -depth + 0.05, -(z + drop) / 2), kit.DARK, segments=4)


def hanging(b, at, w=1.0, h=1.4):
    """A cloth in the owner's colour hung flat on a wall's face from a gilded rod; `at` is the
    middle of its top on that face."""
    x, y, z = at
    b.box((w, 0.05, h), (x, y - 0.03, z - h / 2), PLAYER)
    b.box((w + 0.2, 0.08, 0.07), (x, y - 0.05, z + 0.02), kit.GOLD)


def labarum(b, at, scale=1.0):
    """The kit's labarum, the owner's cloth on a gilded crossbar under a cross, standing at `at`."""
    with b.at(at, 0, (scale, scale, scale)):
        kit.banner_pole(b)


def crusher(b, at):
    """An olive crusher: a round stone basin, a stone wheel on edge in it turned by a beam."""
    with b.at((at[0], at[1], 0.0)):
        b.cylinder(1.0, 0.6, (0, 0, 0.3), kit.STONE, segments=10)
        b.cylinder(0.85, 0.06, (0, 0, 0.6), kit.OLIVE, segments=10)
        b.cylinder(0.12, 0.9, (0, 0, 0.9), kit.DARK, segments=5)
        b.cylinder(0.5, 0.32, (0.42, 0, 0.98), kit.SAND, segments=10, rot=(0, 90, 0))
        b.box((2.6, 0.12, 0.12), (0.1, 0, 1.3), kit.DARK)


def horse(b, at, turn=0.0):
    """A horse standing, tethered, without a skeleton: a building's prop."""
    with b.at((at[0], at[1], 0.0), turn):
        b.box((0.5, 1.7, 0.65), (0, 0.05, 1.4), "horse_bay")
        b.box((0.56, 0.9, 0.12), (0, 0.15, 1.76), PLAYER)  # a saddle cloth
        for x in (-0.16, 0.16):
            for y in (-0.6, 0.65):
                b.box((0.13, 0.13, 1.1), (x, y, 0.55), "horse_bay")
        b.box((0.26, 0.32, 0.8), (0, -0.85, 1.8), "horse_bay", rot=(35, 0, 0))
        b.box((0.22, 0.55, 0.26), (0, -1.2, 2.1), "horse_bay")
        b.box((0.08, 0.1, 0.6), (0, 0.95, 1.3), kit.DARK, rot=(25, 0, 0))


def shield_rack(b, at, n=3):
    """A timber rack hung with round shields in the owner's colour, spears leant against it."""
    with b.at((at[0], at[1], 0.0)):
        w = 0.9 * n
        for x in (-w / 2, w / 2):
            b.box((0.12, 0.12, 1.6), (x, 0, 0.8), kit.DARK)
        b.box((w + 0.2, 0.1, 0.1), (0, 0, 1.45), kit.DARK)
        for k in range(n):
            x = -w / 2 + 0.45 + 0.9 * k
            b.cylinder(0.36, 0.06, (x, -0.1, 1.0), PLAYER, rot=(90, 0, 0), segments=8)
            b.cylinder(0.09, 0.08, (x, -0.14, 1.0), kit.GOLD, rot=(90, 0, 0), segments=6)
            b.cylinder(0.03, 2.4, (x + 0.2, 0.15, 1.25), kit.WOOD, rot=(8, 0, 0), segments=4)


def training_post(b, at):
    """A straw man to strike at: a post, a crossbar for arms, a stuffed sack."""
    with b.at((at[0], at[1], 0.0)):
        b.box((0.18, 0.18, 1.9), (0, 0, 0.95), kit.WOOD)
        b.box((0.9, 0.12, 0.12), (0, 0, 1.45), kit.WOOD)
        b.cylinder(0.24, 0.6, (0, 0, 1.3), "felt", segments=6)


# --- the six tribal-age kinds, tribal and kingdom ------------------------------------------------

def town_center(b):
    # A provincial kastron's hall behind a walled yard, a squat stone watchtower at its front
    # corner, a well in the yard; 10 x 10 m.
    with b.at((0, 2.4, 0)):
        block(b, 8.0, 4.4, bands=kit.PLAIN)
        facade(b, 8.0, 4.4, (kit.wall_plain_window, kit.wall_plain_door, kit.wall_plain_door, kit.wall_plain_window))
        with b.at((0, 0, S)):
            kit.hip_roof(b, 8.0, 4.4, rise=1.5, eave=0.35)
        awning(b, (1.0, -2.2 - kit.FACE), 1.8, 1.0, 2.3)
    with b.at((-3.3, -3.3, 0)):
        kit.watchtower(b)
    hanging(b, (-3.3, -4.92, 5.5), 1.1, 1.5)
    low_wall(b, -1.7, -4.75, -1.0, -4.75)
    low_wall(b, 1.0, -4.75, 4.9, -4.75)
    low_wall(b, 4.75, -4.9, 4.75, 0.2)
    low_wall(b, -4.75, -1.7, -4.75, 0.2)
    for x in (-1.0, 1.0):
        b.box((0.55, 0.55, 2.0), (x, -4.75, 1.0), kit.STONE)
    with b.at((2.6, -2.4, 0)):
        kit.well_head(b)
    with b.at((3.7, -0.4, 0), 90, (0.8, 0.8, 0.8)):
        kit.amphorae(b)
    labarum(b, (1.6, -4.4, 0))


def town_center_kingdom(b):
    # The hall gone up a storey in banded brick under a leaded dome, its watchtower now a
    # crenellated tower hung with the owner's colour, an arched gate and a phiale in the yard.
    with b.at((0, 2.4, 0)):
        block(b, 8.0, 4.4, storeys=2)
        facade(b, 8.0, 4.4, (kit.wall_window, kit.wall_door, kit.wall_door, kit.wall_window))
        facade(b, 8.0, 4.4, (kit.wall_window, None, None, kit.wall_window), z=S)
        hanging(b, (0, -2.2 - kit.FACE, 2 * S - 0.3), 1.8, 1.4)
        with b.at((0, 0, 2 * S)):
            kit.hip_roof(b, 8.0, 4.4, rise=1.4, eave=0.35)
        with b.at((0, 0.1, 2 * S + 0.3)):
            kit.dome_lead(b)
    with b.at((-3.3, -3.3, 0), 0, (0.8, 0.8, 0.9)):
        kit.tower_square(b)
    low_wall(b, -1.7, -4.75, -1.3, -4.75, h=1.6)
    low_wall(b, 1.3, -4.75, 4.9, -4.75, h=1.6)
    low_wall(b, 4.75, -4.9, 4.75, 0.2, h=1.6)
    low_wall(b, -4.75, -1.7, -4.75, 0.2, h=1.6)
    b.prism(kit.arch_ring(1.0, 1.35, 1.9, 6), 0.55, (0, -4.75, 0), kit.STONE)  # the gate
    with b.at((2.8, -2.0, 0), 0, (0.8, 0.8, 0.8)):
        kit.phiale(b)
    labarum(b, (1.75, -4.25, 0))


def house(b):
    # A plain brick cottage under a hipped tile roof, an awning in the owner's colour over its
    # door, oil jars by the wall; 4 x 4 m.
    with b.at((0, 0.2, 0)):
        block(b, 3.4, 3.0, bands=kit.PLAIN)
        facade(b, 3.4, 3.0, (kit.wall_plain_door, kit.wall_plain_window))
        with b.at((0, 0, S)):
            kit.hip_roof(b, 3.4, 3.0, rise=1.1, eave=0.3)
        awning(b, (-0.85, -1.5 - kit.FACE), 1.3, 0.6, 2.1)
    with b.at((1.1, -1.75, 0), 0, (0.6, 0.6, 0.6)):
        kit.amphorae(b)


def house_kingdom(b):
    # The cottage gone up a storey in banded brick, a timber balcony hung with the owner's colour.
    with b.at((0, 0.45, 0)):
        block(b, 3.4, 2.8, storeys=2)
        facade(b, 3.4, 2.8, (kit.wall_door, kit.wall_window))
        facade(b, 3.4, 2.8, (kit.wall_window, kit.wall_window), z=S)
        with b.at((0, -1.4, S), 0, (0.85, 0.8, 1.0)):
            kit.balcony(b)
        hanging(b, (0.0, -1.4 - 0.78, S + 0.95), 1.2, 0.8)
        with b.at((0, 0, 2 * S)):
            kit.hip_roof(b, 3.4, 2.8, rise=1.0, eave=0.3)


def barracks(b):
    # A long plain barrack hall behind an open drill ground fenced in timber: straw men to strike,
    # a rack of shields in the owner's colour; 8 x 8 m.
    with b.at((0, 2.2, 0)):
        block(b, 7.2, 3.4, bands=kit.PLAIN)
        facade(b, 7.2, 3.4, (kit.wall_plain_window, kit.wall_plain_door, kit.wall_plain_window, kit.wall_plain_window))
        with b.at((0, 0, S)):
            kit.hip_roof(b, 7.2, 3.4, rise=1.3, eave=0.3)
    fence(b, [(-1.2, -3.7), (-3.6, -3.7), (-3.6, 0.4)])
    fence(b, [(1.2, -3.7), (3.6, -3.7), (3.6, 0.4)])
    for x in (-2.2, -0.6):
        training_post(b, (x, -1.6))
    shield_rack(b, (2.0, -1.0))
    labarum(b, (-1.2, -3.4, 0))


def barracks_kingdom(b):
    # The hall up a storey in banded brick, the drill ground walled with crenellated outer walls,
    # the owner's labara at its gate.
    with b.at((0, 2.2, 0)):
        block(b, 7.2, 3.4, storeys=2)
        facade(b, 7.2, 3.4, (kit.wall_window, kit.wall_door, kit.wall_window, kit.wall_window))
        facade(b, 7.2, 3.4, (kit.wall_window, None, None, kit.wall_window), z=S)
        hanging(b, (0, -1.7 - kit.FACE, 2 * S - 0.3), 1.6, 1.6)
        with b.at((0, 0, 2 * S)):
            kit.hip_roof(b, 7.2, 3.4, rise=1.3, eave=0.3)
    for x in (-2.75, 2.75):
        with b.at((x, -3.4, 0), 0, (1.25, 1, 1)):
            kit.outer_wall(b)
    for x, turn in ((-3.5, -90), (3.5, 90)):
        for y in (-2.0, -0.2):
            with b.at((x, y, 0), turn, (0.9, 1, 1)):
                kit.outer_wall(b)
    shield_rack(b, (1.4, -0.6))
    training_post(b, (-1.4, -1.0))
    for x in (-1.8, 1.8):
        labarum(b, (x, -3.4, 3.2), 0.8)


def lumber_camp(b):
    # A timber shed under a lean-to tile roof against a low brick back wall, the owner's cloth on
    # its beam; before it the logs stacked in the open, a log on the sawhorse, a chopping block and
    # a cypress; 6 x 6 m.
    b.box((5.2, 0.4, 1.8), (0, 2.3, 0.9), kit.BRICK)
    b.box((5.3, 0.5, 0.14), (0, 2.3, 1.87), kit.STONE)
    for x in (-2.4, 0.0, 2.4):
        b.box((0.22, 0.22, 2.6), (x, 2.0, 1.3), kit.WOOD)
        b.box((0.22, 0.22, 2.0), (x, 0.4, 1.0), kit.WOOD)
    b.box((5.6, 2.3, 0.14), (0, 1.2, 2.3), kit.TILE, rot=(-15, 0, 0))
    b.box((5.0, 0.18, 0.18), (0, 0.4, 2.0), kit.DARK)  # its front beam
    b.box((3.6, 0.05, 0.55), (0, 0.29, 1.65), PLAYER)
    for x in (-1.6, -0.9, -0.2, 0.5, 1.2):  # cut timber under the shed
        b.box((0.3, 1.4, 0.3), (x, 1.3, 0.15), kit.WOOD)
    # The log pile in the open: three courses along X.
    for k, n in enumerate((5, 4, 3)):
        for i in range(n):
            x = -1.4 + 0.27 * k + 0.55 * i
            b.cylinder(0.27, 2.6, (x - 0.4, -0.9, 0.27 + 0.47 * k), kit.WOOD, rot=(90, 0, 0), segments=6)
    with b.at((1.9, -1.4, 0)):  # a sawhorse with a log on it
        for y in (-0.5, 0.5):
            b.box((0.9, 0.1, 0.1), (0, y, 0.45), kit.DARK, rot=(0, 55, 0))
            b.box((0.9, 0.1, 0.1), (0, y, 0.45), kit.DARK, rot=(0, -55, 0))
        b.cylinder(0.22, 1.8, (0, 0, 0.85), kit.WOOD, rot=(90, 0, 0), segments=6)
    b.cylinder(0.42, 0.55, (1.0, -2.5, 0.27), kit.WOOD, segments=8)  # chopping block
    b.box((0.08, 0.6, 0.08), (1.0, -2.5, 0.7), kit.IRON, rot=(40, 0, 0))  # the axe in it
    with b.at((2.5, 2.3, 0), 0, (0.8, 0.8, 0.75)):
        kit.cypress(b)


def lumber_camp_kingdom(b):
    # The shed walled at the back in banded brick, a brick timber store on its posts above, a saw
    # pit before it, the owner's labarum.
    with b.at((0, 1.8, 0), 180):
        for x in (-2.0, 0.0, 2.0):
            with b.at((x, 0, 0)):
                kit.wall(b)
    for x in (-2.4, 0.0, 2.4):
        b.box((0.26, 0.26, 2.8), (x, -0.6, 1.4), kit.STONE)
    b.box((6.0, 2.9, 0.2), (0, 0.6, 2.9), kit.DARK)  # the store's floor
    with b.at((0, 0.9, 3.0)):
        b.box((5.4, 2.0, 1.5), (0, 0, 0.75), kit.BRICK)
        b.box((5.44, 2.04, 0.22), (0, 0, 0.75), kit.STONE)
        with b.at((0, 0, 1.5)):
            kit.hip_roof(b, 5.4, 2.0, rise=0.8, eave=0.3)
    for x, z in ((-1.6, 0.3), (-1.0, 0.3), (-0.4, 0.3), (0.2, 0.3), (-1.3, 0.8), (-0.7, 0.8), (-0.1, 0.8)):
        b.cylinder(0.28, 2.4, (x, 0.5, z), kit.WOOD, rot=(90, 0, 0), segments=6)
    b.box((2.2, 0.8, 0.3), (1.3, -2.0, 0.15), kit.DARK)  # saw pit
    b.box((0.06, 0.06, 1.6), (1.3, -2.0, 0.9), kit.IRON)
    hanging(b, (-1.0, 0.9 - 1.0 - 0.02, 4.3), 1.4, 1.0)
    labarum(b, (-1.6, -2.4, 0))


def mill(b):
    # An olive mill: a plain brick mill house, an olive crusher in the yard, oil jars, an olive
    # tree; 6 x 6 m.
    with b.at((0.4, 1.1, 0)):
        block(b, 4.0, 3.4, bands=kit.PLAIN)
        facade(b, 4.0, 3.4, (kit.wall_plain_door, kit.wall_plain_window))
        with b.at((0, 0, S)):
            kit.hip_roof(b, 4.0, 3.4, rise=1.2, eave=0.35)
        awning(b, (-1.0, -1.7 - kit.FACE), 1.6, 0.9, 2.2)
    crusher(b, (-1.4, -1.6))
    with b.at((1.7, -2.0, 0), 0, (0.8, 0.8, 0.8)):
        kit.amphorae(b)
    with b.at((-2.2, 1.7, 0), 0, (0.7, 0.7, 0.7)):
        kit.olive_tree(b)


def mill_kingdom(b):
    # The mill gone up a storey in banded brick under a hipped roof, its jars under an awning,
    # vines along the side, the owner's labarum.
    with b.at((0.4, 1.1, 0)):
        block(b, 4.0, 3.4, storeys=2)
        facade(b, 4.0, 3.4, (kit.wall_door, kit.wall_window))
        facade(b, 4.0, 3.4, (kit.wall_window, kit.wall_window), z=S)
        with b.at((0, 0, 2 * S)):
            kit.hip_roof(b, 4.0, 3.4, rise=1.1, eave=0.35)
    crusher(b, (-1.4, -1.6))
    awning(b, (1.7, -1.3), 1.8, 1.0, 1.9)
    with b.at((1.7, -1.9, 0), 0, (0.8, 0.8, 0.8)):
        kit.amphorae(b)
    for y in (-0.2, 1.8):
        with b.at((-2.5, y, 0), 90):
            kit.vine_row(b)
    labarum(b, (-0.2, -2.6, 0), 0.9)


def _headframe(b, at, h=3.4):
    """A timber headframe over a mine shaft: two raking legs each side, a wheel at the top, a
    rope down into the dark mouth."""
    with b.at((at[0], at[1], 0.0)):
        b.box((1.8, 1.8, 0.3), (0, 0, 0.15), kit.STONE)
        b.box((1.1, 1.1, 0.05), (0, 0, 0.31), kit.DARK)  # the shaft's mouth
        for x in (-0.8, 0.8):
            for y, tilt in ((-0.6, 14), (0.6, -14)):
                b.box((0.16, 0.16, h), (x, y, h / 2 + 0.1), kit.WOOD, rot=(tilt, 0, 0))
        b.box((1.8, 0.2, 0.2), (0, 0, h), kit.DARK)
        b.cylinder(0.55, 0.1, (0, 0, h + 0.3), kit.DARK, rot=(0, 90, 0), segments=10)
        b.cylinder(0.025, h, (0, -0.5, h / 2 + 0.3), "felt", segments=4)


def _ore_cart(b, at, turn=0.0):
    with b.at((at[0], at[1], 0.0), turn):
        b.box((0.9, 1.3, 0.55), (0, 0, 0.55), kit.WOOD)
        b.box((0.95, 0.1, 0.08), (0, -0.66, 0.85), kit.IRON)
        b.cylinder(0.65, 0.4, (0, 0, 0.9), kit.GOLD, segments=6, top=0.15)  # heaped ore
        for x in (-0.5, 0.5):
            for y in (-0.4, 0.4):
                b.cylinder(0.22, 0.08, (x, y, 0.22), kit.DARK, rot=(0, 90, 0), segments=6)


def mining_camp(b):
    # A timber headframe over the shaft, ore carts heaped with ore on their rails before a timber
    # shed under a hipped tile roof against a low brick wall, a heap of tailings; 6 x 6 m.
    for x in (-2.4, 0.2):
        for y in (0.9, 2.3):
            b.box((0.22, 0.22, 2.4), (x, y, 1.2), kit.WOOD)
    with b.at((-1.1, 1.6, 2.4)):
        kit.hip_roof(b, 2.8, 1.6, rise=0.8, eave=0.35)
    b.box((3.0, 0.3, 1.3), (-1.1, 2.4, 0.65), kit.BRICK)
    b.box((3.1, 0.4, 0.12), (-1.1, 2.4, 1.36), kit.STONE)
    b.box((2.6, 0.05, 0.6), (-1.1, 0.78, 1.95), PLAYER)
    b.box((1.0, 1.0, 0.8), (-1.8, 1.6, 0.4), kit.WOOD)  # tools and props under it
    _headframe(b, (1.6, 1.3))
    for x in (-0.95, -0.35):  # the rails out of the shaft
        b.box((0.08, 2.2, 0.08), (x + 2.25, -0.7, 0.04), kit.IRON)
    _ore_cart(b, (1.6, -0.9))
    _ore_cart(b, (-1.3, -1.4), 20)
    b.cylinder(0.9, 0.8, (1.9, -2.5, 0.4), kit.STONE, segments=7, top=0.25)  # tailings


def mining_camp_kingdom(b):
    # The shed walled at the back in banded brick on stone piers, a little domed assay house hung
    # with the owner's colour beside the headframe, the carts on their rails, the owner's labarum.
    with b.at((-1.3, 2.4, 0), 180):
        kit.wall(b)
    for x in (-2.4, -0.2):
        b.box((0.3, 0.3, 2.7), (x, 1.0, 1.35), kit.STONE)
    with b.at((-1.3, 1.6, 2.7)):
        kit.hip_roof(b, 2.6, 1.8, rise=0.8, eave=0.35)
    b.box((1.0, 1.0, 0.8), (-1.8, 1.7, 0.4), kit.WOOD)
    with b.at((1.6, 1.5, 0)):  # the assay house
        block(b, 2.2, 2.0, corners=False)
        facade(b, 2.2, 2.0, (kit.wall_door,))
        b.cylinder(0.9, 0.5, (0, 0, S + 0.25), kit.BRICK, segments=8)
        b.cylinder(0.94, 0.12, (0, 0, S + 0.5), kit.STONE, segments=8)
        b.dome(0.95, (0, 0, S + 0.56), kit.TILE, segments=8, rings=2, rise=0.7)
        kit.cross(b, S + 1.26, 0.5)
    hanging(b, (1.6, 0.5 - kit.FACE, 2.5), 1.4, 0.7)
    _headframe(b, (-1.0, -0.6), 3.8)
    for x in (-1.3, -0.7):
        b.box((0.08, 1.8, 0.08), (x, -2.2, 0.04), kit.IRON)
    _ore_cart(b, (-1.0, -2.2))
    _ore_cart(b, (1.1, -1.4), -25)
    b.cylinder(0.7, 0.7, (2.2, -2.4, 0.35), kit.STONE, segments=7, top=0.25)
    labarum(b, (-2.5, -2.3, 0), 0.9)



# --- the six tribal-age kinds in the Industrial Age -------------------------------------------------
# A Byzantium that lived on (design document, section 3: the designer's own "living Byzantium"):
# the banded wall carried up three storeys, round-arched windows in rows, iron balconies and
# railings, a campanile with its clock where the kingdom had a crenellated tower, leaded domes kept;
# the camps turn to steam, banded engine houses and brick stacks.

def window_row(b, w, d, n, z, width=0.7, spring=0.75, frame=kit.STONE):
    """`n` round-arched windows spaced evenly along the front of a `w` x `d` block, on its storey
    from `z`: the opening, its frame and its sill on the block's own wall. A third of a kit bay's
    triangles, for buildings with many windows."""
    y = -d / 2 - 0.02
    for i in range(n):
        x = -w / 2 + w * (i + 0.5) / n
        b.prism(kit.round_arch(width, spring, 4), 0.05, (x, y - 0.01, z + 1.0), kit.DARK)
        b.prism(kit.arch_ring(width / 2, width / 2 + 0.14, spring, 4), 0.06, (x, y - 0.02, z + 1.0), frame)
        b.box((width + 0.25, 0.14, 0.08), (x, y - 0.04, z + 0.98), frame)


def _cross(b, z, size=1.0):
    """A gilded cross on a rod, without the kit's ball: for the buildings already at their budget."""
    b.box((0.08 * size, 0.08 * size, 0.9 * size), (0, 0, z + 0.45 * size), kit.GOLD)
    b.box((0.44 * size, 0.08 * size, 0.08 * size), (0, 0, z + 0.62 * size), kit.GOLD)


def _labarum(b, at):
    """The kit's labarum with the cheaper cross (`_cross`)."""
    with b.at(at):
        b.cylinder(0.06, 5.4, (0, 0, 2.7), kit.DARK, segments=5)
        b.box((1.3, 0.08, 0.08), (0, -0.06, 4.95), kit.GOLD)
        b.prism([(-0.55, -1.4), (0, -1.1), (0.55, -1.4), (0.55, 0), (-0.55, 0)], 0.04, (0, -0.1, 4.9), PLAYER)
        _cross(b, 5.4, 0.5)


def _dome(b):
    """A leaded dome on a plain drum, crowned with a cross: the kit's, without the drum's windows."""
    b.cylinder(1.6, 1.1, (0, 0, 0.55), kit.BRICK, segments=10)
    b.cylinder(1.7, 0.14, (0, 0, 1.17), kit.STONE, segments=10)
    b.dome(1.66, (0, 0, 1.24), kit.LEAD, segments=10, rings=3, rise=1.1)
    _cross(b, 2.3, 0.8)


def _campanile(b, height=11.0):
    """A banded bell tower at the origin: brick with stone bands, its clock to the front under an
    open belfry of round arches, a tile pyramid and a cross."""
    shaft = height - 3.4
    b.box((1.9, 1.9, 0.5), (0, 0, 0.25), kit.STONE)
    b.box((1.6, 1.6, shaft), (0, 0, shaft / 2), kit.BRICK)
    for z in range(1, int(shaft / 1.4) + 1):
        b.box((1.64, 1.64, 0.2), (0, 0, z * 1.4), kit.STONE)
    ind.clock(b, (0, -0.83, shaft - 0.75), 0.55, face=kit.MARBLE, rim=kit.GOLD)
    b.box((1.1, 1.1, 1.5), (0, 0, shaft + 0.75), kit.DARK)  # the belfry's dark inside, seen through its arches
    for k in range(4):  # the belfry: a pier at each corner, a round arch on each face
        with b.at((0, 0, shaft), 90 * k):
            b.box((0.36, 0.36, 1.5), (-0.62, -0.62, 0.75), kit.BRICK)
            b.prism(kit.arch_ring(0.44, 0.62, 1.0, 4), 0.3, (0, -0.65, 0), kit.STONE)
    b.box((1.8, 1.8, 0.3), (0, 0, shaft + 1.75), kit.STONE)
    with b.at((0, 0, shaft + 1.9)):
        kit._pyramid(b, 0.9, 1.2, kit.TILE, eave=0.15)
        _cross(b, 1.2, 0.8)


def town_center_industrial(b):
    # The city's *praetorium*: a banded hall three storeys high, round-arched windows in rows, a
    # portico of marble columns before its door with a railed terrace on it, a leaded dome on its
    # roof; a campanile with its clock at the square's corner, the square railed in iron with gas
    # lamps at the gate; 10 x 10 m.
    with b.at((0, 2.6, 0)):
        block(b, 8.0, 4.0, storeys=3)
        window_row(b, 8.0, 4.0, 2, 0.0)
        for z in (S, 2 * S):
            window_row(b, 8.0, 4.0, 4, z)
        with b.at((0, -2.0, 0)):
            b.prism(kit.round_arch(1.3, 1.6, 4), 0.05, (0, -0.03, 0), kit.DARK)  # the door, between the windows
            b.prism(kit.arch_ring(0.65, 0.85, 1.6, 4), 0.06, (0, -0.04, 0), kit.MARBLE)
        for x in (-1.9, 1.9):
            with b.at((x, -3.2, 0)):
                kit.column(b, 3.0)
        b.box((4.4, 1.5, 0.22), (0, -2.75, 3.11), kit.STONE)  # the terrace on the portico
        with b.at((0, 0, 3.22)):
            ind.railing(b, -2.1, 2.1, -3.45, height=0.8, spacing=1.4)
        hanging(b, (0, -3.5, 4.0), 1.6, 0.6)
        with b.at((0, 0, 3 * S)):
            kit.hip_roof(b, 8.0, 4.0, rise=1.3, eave=0.35)
        with b.at((0, 0.1, 3 * S + 0.3)):
            _dome(b)
    with b.at((-3.6, -2.9, 0)):
        _campanile(b)
    ind.railing(b, -4.8, -1.2, -4.8, spacing=1.2)
    ind.railing(b, 1.2, 4.8, -4.8, spacing=1.2)
    for x in (-1.2, 1.2):
        b.box((0.55, 0.55, 1.7), (x, -4.8, 0.85), kit.STONE)
        ind.gas_lamp(b, (x * 1.6, -4.3))
    _labarum(b, (3.0, -3.6, 0))


def house_industrial(b):
    # A townhouse of the living city: three banded storeys, an iron-railed balcony along each upper
    # floor, the owner's cloth hung on the first, a hipped tile roof and its chimney; 4 x 4 m.
    with b.at((0, 0.3, 0)):
        block(b, 3.4, 3.0, storeys=3)
        facade(b, 3.4, 3.0, (kit.wall_door, kit.wall_window))
        for z in (S, 2 * S):
            facade(b, 3.4, 3.0, (kit.wall_window, kit.wall_window), z=z)
            b.box((3.0, 0.7, 0.12), (0, -1.5 - 0.35, z + 0.06), kit.STONE)
            with b.at((0, 0, z + 0.12)):
                ind.railing(b, -1.45, 1.45, -1.5 - 0.65, height=0.8, spacing=0.42)
        b.box((1.0, 0.04, 0.6), (0.6, -2.19, S + 0.55), PLAYER)
        with b.at((0, 0, 3 * S)):
            kit.hip_roof(b, 3.4, 3.0, rise=1.0, eave=0.3)
        b.box((0.5, 0.5, 1.5), (0.9, 0.7, 3 * S + 0.65), kit.BRICK)  # the chimney
        b.box((0.6, 0.6, 0.12), (0.9, 0.7, 3 * S + 1.4), kit.STONE)


def barracks_industrial(b):
    # Barracks for a standing army: a two-storey banded block across the back between square corner
    # towers a storey higher under tile pyramids, the parade ground railed in iron, a field gun, the
    # labarum at the gate; 8 x 8 m.
    with b.at((0, 2.4, 0)):
        block(b, 4.6, 3.0, storeys=2)
        facade(b, 4.6, 3.0, (None, kit.wall_door, None))
        window_row(b, 4.6, 3.0, 2, 0.0, width=0.6)
        window_row(b, 4.6, 3.0, 3, S, width=0.6)
        hanging(b, (0, -1.5 - kit.FACE, 2 * S - 0.3), 1.4, 1.2)
        with b.at((0, 0, 2 * S)):
            kit.hip_roof(b, 4.6, 3.0, rise=0.9, eave=0.3)
    for x in (-3.0, 3.0):
        with b.at((x, 2.2, 0)):
            block(b, 1.8, 3.4, storeys=3)
            for z in (0.0, S, 2 * S):
                window_row(b, 1.8, 3.4, 1, z, width=0.6)
            with b.at((0, 0, 3 * S)):
                kit.hip_roof(b, 1.8, 3.4, rise=1.4, eave=0.12)
    ind.railing(b, -3.8, -1.0, -3.8)
    ind.railing(b, 1.0, 3.8, -3.8)
    for x in (-1.0, 1.0):
        b.box((0.5, 0.5, 1.8), (x, -3.8, 0.9), kit.STONE)
        labarum(b, (x, -3.8, 1.8), 0.6)
    ind.field_gun(b, (1.9, -1.4), carriage=kit.DARK)


def lumber_camp_industrial(b):
    # The steam sawmill: a brick hall open to the front between banded piers under a low gable
    # roof, its boiler and stack at the back; the circular saw at its bench in the yard, logs in,
    # planks out, the owner's labarum; 6 x 6 m.
    with b.at((0, 0.9, 0)):
        b.box((5.0, 0.4, 2.6), (0, 1.3, 1.3), kit.BRICK)
        for x in (-2.3, 2.3):
            b.box((0.4, 3.0, 2.6), (x, 0, 1.3), kit.BRICK)
        for x in (-2.3, -0.75, 0.75, 2.3):
            b.box((0.5, 0.5, 2.6), (x, -1.3, 1.3), kit.STONE if x in (-2.3, 2.3) else kit.BRICK)
        for z in (0.9, 1.8):
            ring(b, 5.04, 3.04, z, 0.2, kit.STONE)
        b.box((5.1, 0.5, 0.3), (0, -1.3, 2.45), kit.STONE)  # the lintel
        with b.at((0, 0, 2.6)):
            kit.gable_roof(b, 5.0, 3.0, eave=0.35)
        b.cylinder(0.45, 1.8, (-1.2, 0.4, 0.7), kit.IRON, rot=(90, 0, 0), segments=8)  # the boiler
    ind.smokestack(b, (-1.9, 2.5, 0), 7.5, radius=0.3, swatch=kit.BRICK)
    b.box((2.0, 0.8, 0.8), (-1.0, -1.7, 0.4), kit.DARK)  # the saw bench
    ind.wheel(b, (-1.0, -1.7, 1.1), 0.45, "steel", spokes=2, segments=8, thickness=0.06)
    for x, z in ((1.0, 0.28), (1.6, 0.28), (1.3, 0.76)):
        b.cylinder(0.28, 2.2, (x, -1.6, z), kit.WOOD, rot=(90, 0, 0), segments=6)
    for z in (0.1, 0.3, 0.5):
        b.box((2.0, 0.9, 0.16), (-1.0, -2.7, z), kit.WOOD)  # sawn planks
    labarum(b, (2.6, -2.5, 0), 0.9)


def mill_industrial(b):
    # The steam oil and flour mill: a banded block two storeys high, round-arched windows, its
    # hoist over the loading door, the engine house and its stack at the side; the old crusher kept
    # in the yard, jars under an awning, the owner's labarum; 6 x 6 m.
    with b.at((-0.6, 1.2, 0)):
        block(b, 3.8, 3.2, storeys=2)
        facade(b, 3.8, 3.2, (kit.wall_window, kit.wall_door))
        facade(b, 3.8, 3.2, (kit.wall_window, kit.wall_window), z=S)
        b.box((0.12, 0.9, 0.12), (0.95, -2.0, 2 * S - 0.4), kit.DARK)  # the hoist beam
        with b.at((0, 0, 2 * S)):
            kit.gable_roof(b, 3.8, 3.2, eave=0.3)
    with b.at((2.1, 1.4, 0)):  # the engine house
        block(b, 1.6, 2.0, bands=kit.PLAIN, corners=False)
        with b.at((0, 0, S)):
            kit.hip_roof(b, 1.6, 2.0, rise=0.6, eave=0.2)
    ind.smokestack(b, (2.2, 2.6, 0), 8.0, radius=0.32, swatch=kit.BRICK)
    with b.at((-1.6, -1.9, 0), 0, (0.8, 0.8, 0.8)):
        crusher(b, (0, 0))
    awning(b, (1.7, -0.3), 1.8, 1.0, 1.9)
    with b.at((1.7, -0.9, 0), 0, (0.8, 0.8, 0.8)):
        kit.amphorae(b)
    labarum(b, (0.3, -2.6, 0), 0.9)


def mining_camp_industrial(b):
    # The pit: an iron headframe over the shaft with its wheel to the camera, the winding engine's
    # banded house and stack behind, a track out of the shaft with an ore cart, the spoil heap,
    # the owner's labarum; 6 x 6 m.
    b.box((1.8, 1.6, 0.3), (-1.0, -0.2, 0.15), kit.STONE)  # the shaft's collar
    b.box((1.2, 1.0, 0.06), (-1.0, -0.2, 0.31), kit.DARK)
    ind.headframe(b, (-1.0, -0.2), height=5.6, run=2.8)
    with b.at((1.7, 1.7, 0)):
        block(b, 2.2, 2.0, storeys=1)
        facade(b, 2.2, 2.0, (kit.wall_window,))
        with b.at((0, 0, S)):
            kit.gable_roof(b, 2.2, 2.0, eave=0.2)
    hanging(b, (1.7, 0.7 - kit.FACE, 2.6), 1.2, 0.5)
    ind.smokestack(b, (-2.3, 2.2, 0), 7.0, radius=0.3, swatch=kit.BRICK)
    ind.rails(b, -1.0, -2.8, -0.9)
    ind.ore_cart(b, (-1.0, -2.0))
    for (x, y, r) in ((1.6, -1.9, 0.9), (2.3, -1.3, 0.6)):  # the spoil heap
        b.cylinder(r, r * 0.9, (x, y, r * 0.45), kit.SAND, segments=7, top=r * 0.2)
    labarum(b, (0.3, -2.6, 0), 0.9)

# --- the kingdom-age kinds: one model each --------------------------------------------------------

def archery_range(b):
    # A long range: a shooting gallery of timber posts under a hipped tile roof against a banded
    # back wall, three big straw targets with their centres in the owner's colour down the yard,
    # low brick walls along its sides; 8 x 8 m.
    with b.at((0, 2.3, 0)):
        b.box((7.2, 0.45, S), (0, 1.1, S / 2), kit.BRICK)
        for bz, bh in kit.BANDS:
            b.box((7.24, 0.49, bh), (0, 1.1, bz), kit.STONE)
        for x in (-3.4, -1.15, 1.15, 3.4):
            b.box((0.26, 0.26, S), (x, -1.0, S / 2), kit.WOOD)
        b.box((7.2, 0.24, 0.24), (0, -1.0, S - 0.12), kit.DARK)
        b.box((7.0, 2.2, 0.2), (0, 0.05, 0.1), kit.WOOD)  # the gallery's floor
        with b.at((0, 0.05, S)):
            kit.hip_roof(b, 7.2, 2.6, rise=1.0, eave=0.3)
        b.box((2.4, 0.05, 0.6), (0, -1.14, S - 0.55), PLAYER)
        for x in (-2.6, -2.2):  # arrows in a basket
            b.cylinder(0.25, 0.6, (x, -0.3, 0.5), "thatch", segments=6)
    low_wall(b, -3.6, -3.9, -3.6, 1.0)
    low_wall(b, 3.6, -3.9, 3.6, 1.0)
    for x in (-2.2, 0.0, 2.2):
        for dx in (-0.45, 0.45):
            b.box((0.1, 0.1, 1.5), (x + dx, -2.9, 0.75), kit.DARK, rot=(-12, 0, 0))
        b.cylinder(0.85, 0.3, (x, -3.0, 1.45), "thatch", rot=(80, 0, 0), segments=10)
        b.cylinder(0.55, 0.32, (x, -3.0, 1.45), "felt", rot=(80, 0, 0), segments=10)
        b.cylinder(0.25, 0.34, (x, -3.0, 1.45), PLAYER, rot=(80, 0, 0), segments=8)
    labarum(b, (3.0, 0.5, 0))


def stable(b):
    # A long banded stable with an arched door to every stall under a gable roof, a paddock fenced
    # in timber before it, a horse in the owner's saddle cloth, a hay rick, a trough; 8 x 8 m.
    with b.at((0, 1.9, 0)):
        block(b, 7.2, 3.6)
        facade(b, 7.2, 3.6, (kit.wall_door, kit.wall_door, kit.wall_door, kit.wall_door))
        with b.at((0, 0, S)):
            kit.hip_roof(b, 7.2, 3.6, rise=1.5, eave=0.3)
    fence(b, [(-3.6, 0.1), (-3.6, -3.8), (0.6, -3.8)])
    horse(b, (-1.6, -2.0), 70)
    b.box((1.8, 0.6, 0.6), (-1.4, -0.6, 0.3), kit.STONE)  # trough
    b.box((1.6, 0.45, 0.1), (-1.4, -0.6, 0.62), kit.WATER)
    b.cylinder(1.0, 1.6, (2.4, -2.4, 0.8), "thatch", top=0.7, segments=8)
    b.cylinder(0.7, 0.6, (2.4, -2.4, 1.9), "thatch", top=0.05, segments=8)
    labarum(b, (3.4, -1.0, 0))


def blacksmith(b):
    # A banded brick forge with a tall chimney, an anvil and its hearth under a tile lean-to,
    # the owner's labarum; 6 x 6 m.
    with b.at((0, 1.0, 0)):
        block(b, 4.0, 3.4)
        facade(b, 4.0, 3.4, (kit.wall_door, kit.wall_window))
        with b.at((0, 0, S)):
            kit.hip_roof(b, 4.0, 3.4, rise=1.2, eave=0.35)
    b.box((0.9, 0.9, 5.4), (1.4, 2.0, 2.7), kit.BRICK)  # the chimney
    for z in (1.6, 3.4, 5.0):
        b.box((0.94, 0.94, 0.2), (1.4, 2.0, z), kit.STONE)
    b.box((1.1, 1.1, 0.2), (1.4, 2.0, 5.45), kit.STONE)
    b.box((2.8, 1.9, 0.12), (-0.8, -1.65, 2.1), kit.TILE, rot=(-14, 0, 0))
    for x in (-2.1, 0.5):
        b.box((0.14, 0.14, 1.9), (x, -2.5, 0.95), kit.WOOD)
    b.box((0.8, 0.8, 0.7), (-1.5, -1.3, 0.35), kit.STONE)  # the hearth
    b.box((0.6, 0.6, 0.06), (-1.5, -1.3, 0.72), kit.GOLD)
    b.box((0.7, 0.35, 0.3), (-0.3, -1.7, 0.75), kit.IRON)  # the anvil on its block
    b.box((0.4, 0.4, 0.6), (-0.3, -1.7, 0.3), kit.DARK)
    b.cylinder(0.3, 0.7, (0.9, -2.0, 0.35), kit.WOOD, segments=8)  # the quench tub
    labarum(b, (2.4, -2.4, 0), 0.9)


def market(b):
    # A stoa: an arcade of marble columns under a tile roof along the back, stalls with striped
    # canopies in the owner's colour before it, jars and a cart; 8 x 8 m.
    with b.at((0, 2.0, 0)):
        for x in (-2.0, 0.0, 2.0):
            with b.at((x, 0, 0)):
                kit.arcade(b)
        top = S + 0.42
        b.box((6.4, 0.45, top), (0, 1.6, top / 2), kit.BRICK)  # the back wall
        for bz, bh in kit.BANDS:
            b.box((6.44, 0.49, bh), (0, 1.6, bz), kit.STONE)
        for x in (-3.2, 3.2):
            b.box((0.5, 2.2, top), (x, 0.8, top / 2), kit.BRICK)
        with b.at((0, 0.8, top)):
            kit.hip_roof(b, 6.9, 2.2, rise=0.9, eave=0.3)
    for x in (-2.45, 0.0, 2.45):
        with b.at((x, -2.7, 0), 0, (1.12, 1.12, 1.12)):
            kit.market_stall(b)
    with b.at((-2.9, -0.4, 0), 0, (0.8, 0.8, 0.8)):
        kit.amphorae(b)
    with b.at((3.2, -0.6, 0), 0, (0.8, 0.8, 0.8)):
        kit.cart(b)


# --- the Empire and Sovereignty ages' (design document, sections 4 and 6) ---------------------------

def castle(b):
    # A kastron of the land walls: four octagonal towers banded in brick joined by crenellated
    # stone curtains, the great gate in the front, a square keep hung with the owner's colour
    # inside; 14 x 14 m.
    for x in (-4.9, 4.9):
        for y in (-4.9, 4.9):
            with b.at((x, y, 0)):
                kit.tower_octagonal(b)
    for k in (-2.0, 0.0, 2.0):
        with b.at((k, 5.3, 0), 180, (1.35 if k else 1.0, 1, 1)):
            kit.land_wall(b)
        with b.at((-5.3, k, 0), -90, (1.35 if k else 1.0, 1, 1)):
            kit.land_wall(b)
        with b.at((5.3, k, 0), 90, (1.35 if k else 1.0, 1, 1)):
            kit.land_wall(b)
    with b.at((0, -5.3, 0)):
        kit.gate(b)
    with b.at((0, 1.5, 0), 0, (0.9, 0.9, 1.15)):
        kit.tower_square(b)


def foundry(b):
    # The arsenal's casting hall in banded brick under two tiled barrel vaults, two furnace chimneys
    # behind, a new-cast gun on its carriage before the door; 8 x 8 m.
    with b.at((0, 1.0, 0)):
        block(b, 7.2, 4.6)
        facade(b, 7.2, 4.6, (kit.wall_window, kit.wall_door, kit.wall_door, kit.wall_window))
        for x in (-1.8, 1.8):
            with b.at((x, 0, S), 0, (0.9, 1.0, 1.0)):
                kit.barrel_vault(b, 4.6, 2.0)
        for x in (-3.0, 3.0):
            b.box((0.9, 0.9, 3.8), (x, 1.7, S + 1.9), kit.BRICK)  # furnace chimneys
            b.box((1.04, 1.04, 0.22), (x, 1.7, S + 2.2), kit.STONE)
            b.box((1.1, 1.1, 0.25), (x, 1.7, S + 3.9), kit.STONE)
    with b.at((0.4, -2.6, 0)):  # the gun, its muzzle toward the camera
        for x in (-0.5, 0.5):
            b.cylinder(0.45, 0.12, (x, 0.2, 0.45), kit.DARK, rot=(0, 90, 0), segments=8)
        b.box((0.6, 1.6, 0.3), (0, 0.6, 0.45), PLAYER, rot=(-12, 0, 0))
        b.cylinder(0.2, 2.0, (0, -0.2, 0.8), "gold_trim", rot=(90, 0, 0), segments=8, top=0.15)
        b.cylinder(0.22, 0.1, (0, -1.1, 0.8), kit.IRON, rot=(90, 0, 0), segments=8, caps=False)
    for x in (-2.6, -2.15):
        b.ball(0.18, (x, -2.6, 0.18), kit.IRON)
    labarum(b, (-3.3, -3.0, 0), 0.9)


def temple(b):
    # A cross-in-square church: a banded block, its four arms raised under tiled barrel vaults
    # crossing beneath a tiled dome on its windowed drum, an apse at the back, a narthex of three
    # arches before the door, the owner's labara at its steps; 8 x 8 m.
    with b.at((0, 0.3, 0)):
        block(b, 6.0, 4.2)
        for size in ((2.6, 4.2, 1.1), (6.0, 2.6, 1.1)):  # the raised arms
            b.box(size, (0, 0, S + 0.55), kit.BRICK)
            b.box((size[0] + 0.04, size[1] + 0.04, 0.22), (0, 0, S + 1.0), kit.STONE)
        with b.at((0, 0, S + 1.1), 0, (0.65, 1.0, 0.6)):
            kit.barrel_vault(b, 4.2, 2.0)
        with b.at((0, 0, S + 1.1), 90, (0.65, 1.0, 0.6)):
            kit.barrel_vault(b, 6.0, 2.0)
        for x in (-2.2, 2.2):  # the corner bays' low roofs
            for y in (-1.4, 1.4):
                b.box((1.7, 1.5, 0.12), (x, y, S + 0.06), kit.TILE)
        with b.at((0, 0, S + 1.3), 0, (0.8, 0.8, 0.9)):
            kit.dome_tile(b)
        with b.at((0, 2.1, 0), 180, (0.85, 0.85, 0.9)):
            kit.apse(b)
    with b.at((0, -3.6, 0), 0, (0.95, 1.0, 1.0)):
        kit.narthex(b)
    hanging(b, (0, -1.8 - 0.02, S + 0.3), 1.2, 0.9)
    for x in (-3.5, 3.5):
        labarum(b, (x, -3.6, 0), 0.7)


def wonder(b):
    # Hagia Sophia (section 6): on a stepped platform, a tan ashlar church banded in brick whose
    # square core rises to the great dome ringed with windows, half-domes stepping down before and
    # behind it, the four great buttresses north and south, a narthex along the front, an
    # emperor's porphyry column in the square before it; 16 x 16 m.
    b.box((15.8, 15.8, 0.4), (0, 0, 0.2), kit.STONE)
    b.box((14.6, 14.6, 0.3), (0, 0, 0.55), kit.MARBLE)
    z0 = 0.7
    with b.at((0, 0.9, z0)):
        block(b, 11.6, 12.2, storeys=2, body=kit.SAND, band=kit.BRICK, corners=False)
        b.box((12.0, 12.6, 0.3), (0, 0, 2 * S + 0.15), kit.LEAD)  # the aisles' leaded roofs
        with b.at((0, 0, 2 * S + 0.3)):
            block(b, 7.8, 7.8, storeys=1, body=kit.SAND, band=kit.BRICK, corners=False)
            for x in (-4.6, 4.6):  # the great buttresses north and south
                for y in (-2.9, 2.9):
                    b.box((1.4, 2.0, S + 1.2), (x, y, (S + 1.2) / 2), kit.SAND)
                    b.box((1.44, 2.04, 0.25), (x, y, 1.4), kit.BRICK)
                    b.cylinder(1.1, 0.6, (x, y, S + 1.5), kit.LEAD, segments=4, top=0.1, rot=(0, 0, 45))
            for y, turn in ((-3.9, 0), (3.9, 180)):  # the half-domes, lower than the dome's foot
                with b.at((0, y, 0.0), turn, (1.25, 0.85, 1.15)):
                    kit.half_dome(b)
            with b.at((0, 0, S)):
                kit.dome_great(b)
    with b.at((0, -6.4, z0), 0, (1.5, 0.9, 1.0)):
        kit.narthex(b)
    for x in (-2.3, 2.3):  # the owner's hangings over the narthex
        hanging(b, (x, 0.9 - 6.1 - kit.FACE, z0 + 2 * S - 0.2), 1.2, 2.0)
    with b.at((6.3, -6.3, z0), 0, (0.75, 0.75, 0.9)):
        kit.honorific_column(b)


# --- the sea buildings (section 7): on the shore, their land half to -X, their water half to +X ---

def harbour(b):
    # A plain brick storehouse under a tile roof on a stone quay, an awning over its door; a timber
    # landing on piles over the water, a jetty and a boat moored between; 8 x 8 m.
    b.box((4.0, 8.0, 0.35), (-2.0, 0, 0.175), kit.STONE)  # the quay
    b.box((0.3, 8.0, 0.5), (-0.1, 0, 0.25), kit.SAND)  # its edge
    with b.at((-2.1, 0.9, 0.35)):
        block(b, 3.6, 4.6, bands=kit.PLAIN)
        facade(b, 3.6, 4.6, (kit.wall_plain_door, kit.wall_plain_window))
        with b.at((0, 0, S)):
            kit.hip_roof(b, 3.6, 4.6, rise=1.3, eave=0.2)
        awning(b, (-0.9, -2.3 - kit.FACE), 1.6, 0.9, 2.0)
    blockout.piles(b, 0.0, 4.0, -1.0, 4.0, swatch=kit.DARK)
    blockout.piles(b, 0.0, 4.0, -4.0, -3.2, deck=0.7, swatch=kit.DARK)
    blockout.boat(b, 3.0, (2.3, -2.1), swatch=kit.WOOD)
    with b.at((-3.0, -3.0, 0.35), 0, (0.9, 0.9, 0.9)):
        kit.amphorae(b)
    b.box((0.9, 0.9, 0.8), (1.0, 3.0, 1.4), kit.WOOD)  # bales on the landing
    b.box((0.8, 0.7, 0.6), (1.9, 3.2, 1.3), kit.SAND)
    b.box((1.1, 0.5, 0.25), (1.2, 0.6, 1.12), "felt")  # a net drying
    for (x, y) in ((3.7, 3.7), (3.7, -0.8), (3.7, -3.7)):
        b.cylinder(0.12, 1.5, (x, y, 0.75), kit.DARK, segments=5)  # mooring posts
    labarum(b, (-3.3, 3.5, 0.35))


def _neorion(b, hull):
    """One shed of the arsenal: banded brick walls, 4 m wide, under a tiled barrel vault along X,
    its arched mouth open to the water (+X); with `hull`, a dromon's ribs run out of it."""
    for y in (-1.8, 1.8):
        b.box((5.6, 0.4, 3.0), (-2.6, y, 1.5), kit.BRICK)
        for bz, bh in kit.BANDS:
            b.box((5.64, 0.44, bh), (-2.6, y, bz), kit.STONE)
    b.box((0.4, 4.0, 3.0), (-5.2, 0, 1.5), kit.BRICK)  # the back wall
    with b.at((-2.6, 0, 3.0), 90, (1.0, 1.0, 1.0)):
        kit.barrel_vault(b, 5.6, 2.0)
    b.box((5.0, 3.0, 0.2), (-2.6, 0, 0.1), kit.STONE)  # the slip's floor
    if hull:
        blockout.building_hull(b, 7.6, (0.6, 0, 0.4), planks=kit.WOOD, ribs=kit.DARK)


def dockyard(b):
    # The *neoria*: two vaulted slipway sheds side by side on the shore, a dromon on the stocks
    # running out of the nearer one over the water, a crane, timber on the landing; 10 x 10 m.
    with b.at((0, -2.4, 0)):
        _neorion(b, hull=True)
    with b.at((0, 2.4, 0)):
        _neorion(b, hull=False)
    blockout.piles(b, 0.5, 4.6, 1.2, 4.6, deck=0.9, swatch=kit.DARK)
    for i in range(4):
        b.cylinder(0.22, 3.4, (2.8, 2.0 + i * 0.46, 1.12), kit.WOOD, rot=(0, 90, 0), segments=6)  # logs
    with b.at((4.0, 4.0, 0.95), 0, (0.8, 0.8, 0.8)):
        kit.amphorae(b)
    # A crane at the shed's mouth, its jib over the dromon.
    b.box((0.4, 0.4, 7.0), (0.6, -0.2, 3.5), kit.DARK)
    b.box((4.2, 0.3, 0.3), (2.4, -0.7, 6.6), kit.DARK, rot=(0, 0, -15))
    b.cylinder(0.04, 3.4, (4.0, -1.2, 4.9), "felt", segments=4)
    b.box((0.4, 0.4, 0.4), (4.0, -1.2, 3.1), kit.IRON)
    hanging(b, (-2.6, -2.4 - 2.0, 2.6), 1.6, 1.2)  # on the near shed's side, toward the camera
    labarum(b, (-4.4, -4.7, 0))


def coastal_tower(b):
    # An octagonal tower of the sea walls, banded in brick, on a rock plinth at the water's edge,
    # a beacon burning on its top and the owner's colour hung toward the land; 4 x 4 m.
    b.box((4.0, 4.0, 0.7), (0, 0, 0.35), kit.STONE)
    b.box((4.04, 4.04, 0.2), (0, 0, 0.6), kit.SAND)
    with b.at((0, 0, 0.7), 0, (0.8, 0.8, 1.0)):
        kit.tower_octagonal(b)
    b.box((1.1, 0.05, 1.6), (0, -1.66, 6.4), PLAYER)
    b.box((1.3, 0.08, 0.08), (0, -1.68, 7.22), kit.GOLD)
    b.cylinder(0.45, 0.5, (0, 0, 9.35), kit.IRON, segments=6, top=0.65)  # the beacon
    b.ball(0.45, (0, 0, 9.85), kit.GOLD)
    for (x, y) in ((1.7, 1.7), (1.8, -1.6), (-1.6, 1.8)):
        b.ball(0.4, (x, y, 0.4), kit.STONE)  # rocks round the plinth


def thema_fort(b):
    # A theme's kastron: four squat towers under tile pyramid roofs joined by crenellated outer
    # walls, a small gate in the front, a banded keep hung with the owner's colour in the yard;
    # 8 x 8 m.
    for x in (-2.65, 2.65):
        for y in (-2.65, 2.65):
            with b.at((x, y, 0), 0, (0.72, 0.72, 0.72)):
                kit.watchtower(b)
    for x, turn in ((-3.3, -90), (3.3, 90)):
        with b.at((x, 0, 0), turn, (1.6, 1, 1.1)):
            kit.outer_wall(b)
    with b.at((0, 3.3, 0), 180, (1.6, 1, 1.1)):
        kit.outer_wall(b)
    with b.at((0, -3.3, 0), 0, (0.6, 0.45, 0.6)):
        kit.gate(b)
    with b.at((0, 0.4, 0), 0, (0.62, 0.62, 0.8)):
        kit.tower_square(b)
    labarum(b, (-1.4, -3.1, 2.6), 0.8)


# --- the Industrial Age's own kinds: one model each ------------------------------------------------

def factory(b):
    # The imperial works: a banded hall under a sawtooth of tile, its glass to the camera, round-
    # arched windows along it and its great arched door; before it the office, two banded storeys
    # under a hipped roof, the owner's hanging over its marble-framed door; the stack banded in
    # stone at the back corner, jars in the yard, the owner's labarum; 8 x 8 m.
    with b.at((0, 1.5, 0)):
        block(b, 7.0, 4.4)
        ind.sawtooth(b, 7.0, 4.4, S, 3, 1.2, kit.TILE)
        with b.at((2.0, -2.2, 0)):
            b.prism(kit.round_arch(1.6, 1.5, 4), 0.05, (0, -0.03, 0), kit.DARK)  # the hall's door
            b.prism(kit.arch_ring(0.8, 1.0, 1.5, 4), 0.06, (0, -0.04, 0), kit.STONE)
    with b.at((-1.4, -1.9, 0)):
        block(b, 3.8, 2.4, storeys=2)
        window_row(b, 3.8, 2.4, 2, 0.0, width=0.6)
        window_row(b, 3.8, 2.4, 3, S, width=0.6)
        with b.at((0, -1.2, 0)):
            b.prism(kit.round_arch(1.0, 1.3, 4), 0.05, (0, -0.03, 0), kit.DARK)  # the office door
            b.prism(kit.arch_ring(0.5, 0.68, 1.3, 4), 0.06, (0, -0.04, 0), kit.MARBLE)
        hanging(b, (0, -1.2 - kit.FACE, 2 * S - 0.25), 1.2, 1.1)
        with b.at((0, 0, 2 * S)):
            kit.hip_roof(b, 3.8, 2.4, rise=0.9, eave=0.3)
    ind.smokestack(b, (2.7, 3.0, 0), 9.6, radius=0.45, swatch=kit.BRICK, crown=kit.STONE)
    for z in (3.0, 5.0, 7.0):
        b.cylinder(0.45 - 0.126 * (z - 1.0) / 8.6 + 0.03, 0.22, (2.7, 3.0, z), kit.STONE, segments=8)
    with b.at((2.6, -2.9, 0), 0, (0.8, 0.8, 0.8)):
        kit.amphorae(b)
    labarum(b, (-3.3, -3.6, 0), 0.9)


def telegraph_tower(b):
    # A telegraph tower raised as the land walls' towers were: octagonal, brick banded in stone on a
    # stone foot, a round-arched door and windows, a band in the owner's colour under its cornice,
    # an iron-railed gallery round a tile cone, the mast with its insulators at the top; 2 x 2 m.
    b.cylinder(1.08, 0.5, (0, 0, 0.25), kit.STONE, segments=8)
    b.cylinder(0.95, 7.0, (0, 0, 4.0), kit.BRICK, segments=8)
    for z in (1.7, 3.1, 4.5, 5.9):
        b.cylinder(0.98, 0.22, (0, 0, z), kit.STONE, segments=8, caps=False)
    with b.at((0, -0.9, 0.5)):
        b.prism(kit.round_arch(0.7, 1.3, 4), 0.06, (0, -0.02, 0), kit.DARK)  # the door
        b.prism(kit.arch_ring(0.35, 0.5, 1.3, 4), 0.07, (0, -0.03, 0), kit.MARBLE)
    for z in (3.4, 5.0):
        b.prism(kit.round_arch(0.36, 0.5, 4), 0.06, (0, -0.92, z), kit.DARK)
    b.cylinder(0.97, 0.4, (0, 0, 6.85), PLAYER, segments=8, caps=False)  # the owner's band
    b.cylinder(1.12, 0.22, (0, 0, 7.6), kit.STONE, segments=8)  # the cornice and the gallery's floor
    for k in range(4):
        with b.at((0, 0, 7.71), 90 * k):
            ind.railing(b, -0.95, 0.95, -0.95, height=0.6, spacing=0.48)
    b.cylinder(0.78, 1.3, (0, 0, 8.36), kit.TILE, segments=8, top=0.08)
    ind.telegraph_mast(b, (0, 0, 8.9), 1.9)


def star_fort(b):
    # A fort in the manner of the land walls: brick banded in stone, grassed on top, a diamond
    # bastion at each corner with its gun; the gate under a round arch between two towers of the
    # land walls, brick coursed in stone, a window each, their parapets crenellated;
    # inside, a little cross-in-square chapel under its dome, the barracks under tile, the owner's
    # labarum; 14 x 14 m.
    half = 4.4
    ind.bastions(b, half, 2.4, kit.BRICK, "leaf_dark", band=kit.STONE)
    b.box((1.8, 1.6, 2.8), (0, -half, 1.4), kit.BRICK)  # the gate between its towers
    with b.at((0, -half - 0.8, 0)):
        b.prism(kit.round_arch(1.0, 1.4, 4), 0.06, (0, -0.02, 0), kit.DARK)
        b.prism(kit.arch_ring(0.5, 0.75, 1.4, 4), 0.07, (0, -0.03, 0), kit.MARBLE)
    for x in (-1.5, 1.5):
        b.box((1.3, 1.9, 3.6), (x, -half, 1.8), kit.BRICK)
        for z in (0.9, 1.9, 2.9):
            b.box((1.36, 1.96, 0.18), (x, -half, z), kit.STONE)  # its courses of stone
        b.box((1.5, 2.1, 0.22), (x, -half, 3.71), kit.STONE)  # its parapet's walk
        for (mx, my) in ((-0.5, -0.9), (0.0, -0.9), (0.5, -0.9), (-0.5, 0.9), (0.5, 0.9)):
            b.box((0.3, 0.3, 0.4), (x + mx, -half + my, 4.02), kit.STONE)  # merlons
        with b.at((x, -half - 0.96, 0)):
            b.prism(kit.round_arch(0.36, 2.1, 4), 0.04, (0, 0, 0), kit.DARK)  # a window
            b.prism(kit.arch_ring(0.18, 0.28, 2.1, 4), 0.05, (0, -0.01, 0), kit.MARBLE)
    b.box((1.9, 1.7, 0.2), (0, -half, 2.9), kit.STONE)
    with b.at((-1.7, 0.6, 0)):  # the chapel
        block(b, 2.6, 2.6)
        with b.at((0, 0, S), 0, (0.62, 0.62, 0.62)):
            _dome(b)
    with b.at((1.7, 2.0, 0)):  # the barracks
        block(b, 3.4, 1.8, corners=False)
        window_row(b, 3.4, 1.8, 3, 0.0, width=0.5)
        with b.at((0, 0, S)):
            kit.gable_roof(b, 3.4, 1.8, eave=0.25)
    labarum(b, (2.4, -2.2, 0), 1.0)


BUILDINGS = {
    f.__name__: f
    for f in (
        town_center, town_center_kingdom, house, house_kingdom, barracks, barracks_kingdom,
        lumber_camp, lumber_camp_kingdom, mill, mill_kingdom, mining_camp, mining_camp_kingdom,
        town_center_industrial, house_industrial, barracks_industrial, lumber_camp_industrial,
        mill_industrial, mining_camp_industrial,
        archery_range, stable, blacksmith, market, castle, foundry, temple, wonder,
        harbour, dockyard, coastal_tower, thema_fort, factory, telegraph_tower, star_fort,
    )
}


#: Every building has its damaged states (damage.py).
DAMAGED = tuple(BUILDINGS)


def make(name: str):
    b = Builder(kit.NATION)
    base, level = damage.damaged(name)
    BUILDINGS[base](b)
    if level:
        damage.ruin(b, level, S * 0.8, rubble=(kit.STONE, kit.BRICK), char=kit.DARK, soot=kit.IRON)
    obj = b.to_object(name)
    # Centred on its footprint by its bounds: a labarum or a jar off to one side is not to pull the
    # building off its cells.
    xs = [v.co.x for v in obj.data.vertices]
    ys = [v.co.y for v in obj.data.vertices]
    dx, dy = (max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2
    for v in obj.data.vertices:
        v.co.x -= dx
        v.co.y -= dy
    return obj


def sheet(out, names, per_row=4):
    """Renders the named buildings side by side through the game camera to `out`, `per_row` to a
    row."""
    import sheet as sheets
    import sov

    scene = sov.reset_scene()
    objs = [make(n) for n in names]
    for o in objs:
        print(f"  {o.name}: {sov.triangles(o)} triangles")
    sheets.render_sheet(scene, objs, out, per_row=per_row)


def main():
    import sov

    args = sov.args()
    if args[:1] == ["--sheet"]:
        # `--sheet out.png [--row N] name ...`
        per_row, names = (int(args[3]), args[4:]) if args[2:3] == ["--row"] else (4, args[2:])
        sheet(Path(args[1]), names, per_row)
        return
    names = args or [*BUILDINGS, *(f"{n}_damaged{level}" for n in DAMAGED for level in damage.DAMAGE)]
    prints = build_models.footprints()
    failed = [n for n in names if not build_models.build_one(n, prints, make=make, folder="byzantine", kind="building")]
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
