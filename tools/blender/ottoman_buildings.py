"""The Ottoman buildings of the tribal and kingdom ages, assembled from the kit (kit_ottoman.py).

The tribal age is a frontier town: whitewashed walls on an ochre plinth, low hipped tile roofs,
timber sheds. The kingdom age stands on stone and goes up a storey: the projecting timber upper
floor, Iznik tile bands, a first lead dome over the town center's hall, banners (design document,
sections 3 and 10; docs/art/moodboards.md). A building's footprint centre is its origin and its
door faces -Y (the camera); `<kind>` is its tribal model, `<kind>_kingdom` its kingdom one.

    blender --background --factory-startup --python tools/blender/ottoman_buildings.py -- [name ...]

Builds through build_models.py's pipeline (footprint, budget, acceptance checks) into
assets/models/ottoman/ and assets/source/ottoman/; with no names, all of them. Exits 1 if any fails.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import build_models  # noqa: E402
import kit_ottoman as kit  # noqa: E402
from blockout import PLAYER, Builder  # noqa: E402

W = kit.WALL
TOP = kit.STOREY


def walls(b, w, d, front=(), z=0.0, piece=kit.wall, back_piece=None, side_piece=None):
    """The four walls of a `w` x `d` block, its front bays from `front` (left to right, the rest
    `piece`), corner piers at the corners. Each side is the nearest whole number of 2 m bays,
    stretched or narrowed to fit."""
    nx, ny = max(1, round(w / kit.BAY)), max(1, round(d / kit.BAY))
    bx, by = w / nx, d / ny
    for i in range(nx):
        x = -w / 2 + bx / 2 + bx * i
        f = front[i] if i < len(front) else piece
        with b.at((x, -d / 2 + W / 2, z), 0, (bx / kit.BAY, 1, 1)):
            f(b)
        with b.at((x, d / 2 - W / 2, z), 180, (bx / kit.BAY, 1, 1)):
            (back_piece or piece)(b)
    for j in range(ny):
        y = -d / 2 + by / 2 + by * j
        with b.at((-w / 2 + W / 2, y, z), -90, (by / kit.BAY, 1, 1)):
            (side_piece or piece)(b)
        with b.at((w / 2 - W / 2, y, z), 90, (by / kit.BAY, 1, 1)):
            (side_piece or piece)(b)
    for x in (-w / 2 + W / 2, w / 2 - W / 2):
        for y in (-d / 2 + W / 2, d / 2 - W / 2):
            with b.at((x, y, z)):
                kit.wall_corner(b)


def roof(b, w, d, z, rise=None, eave=0.5, swatch=kit.TILE):
    with b.at((0, 0, z)):
        kit.hip_roof(b, w, d, rise=rise if rise is not None else min(w, d) * 0.35, eave=eave, swatch=swatch)


def upper_floor(b, w, d, z=TOP, front=()):
    """The kingdom age's timber upper storey: projecting bays on the front, plain whitewash round
    the other three sides, brackets under the jetty."""
    nx = max(1, round(w / kit.BAY))
    bx = w / nx
    for i in range(nx):
        x = -w / 2 + bx / 2 + bx * i
        with b.at((x, -d / 2 + W / 2, z), 0, (bx / kit.BAY, 1, 1)):
            (front[i] if i < len(front) else kit.jetty)(b)
            kit.jetty_brackets(b)
    b.box((w - 0.1, d - kit.JETTY, kit.UPPER), (0, kit.JETTY / 2, z + kit.UPPER / 2 + 0.2), kit.WHITE)
    b.box((w, d, 0.2), (0, 0, z + 0.1), kit.TIMBER)


def pennant(b, at, h=5.0):
    with b.at(at):
        b.cylinder(0.06, h, (0, 0, h / 2), kit.DARK, segments=5)
        b.prism([(0, 0), (1.2, 0.15), (0.9, 0.4), (1.2, 0.65), (0, 0.8)], 0.04, (0.06, 0, h - 1.0), PLAYER)


# --- the six tribal-age kinds, tribal and kingdom ------------------------------------------------

def town_center(b):
    # A walled han: a hall at the back of a courtyard, a gate in the front wall, 10 x 10 m.
    for i, x in enumerate((-4, -2, 2, 4)):
        with b.at((x, -4.85, 0)):
            kit.courtyard_wall(b)
    for y in (-3, -1, 1, 3):
        for side, turn in ((-4.85, -90), (4.85, 90)):
            with b.at((side, y, 0), turn):
                kit.courtyard_wall(b)
    with b.at((0, -4.85, 0)):
        kit.wall_arcade(b)  # the gateway
    with b.at((0, 2.2, 0)):
        walls(b, 8.0, 4.0, front=(kit.wall_window, kit.wall_door, kit.wall_door, kit.wall_window))
        roof(b, 8.0, 4.0, TOP, rise=1.6)
        with b.at((2.5, 0.8, TOP + 1.0)):
            kit.chimney(b)
    with b.at((-2.6, -2.2, 0)):
        kit.well(b)
    pennant(b, (3.4, -3.6, 0))


def town_center_kingdom(b):
    # The han in stone, its hall gone up a storey under a lead dome, a portico before it.
    for x in (-4, -2, 2, 4):
        with b.at((x, -4.8, 0)):
            kit.wall_stone(b)
    for y in (-3, -1, 1, 3):
        for side, turn in ((-4.8, -90), (4.8, 90)):
            with b.at((side, y, 0), turn):
                kit.wall_stone(b)
    with b.at((0, -4.8, 0)):
        kit.wall_arcade(b)
        kit.tile_band(b)
    with b.at((0, 2.2, 0)):
        walls(b, 8.0, 4.0, front=(kit.wall_window, kit.wall_door, kit.wall_door, kit.wall_window), piece=kit.wall_stone)
        upper_floor(b, 8.0, 4.0, front=(kit.jetty_window, kit.jetty, kit.jetty, kit.jetty_window))
        roof(b, 8.0, 4.0, TOP + kit.UPPER + 0.2, rise=1.4)
        with b.at((0, 0.2, TOP + kit.UPPER + 0.2)):
            kit.dome_small(b)
    # The fountain in the yard's corner, three quarters size: clear of the gateway it stood before.
    with b.at((-2.85, -1.7, 0), 0, (0.75, 0.75, 0.75)):
        kit.fountain(b)
    # One pennant: a second by the fountain stood before its canopy.
    pennant(b, (3.4, -3.6, 0), 6.0)


def house(b):
    # A whitewashed cottage under a hipped tile roof, 4 x 4 m.
    walls(b, 3.4, 3.4, front=(kit.wall_door, kit.wall_window))
    roof(b, 3.4, 3.4, TOP, rise=1.3, eave=0.3)
    with b.at((0.8, 0.8, TOP + 0.6)):
        kit.chimney(b)
    b.box((0.5, 0.04, 0.35), (1.1, -1.74, 2.2), PLAYER)


def house_kingdom(b):
    # The cottage on a stone plinth, gone up a projecting timber storey with a bay window.
    with b.at((0, 0.35, 0)):
        walls(b, 3.4, 3.0, front=(kit.wall_door, kit.wall_window), piece=kit.wall_stone)
        upper_floor(b, 3.4, 3.0, front=(kit.jetty_window, kit.jetty_window))
        with b.at((0, -kit.JETTY / 2, 0)):
            roof(b, 3.4, 3.0 + kit.JETTY, TOP + kit.UPPER + 0.2, rise=1.2, eave=0.25)
        with b.at((-0.8, 0.8, TOP + kit.UPPER + 0.7)):
            kit.chimney(b)
        b.box((0.6, 0.04, 0.45), (1.0, -1.52, 1.9), PLAYER)  # a painted board by the door


def barracks(b):
    # An open drill ground fenced in timber before a long barrack hall, 8 x 8 m. Not walled in
    # plaster like the town center's yard: posts and rails, straw men to strike at, a rack of arms —
    # the two read apart at a glance.
    for x in (-3.6, -2.4, -1.2, 1.2, 2.4, 3.6):  # the front, open in the middle
        b.box((0.16, 0.16, 1.2), (x, -3.7, 0.6), kit.DARK)
    for y in (-3.7, -2.5, -1.3, -0.1):
        for side in (-3.6, 3.6):
            b.box((0.16, 0.16, 1.2), (side, y, 0.6), kit.DARK)
    for z in (0.5, 1.0):
        for x0, x1 in ((-3.6, -1.2), (1.2, 3.6)):
            b.box((x1 - x0, 0.08, 0.1), ((x0 + x1) / 2, -3.7, z), kit.TIMBER)
        for side in (-3.6, 3.6):
            b.box((0.08, 3.6, 0.1), (side, -1.9, z), kit.TIMBER)
    for x in (-2.0, 0.0):  # straw men: a post, a crossbar for arms, a sack for a head
        b.box((0.14, 0.14, 1.8), (x, -1.9, 0.9), kit.DARK)
        b.box((0.9, 0.12, 0.12), (x, -1.9, 1.45), kit.DARK)
        b.cylinder(0.28, 0.7, (x, -1.9, 1.35), kit.OCHRE, segments=6)
        b.cylinder(0.2, 0.3, (x, -1.9, 1.95), kit.OCHRE, segments=6)
    with b.at((0, 2.0, 0)):
        walls(b, 7.2, 3.4, front=(kit.wall_window, kit.wall_door, kit.wall_window, kit.wall_window))
        roof(b, 7.2, 3.4, TOP, rise=1.4, eave=0.3)
    for x in (1.6, 2.6):  # a rack of spears in the yard
        b.cylinder(0.04, 2.2, (x, -1.6, 1.1), kit.IRON, segments=4)
    b.box((1.6, 0.12, 0.12), (2.1, -1.6, 1.6), kit.DARK)
    pennant(b, (-3.2, -2.6, 0))


def barracks_kingdom(b):
    # The yard walled in stone with towers at its front corners, the hall gone up a storey.
    for x in (-1, 1):
        with b.at((x, -3.75, 0)):
            (kit.wall_arcade if x == -1 else kit.wall_stone)(b)
    for y in (-3, -1):
        for side, turn in ((-3.75, -90), (3.75, 90)):
            with b.at((side, y, 0), turn):
                kit.wall_stone(b)
    for x in (-2.95, 2.95):
        b.cylinder(0.85, 3.6, (x, -3.0, 1.8), kit.STONE, segments=10)
        b.cylinder(0.95, 1.4, (x, -3.0, 4.3), kit.LEAD, segments=10, top=0.05)
    with b.at((0, 2.0, 0)):
        walls(b, 7.2, 3.0, front=(kit.wall_window, kit.wall_door, kit.wall_window, kit.wall_window), piece=kit.wall_stone)
        upper_floor(b, 7.2, 3.0, front=(kit.jetty, kit.jetty_window, kit.jetty_window, kit.jetty))
        with b.at((0, -kit.JETTY / 2, 0)):
            roof(b, 7.2, 3.0 + kit.JETTY, TOP + kit.UPPER + 0.2, rise=1.3, eave=0.25)
    pennant(b, (-2.95, -3.0, 5.0), 3.0)  # its flag flies inward, over the yard


def lumber_camp(b):
    # An open timber shed under a lean-to roof, logs stacked under it, 6 x 6 m.
    for x in (-2.0, 0.0, 2.0):
        b.box((0.22, 0.22, 2.6), (x, 1.6, 1.3), kit.TIMBER)
        b.box((0.22, 0.22, 1.8), (x, -0.6, 0.9), kit.TIMBER)
    b.box((5.0, 2.8, 0.14), (0, 0.5, 2.25), kit.TILE, rot=(-16, 0, 0))
    for k, (x, z) in enumerate(((-1.4, 0.3), (-0.8, 0.3), (-0.2, 0.3), (0.4, 0.3), (-1.1, 0.8), (-0.5, 0.8), (0.1, 0.8))):
        b.cylinder(0.28, 2.4, (x, 0.9, z), "raw_wood", rot=(90, 0, 0), segments=6)
    b.cylinder(0.45, 0.6, (1.6, -1.8, 0.3), "raw_wood", segments=8)  # chopping block
    b.box((1.8, 0.06, 0.6), (0, 1.75, 1.9), PLAYER)


def lumber_camp_kingdom(b):
    # The shed walled at the back in stone, a timber store above, a saw pit before it.
    with b.at((0, 1.6, 0), 180):
        for x in (-2, 0, 2):
            with b.at((x, 0, 0)):
                kit.wall_stone(b)
    for x in (-2.0, 0.0, 2.0):
        b.box((0.24, 0.24, 2.6), (x, -0.6, 1.3), kit.TIMBER)
    b.box((6.0, 2.8, 0.2), (0, 0.5, 2.7), kit.TIMBER)  # the store's floor
    b.box((5.6, 2.2, 1.4), (0, 0.8, 3.5), kit.WHITE)
    roof(b, 5.6, 2.6, 4.2, rise=1.0, eave=0.3)
    for k, (x, z) in enumerate(((-1.4, 0.3), (-0.8, 0.3), (-0.2, 0.3), (0.4, 0.3), (-1.1, 0.8), (-0.5, 0.8))):
        b.cylinder(0.28, 2.4, (x, 0.5, z), "raw_wood", rot=(90, 0, 0), segments=6)
    b.box((2.2, 0.8, 0.3), (1.2, -2.0, 0.15), kit.DARK)  # saw pit
    b.box((0.06, 0.06, 1.6), (1.2, -2.0, 0.9), kit.IRON)
    with b.at((-1.5, -2.2, 0)):
        kit.banner_pole(b)


def mill(b):
    # A plastered mill house with its millstone and sacks, 6 x 6 m.
    with b.at((0, 0.8, 0)):
        walls(b, 4.0, 3.6, front=(kit.wall_door, kit.wall_window))
        roof(b, 4.0, 3.6, TOP, rise=1.3, eave=0.4)
    b.cylinder(0.9, 0.35, (-1.9, -2.2, 0.175), kit.STONE, segments=10)
    b.cylinder(0.12, 0.2, (-1.9, -2.2, 0.45), kit.DARK, segments=6)
    for (x, y) in ((1.4, -2.0), (1.9, -2.3), (1.6, -2.6)):
        b.ball(0.38, (x, y, 0.36), "felt")
    pennant(b, (1.0, -1.4, 0), 4.5)


def mill_kingdom(b):
    # The mill gone up a storey, its sacks under an awning, a millrace in stone.
    with b.at((0, 0.8, 0)):
        walls(b, 4.0, 3.6, front=(kit.wall_door, kit.wall_window), piece=kit.wall_stone)
        upper_floor(b, 4.0, 3.6, front=(kit.jetty_window, kit.jetty))
        roof(b, 4.0, 3.6, TOP + kit.UPPER + 0.2, rise=1.2, eave=0.4)
    b.cylinder(0.9, 0.35, (-1.9, -2.2, 0.175), kit.STONE, segments=10)
    for (x, y) in ((1.4, -2.0), (1.9, -2.3), (1.6, -2.6)):
        b.ball(0.38, (x, y, 0.36), "felt")
    with b.at((1.6, -1.3, 2.0)):
        kit.awning(b)
    b.box((0.7, 4.2, 0.3), (-2.5, 0.6, 0.15), kit.STONE)  # the race
    b.box((0.5, 4.2, 0.1), (-2.5, 0.6, 0.31), kit.TURQUOISE)


def mining_camp(b):
    # A timber shed over ore carts, a heap of tailings, 6 x 6 m.
    for x in (-2.0, 2.0):
        for y in (-1.2, 1.4):
            b.box((0.24, 0.24, 2.6), (x, y, 1.3), kit.TIMBER)
    with b.at((0, 0.1, 2.6)):
        kit.hip_roof(b, 4.0, 2.6, rise=1.0, eave=0.4)
    b.box((4.2, 0.2, 1.6), (0, 1.5, 0.8), kit.PLASTER)
    for x in (-1.0, 0.6):
        b.box((1.0, 1.4, 0.6), (x, 0.0, 0.55), "raw_wood")
        b.box((0.8, 1.1, 0.25), (x, 0.0, 0.95), kit.GOLD)
    b.box((1.2, 0.5, 0.5), (-1.6, -2.2, 0.25), kit.STONE)
    pennant(b, (2.4, -2.0, 0), 4.0)


def mining_camp_kingdom(b):
    # The shed walled in stone with an assay house on the side, the carts under it.
    with b.at((0, 1.6, 0), 180):
        for x in (-2, 0, 2):
            with b.at((x, 0, 0)):
                kit.wall_stone(b)
    for x in (-2.0, 2.0):
        b.box((0.26, 0.26, 2.6), (x, -1.2, 1.3), kit.OCHRE)
    with b.at((0, 0.2, 2.6)):
        kit.hip_roof(b, 4.4, 3.2, rise=1.1, eave=0.4)
    for x in (-1.0, 0.6):
        b.box((1.0, 1.4, 0.6), (x, 0.0, 0.55), "raw_wood")
        b.box((0.8, 1.1, 0.25), (x, 0.0, 0.95), kit.GOLD)
    b.box((1.2, 0.5, 0.5), (-1.6, -2.2, 0.25), kit.STONE)
    with b.at((1.6, -2.2, 0)):
        kit.banner_pole(b)


# --- the kingdom-age kinds: one model each --------------------------------------------------------

def archery_range(b):
    # A walled range: targets down the yard, a timber shooting gallery at the back, 8 x 8 m.
    for y in (-3, -1):
        for side, turn in ((-3.75, -90), (3.75, 90)):
            with b.at((side, y, 0), turn):
                kit.courtyard_wall(b)
    with b.at((0, 2.0, 0)):
        for x in (-3.0, -1.0, 1.0, 3.0):
            b.box((0.24, 0.24, 2.6), (x, -1.0, 1.3), kit.TIMBER)
        b.box((7.2, 2.8, 2.4), (0, 0.4, 1.2), kit.PLASTER)
        roof(b, 7.2, 3.2, TOP, rise=1.2, eave=0.3)
        kit.tile_band(b)
    for x in (-2.4, 0.0, 2.4):
        b.cylinder(0.55, 0.14, (x, -3.0, 1.2), "felt", rot=(90, 0, 0), segments=10)
        b.cylinder(0.26, 0.16, (x, -3.0, 1.2), "berry", rot=(90, 0, 0), segments=8)
        b.box((0.12, 0.12, 1.6), (x, -2.9, 0.8), kit.DARK)
    pennant(b, (2.5, -0.8, 0))


def stable(b):
    # A long stable with an arcade of stall doors, a hay rick, a trough, 8 x 8 m.
    with b.at((0, 1.4, 0)):
        walls(b, 7.2, 4.0, front=(kit.wall_arcade, kit.wall_arcade, kit.wall_arcade, kit.wall_arcade))
        roof(b, 7.2, 4.0, TOP, rise=1.5, eave=0.3)
    b.cylinder(1.0, 1.6, (2.6, -2.6, 0.8), "thatch", top=0.7, segments=8)
    b.box((2.2, 0.6, 0.6), (-1.6, -2.6, 0.3), kit.STONE)  # trough
    b.box((2.0, 0.45, 0.1), (-1.6, -2.6, 0.62), kit.TURQUOISE)
    pennant(b, (-3.4, -2.4, 0))


def blacksmith(b):
    # A stone forge with a tall chimney and an anvil under a lean-to, 6 x 6 m.
    with b.at((0, 0.8, 0)):
        walls(b, 4.0, 3.6, front=(kit.wall_door, kit.wall_window), piece=kit.wall_stone)
        roof(b, 4.0, 3.6, TOP, rise=1.2, eave=0.4)
    b.box((0.8, 0.8, 4.4), (1.4, 1.8, 2.2 + 0.6), kit.STONE)  # chimney
    b.box((2.4, 1.8, 0.12), (-0.6, -1.9, 2.0), kit.TILE, rot=(-15, 0, 0))
    for x in (-1.7, 0.5):
        b.box((0.14, 0.14, 2.0), (x, -2.7, 1.0), kit.TIMBER)
    b.box((0.7, 0.35, 0.3), (-0.6, -2.0, 0.75), kit.IRON)
    b.box((0.4, 0.4, 0.6), (-0.6, -2.0, 0.3), kit.DARK)
    pennant(b, (2.5, -2.4, 0), 4.0)


def market(b):
    # A bedesten: a domed hall behind a portico, stalls under awnings in front, 8 x 8 m.
    with b.at((0, 2.2, 0)):
        walls(b, 4.0, 3.6, front=(kit.wall_door, kit.wall_door), piece=kit.wall_stone)
        with b.at((0, 0, TOP)):
            kit.dome_small(b)
    for x in (-2.8, 2.8):
        with b.at((x, 1.4, 0)):
            kit.portico_bay(b)
    for x in (-2.4, 0.0, 2.4):
        with b.at((x, -2.8, 0)):
            kit.market_stall(b)
    pennant(b, (-3.5, -1.0, 0), 5.0)


BUILDINGS = {
    f.__name__: f
    for f in (
        town_center, town_center_kingdom, house, house_kingdom, barracks, barracks_kingdom,
        lumber_camp, lumber_camp_kingdom, mill, mill_kingdom, mining_camp, mining_camp_kingdom,
        archery_range, stable, blacksmith, market,
    )
}


#: The damaged states (design document, section 10): below 66% of its hit points a building shows
#: `<model>_damaged1`, below 33% `_damaged2`: (share of its upper faces gone, rubble heaps, scorch
#: marks — a roof of a few large faces loses little or a whole plane, so the soot is what shows
#: the first state from afar).
DAMAGE = {1: (0.35, 3, 6), 2: (0.6, 7, 4)}
#: The models that have damaged states so far: the town center and the house first.
DAMAGED = ("town_center", "town_center_kingdom", "house", "house_kingdom")


def damaged(name: str) -> tuple[str, int]:
    """`house_damaged2` -> (`house`, 2); an undamaged name -> (name, 0)."""
    for level in DAMAGE:
        if name.endswith(f"_damaged{level}"):
            return name[: -len(f"_damaged{level}")], level
    return name, 0


def ruin(b: Builder, level: int):
    """Knocks a building about: a share of the faces above the ground storey's top gone (holes in
    roofs, a storey half fallen) — the same ones every build — and heaps of rubble and charred
    timber about its foot."""
    import bmesh
    import random

    import math

    share, heaps, scorches = DAMAGE[level]
    rng = random.Random(level * 7919)
    bm = b.bm
    bm.faces.ensure_lookup_table()
    upper = [f for f in bm.faces if f.calc_center_median().z > TOP * 0.8 and f.calc_area() > 0.5]
    # Soot on the larger upper faces, lying on them: where fire has been.
    marks = []
    for f in rng.sample(upper, min(scorches, len(upper))):
        c, n = f.calc_center_median(), f.normal
        tilt = n.to_track_quat("Z", "Y").to_euler()
        marks.append(((c.x + n.x * 0.04, c.y + n.y * 0.04, c.z + n.z * 0.04), tuple(math.degrees(a) for a in tilt)))
    gone = [f for f in bm.faces if f.calc_center_median().z > TOP * 0.8 and rng.random() < share]
    bmesh.ops.delete(bm, geom=gone, context="FACES")
    loose = [v for v in bm.verts if not v.link_faces]
    bmesh.ops.delete(bm, geom=loose, context="VERTS")
    for at, rot in marks:
        b.box((1.0, 0.8, 0.05), at, kit.IRON, rot=rot)
    xs = [v.co.x for v in bm.verts]
    ys = [v.co.y for v in bm.verts]
    # Inside the building's own bounds, a heap's whole length in from each side.
    w, d = (max(xs) - min(xs)) / 2 - 1.1, (max(ys) - min(ys)) / 2 - 1.1
    for k in range(heaps):
        x, y = rng.uniform(-w, w), rng.uniform(-d, d)
        s = rng.uniform(0.35, 0.7)
        b.box((s * 1.3, s, s * 0.5), (x, y, s * 0.25), kit.OCHRE if k % 2 else kit.STONE, rot=(0, 0, rng.uniform(0, 90)))
        b.box((s * 1.6, 0.14, 0.14), (x + 0.2, y - 0.3, s * 0.55), kit.DARK, rot=(rng.uniform(-20, 20), 0, rng.uniform(0, 180)))


def make(name: str):
    b = Builder(kit.NATION)
    base, level = damaged(name)
    BUILDINGS[base](b)
    if level:
        ruin(b, level)
    obj = b.to_object(name)
    # Centred on its footprint by its bounds: a flag or a millstone off to one side is not to pull
    # the building off its cells.
    xs = [v.co.x for v in obj.data.vertices]
    ys = [v.co.y for v in obj.data.vertices]
    dx, dy = (max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2
    for v in obj.data.vertices:
        v.co.x -= dx
        v.co.y -= dy
    return obj


def main():
    import sov

    names = sov.args() or [*BUILDINGS, *(f"{n}_damaged{level}" for n in DAMAGED for level in DAMAGE)]
    prints = build_models.footprints()
    failed = [n for n in names if not build_models.build_one(n, prints, make=make, folder="ottoman", kind="building")]
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
