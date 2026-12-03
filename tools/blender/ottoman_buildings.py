"""The Ottoman buildings of the tribal and kingdom ages, assembled from the kit (kit_ottoman.py).

The tribal age is a frontier town: whitewashed walls on an ochre plinth, low hipped tile roofs,
timber sheds. The kingdom age stands on stone and goes up a storey: the projecting timber upper
floor, Iznik tile bands, a first lead dome over the town center's hall, banners (design document,
sections 3 and 10; docs/art/moodboards.md). A building's footprint centre is its origin and its
door faces -Y (the camera); `<kind>` is its tribal model, `<kind>_kingdom` its kingdom one.

    blender --background --factory-startup --python tools/blender/ottoman_buildings.py -- [name ...]
    blender --background --factory-startup --python tools/blender/ottoman_buildings.py -- --sheet out.png name ...

Builds through build_models.py's pipeline (footprint, budget, acceptance checks) into
assets/models/ottoman/ and assets/source/ottoman/; with no names, all of them. Exits 1 if any fails.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import blockout  # noqa: E402
import build_models  # noqa: E402
import damage  # noqa: E402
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


# --- the Empire and Sovereignty ages' (design document, sections 4 and 6) ---------------------------

def castle(b):
    # A *hisar*: four round towers joined by crenellated curtain walls, a deep gate in the front,
    # inside a square keep under a lead roof flying the owner's banner, 14 x 14 m.
    for x in (-5.0, 5.0):
        for y in (-5.0, 5.0):
            with b.at((x, y, 0)):
                kit.tower_round(b)
    for k in (-2.0, 0.0, 2.0):
        with b.at((k, 5.2, 0), 180):
            kit.crenel_wall(b)
        with b.at((-5.2, k, 0), -90):
            kit.crenel_wall(b)
        with b.at((5.2, k, 0), 90):
            kit.crenel_wall(b)
    with b.at((0, -5.0, 0)):
        kit.gate_arch(b)
    with b.at((0, 1.4, 0)):
        b.box((4.4, 4.4, 8.5), (0, 0, 4.25), kit.STONE)  # the keep
        b.box((4.5, 4.5, 0.5), (0, 0, 0.25), kit.OCHRE)
        for z in (3.0, 6.0):
            b.box((4.46, 4.46, 0.3), (0, 0, z), kit.OCHRE)  # string courses
        for x in (-1.2, 1.2):
            b.box((0.5, 0.06, 0.9), (x, -2.22, 6.9), kit.DARK)  # loopholes
        with b.at((0, 0, 8.5)):
            kit.hip_roof(b, 4.4, 4.4, rise=2.6, eave=0.25, swatch=kit.LEAD)
        b.box((1.6, 0.05, 2.0), (0, -2.24, 4.6), PLAYER)  # banner on the keep
        with b.at((0, 0, 11.1)):
            kit.alem(b, 0.0, 0.8)
    for x in (-5.0, 5.0):
        with b.at((x, -5.0, 8.2)):  # stepped into the tower's cone, just under its tip
            kit.banner_pole(b)


def foundry(b):
    # The *Tophane*: a banded stone casting hall under two lead domes, two furnace chimneys behind,
    # a new-cast gun on its carriage before the door, 8 x 8 m.
    with b.at((0, 0.9, 0)):
        walls(b, 7.2, 5.0, front=(kit.wall_window, kit.wall_door, kit.wall_door, kit.wall_window), piece=kit.wall_stone)
        b.box((7.4, 5.2, 0.4), (0, 0, TOP + 0.2), kit.OCHRE)  # the roof terrace the domes stand on
        for x in (-1.75, 1.75):
            with b.at((x, 0, TOP + 0.4)):
                kit.dome_small(b)
        for x in (-3.0, 3.0):
            b.box((0.8, 0.8, 3.2), (x, 2.0, TOP + 1.6), "brick")  # furnace chimneys
            b.cylinder(0.55, 0.5, (x, 2.0, TOP + 3.45), kit.LEAD, segments=6, top=0.1)
    with b.at((0.6, -2.8, 0)):  # the gun, its muzzle toward the camera
        for x in (-0.5, 0.5):
            b.cylinder(0.45, 0.12, (x, 0.2, 0.45), kit.TIMBER, rot=(0, 90, 0), segments=8)
        b.box((0.6, 1.6, 0.3), (0, 0.6, 0.45), PLAYER, rot=(-12, 0, 0))
        b.cylinder(0.2, 2.0, (0, -0.2, 0.8), kit.IRON, rot=(90, 0, 0), segments=8, top=0.15)
        b.cylinder(0.22, 0.1, (0, -1.1, 0.8), kit.GOLD, rot=(90, 0, 0), segments=8, caps=False)
    for x in (-2.6, -2.1):  # cast balls stacked by the door
        b.ball(0.18, (x, -2.6, 0.18), kit.IRON)
    pennant(b, (-3.4, -3.2, 0), 5.5)


def kulliye(b):
    # The *külliye*'s mosque: a square prayer hall under its dome on an octagonal drum, a portico of
    # three domed bays before it, a minaret at its back corner, 8 x 8 m.
    with b.at((0, 1.1, 0)):
        walls(b, 6.0, 5.0, front=(kit.wall_window, kit.wall_door, kit.wall_window), piece=kit.wall_window, back_piece=kit.wall)
        b.box((6.2, 5.2, 0.4), (0, 0, TOP + 0.2), kit.OCHRE)
        with b.at((0, 0, TOP + 0.4)):
            kit.dome_small(b)
        for x in (-2.7, 2.7):
            for y in (-2.2, 2.2):
                with b.at((x, y, TOP + 0.4), 0, (0.6, 0.6, 0.6)):
                    kit.corner_turret(b)
    for x in (-2.0, 0.0, 2.0):
        with b.at((x, -3.6, 0)):
            kit.portico_bay(b)
    with b.at((3.15, 3.15, 0), 0, (0.75, 0.75, 1.0)):
        _slim_minaret(b, 12.0)
    with b.at((-1.0, -1.15, TOP + 0.2)):
        b.box((1.6, 0.05, 1.0), (0, -0.03, -0.9), PLAYER)  # a hanging over the door


def _slim_minaret(b, height=15.0):
    """A lighter minaret, eight-sided — for a mosque that has four, or a small one: base, shaft, one
    balcony, cap."""
    b.box((1.3, 1.3, 2.4), (0, 0, 1.2), kit.OCHRE)
    b.cylinder(0.5, height - 4.6, (0, 0, 2.4 + (height - 4.6) / 2), kit.WHITE, segments=8)
    z = 2.4 + (height - 4.6) * 0.7
    b.cylinder(0.85, 0.35, (0, 0, z), kit.OCHRE, segments=8, top=0.55, rot=(180, 0, 0))
    b.cylinder(0.88, 0.4, (0, 0, z + 0.35), kit.MARBLE, segments=8)
    b.cylinder(0.55, 2.2, (0, 0, height - 1.1), kit.LEAD, segments=8, top=0.02)
    kit.alem(b, height, 0.5)


def wonder(b):
    # The Great Mosque (section 6: "büyük kubbe ve dört minare silueti"): on a stepped marble
    # platform, a square hall under the great dome, half-domes stepping down before and behind it,
    # little turrets at its corners, a portico along the front, four minarets at the platform's
    # corners, 16 x 16 m.
    b.box((15.8, 15.8, 0.4), (0, 0, 0.2), kit.OCHRE)
    b.box((14.6, 14.6, 0.4), (0, 0, 0.6), kit.MARBLE)
    with b.at((0, 0.6, 0.8)):
        # The hall's walls in one block (a mosque's are plain stone round three sides), the door and
        # windows set on its front.
        b.box((9.0, 9.0, TOP), (0, 0, TOP / 2), kit.PLASTER)
        b.box((9.1, 9.1, 0.35), (0, 0, 0.175), kit.OCHRE)
        for x, piece in ((-2.0, kit.wall_window), (0.0, kit.wall_door), (2.0, kit.wall_window)):
            with b.at((x, -4.5 + W / 2 - 0.04, 0)):
                piece(b)
        b.box((9.4, 9.4, 1.6), (0, 0, TOP + 0.8), kit.PLASTER)  # the hall's upper wall
        b.box((9.6, 9.6, 0.3), (0, 0, TOP + 1.75), kit.OCHRE)
        with b.at((0, 0, TOP + 1.9)):
            kit.dome_large(b)
        # The half-domes stepping down before and behind it, against its drum and over the hall.
        for y, turn in ((-2.9, 0), (2.9, 180)):
            with b.at((0, y, TOP + 1.9), turn, (0.6, 0.6, 0.7)):
                kit.half_dome(b)
        for x in (-4.5, 4.5):
            for y in (-4.5, 4.5):  # little domed turrets at the hall's corners
                b.cylinder(0.45, 1.0, (x, y, TOP + 2.4), kit.PLASTER, segments=8)
                b.dome(0.5, (x, y, TOP + 2.9), kit.LEAD, segments=8, rings=2)
    # The portico along the front: six columns under a flat lead-covered roof.
    for x in (-3.0, -1.8, -0.6, 0.6, 1.8, 3.0):
        b.cylinder(0.18, 2.6, (x, -6.6, 0.8 + 1.3), kit.MARBLE, segments=6)
    b.box((7.0, 2.4, 0.35), (0, -5.8, 0.8 + 2.75), kit.OCHRE)
    b.box((7.2, 2.6, 0.12), (0, -5.8, 0.8 + 2.98), kit.LEAD)
    for x in (-6.9, 6.9):
        for y in (-6.9, 6.9):
            with b.at((x, y, 0.8)):
                _slim_minaret(b)
    with b.at((0, -5.0, 0.8 + TOP)):
        b.box((2.0, 0.05, 1.3), (0, 0, -0.9), PLAYER)  # the hanging over the great door
    for x in (-2.5, 2.5):
        with b.at((x, -7.6, 0.0)):
            kit.banner_pole(b)


# --- the sea buildings (section 7): on the shore, their land half to -X, their water half to +X ---

def harbour(b):
    # A whitewashed storehouse under a tile roof on a stone quay, an awning over its door; a timber
    # landing on piles over the water, a jetty and a caique moored between; 8 x 8 m.
    b.box((4.0, 8.0, 0.35), (-2.0, 0, 0.175), kit.STONE)  # the quay
    b.box((0.3, 8.0, 0.5), (-0.1, 0, 0.25), kit.OCHRE)  # its edge
    with b.at((-2.1, 0.9, 0.35)):
        walls(b, 3.6, 4.8, front=(kit.wall_door, kit.wall_window))
        roof(b, 3.6, 4.8, TOP, rise=1.3, eave=0.2)
        with b.at((-0.9, -2.4, 2.3)):
            kit.awning(b)
    blockout.piles(b, 0.0, 4.0, -1.0, 4.0, swatch=kit.DARK)
    blockout.piles(b, 0.0, 4.0, -4.0, -3.2, deck=0.7, swatch=kit.DARK)
    blockout.boat(b, 3.0, (2.3, -2.1), swatch=kit.TIMBER)
    for (x, y) in ((-3.3, -2.7), (-2.7, -3.3), (-3.5, -3.5)):
        b.cylinder(0.32, 0.8, (x, y, 0.75), "raw_wood", segments=8)  # barrels
    b.box((0.9, 0.9, 0.8), (1.0, 3.0, 1.4), "raw_wood")  # bales on the landing
    b.box((0.8, 0.7, 0.6), (1.9, 3.2, 1.3), kit.OCHRE)
    b.box((1.1, 0.5, 0.25), (1.2, 0.6, 1.12), "felt")  # a net drying
    for (x, y) in ((3.7, 3.7), (3.7, -0.8), (3.7, -3.7)):
        b.cylinder(0.12, 1.5, (x, y, 0.75), kit.DARK, segments=5)  # mooring posts
    pennant(b, (-3.7, 3.7, 0.35), 5.5)  # behind the storehouse, flying over its roof


def _goz(b, hull):
    """One *göz* of the Tersane-i Âmire: a stone slipway shed, 4 m wide, its ridge along X and its
    arched mouth open to the water (+X); with `hull`, a galley's ribs run out of it."""
    for y in (-1.8, 1.8):
        b.box((5.6, 0.4, 3.0), (-2.6, y, 1.5), kit.STONE)  # side walls
        b.box((5.64, 0.44, 0.4), (-2.6, y, 0.2), kit.OCHRE)
        for x in (-4.2, -2.6, -1.0):
            b.box((0.5, 0.06, 0.8), (x, y - 0.21 if y < 0 else y + 0.21, 2.0), kit.DARK)  # windows
    b.box((0.4, 4.0, 3.0), (-5.2, 0, 1.5), kit.STONE)  # the back wall
    with b.at((-3.0, 0, 0), 90):
        blockout.gable_roof(b, 4.6, 4.8, 3.0, 4.6, kit.TILE)  # short of the mouth, which stands clear
    with b.at((0.0, 0, 0), 90, (0.66, 0.3, 0.62)):
        kit.gate_arch(b)  # its mouth, the banner over it toward the sea
    b.box((5.0, 3.0, 0.2), (-2.6, 0, 0.1), kit.STONE)  # the slip's floor
    if hull:
        blockout.building_hull(b, 7.6, (0.6, 0, 0.4), planks=kit.TIMBER, ribs="raw_wood")


def dockyard(b):
    # The *Tersane*: two stone slipway sheds side by side on the shore, a galley on the stocks
    # running out of the nearer one over the water, a crane, timber on the landing; 10 x 10 m.
    with b.at((0, -2.5, 0)):
        _goz(b, hull=True)
    with b.at((0, 2.5, 0)):
        _goz(b, hull=False)
    blockout.piles(b, 0.5, 4.6, 1.2, 5.0, deck=0.9, swatch=kit.DARK)  # the landing before the far one
    for i in range(4):
        b.cylinder(0.22, 3.4, (2.8, 2.0 + i * 0.46, 1.12), "raw_wood", rot=(0, 90, 0), segments=6)  # logs
    b.box((1.0, 0.9, 0.7), (4.2, 4.3, 1.35), kit.DARK)
    # A crane at the shed's mouth, its jib over the galley.
    b.box((0.4, 0.4, 7.0), (0.6, -0.4, 3.5), kit.DARK)
    b.box((4.2, 0.3, 0.3), (2.4, -0.9, 6.6), kit.DARK, rot=(0, 0, -15))
    b.cylinder(0.04, 3.4, (4.0, -1.4, 4.9), "felt", segments=4)
    b.box((0.4, 0.4, 0.4), (4.0, -1.4, 3.1), kit.IRON)
    pennant(b, (-4.8, -4.8, 0), 5.0)


def coastal_tower(b):
    # A round tower of a *hisar* on a rock plinth at the water's edge, an ochre band, loopholes, a
    # lead cone and the owner's pennant; 4 x 4 m.
    b.box((4.0, 4.0, 0.7), (0, 0, 0.35), kit.STONE)
    b.box((4.04, 4.04, 0.2), (0, 0, 0.6), kit.OCHRE)
    with b.at((0, 0, 0.7), 0, (0.82, 0.82, 1.25)):
        kit.tower_round(b)
    b.cylinder(1.7, 0.3, (0, 0, 4.6), kit.OCHRE, segments=12)  # a string course
    for z in (2.8, 5.6):
        b.box((0.16, 0.06, 0.7), (0, -1.66, z), kit.DARK)  # loopholes toward the land
        b.box((0.06, 0.16, 0.7), (1.66, 0, z), kit.DARK)  # and toward the sea
    b.box((1.0, 0.05, 1.1), (0, -1.7, 6.6), PLAYER)
    with b.at((0, 0, 11.0)):
        kit.alem(b, 0.0, 0.6)
    for (x, y) in ((1.7, 1.7), (1.8, -1.6), (-1.6, 1.8)):
        b.ball(0.4, (x, y, 0.4), kit.STONE)  # rocks round the plinth


BUILDINGS = {
    f.__name__: f
    for f in (
        town_center, town_center_kingdom, house, house_kingdom, barracks, barracks_kingdom,
        lumber_camp, lumber_camp_kingdom, mill, mill_kingdom, mining_camp, mining_camp_kingdom,
        archery_range, stable, blacksmith, market, castle, foundry, kulliye, wonder,
        harbour, dockyard, coastal_tower,
    )
}


#: Every building has its damaged states (damage.py).
DAMAGED = tuple(BUILDINGS)


def make(name: str):
    b = Builder(kit.NATION)
    base, level = damage.damaged(name)
    BUILDINGS[base](b)
    if level:
        damage.ruin(b, level, TOP * 0.8, rubble=(kit.STONE, kit.OCHRE), char=kit.DARK, soot=kit.IRON)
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


def sheet(out, names):
    """Renders the named buildings side by side through the game camera to `out`."""
    import sheet as sheets
    import sov

    scene = sov.reset_scene()
    sheets.render_sheet(scene, [make(n) for n in names], out, per_row=4)


def main():
    import sov

    args = sov.args()
    if args[:1] == ["--sheet"]:
        sheet(Path(args[1]), args[2:])
        return
    names = args or [*BUILDINGS, *(f"{n}_damaged{level}" for n in DAMAGED for level in damage.DAMAGE)]
    prints = build_models.footprints()
    failed = [n for n in names if not build_models.build_one(n, prints, make=make, folder="ottoman", kind="building")]
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
