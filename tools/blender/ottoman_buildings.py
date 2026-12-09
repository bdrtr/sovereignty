"""The Ottoman buildings of the tribal and kingdom ages, assembled from the kit (kit_ottoman.py).

The tribal age is a frontier town: whitewashed walls on an ochre plinth, low hipped tile roofs,
timber sheds. The kingdom age stands on stone and goes up a storey: the projecting timber upper
floor, Iznik tile bands, a first lead dome over the town center's hall, banners (design document,
sections 3 and 10; docs/art/moodboards.md). The Industrial Age is the Tanzimat town: neoclassical
stone and plaster, a clock tower, brick stacks; its own kinds (factory, telegraph tower, star
fort) one model each. A building's footprint centre is its origin and its
door faces -Y (the camera); `<kind>` is its tribal model, `<kind>_kingdom` its kingdom one,
`<kind>_industrial` its Industrial one.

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
import industrial as ind  # noqa: E402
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


# --- the six tribal-age kinds in the Industrial Age -------------------------------------------------
# The Tanzimat town (design document, section 3: the nation's architecture turns 18th–19th century):
# cut stone and plaster in neoclassical order, sash windows in marble frames, a clock tower over the
# government house, the Selimiye's lead-capped corner pavilions on the barracks, the konak's third
# storey and its *cumba*; the camps turn to steam, brick stacks among the tile roofs.

def _block(b, w, d, h, at=(0, 0, 0), wall=kit.PLASTER, trim=kit.OCHRE, floors=2):
    """A plastered masonry block in the Tanzimat order: a stone plinth, a course between floors,
    stone quoins at the corners, a cornice under the roof."""
    x, y, z = at
    b.box((w, d, h), (x, y, z + h / 2), wall)
    b.box((w + 0.08, d + 0.08, 0.5), (x, y, z + 0.25), trim)
    for k in range(1, floors):
        b.box((w + 0.06, d + 0.06, 0.16), (x, y, z + h * k / floors), trim)
    b.box((w + 0.2, d + 0.2, 0.22), (x, y, z + h - 0.11), trim)
    for sx in (-1, 1):
        for sy in (-1, 1):
            b.box((0.4, 0.4, h - 0.7), (x + sx * (w / 2 - 0.15), y + sy * (d / 2 - 0.15), z + 0.5 + (h - 0.7) / 2), trim)


def _windows(b, xs, y, zs, w=0.7, h=1.2):
    for x in xs:
        for z in zs:
            ind.sash_window(b, (x, y, z), w, h, frame=kit.MARBLE, glass=kit.DARK)


def _clock_tower(b, height=10.0):
    """The *saat kulesi* at the origin: a stone shaft, its clock stage with faces to the front and
    the side, an open belfry of four columns under a lead dome and its finial."""
    x, y = 0.0, 0.0
    shaft = height - 3.6
    b.box((1.9, 1.9, 0.6), (x, y, 0.3), kit.OCHRE)
    b.box((1.5, 1.5, shaft), (x, y, shaft / 2), kit.OCHRE)
    b.box((1.1, 0.06, shaft - 1.6), (x, y - 0.76, shaft / 2 + 0.3), kit.PLASTER)  # the panel up its front
    b.box((1.8, 1.8, 0.2), (x, y, shaft + 0.1), kit.MARBLE)
    b.box((1.6, 1.6, 1.4), (x, y, shaft + 0.9), kit.PLASTER)
    ind.clock(b, (x, y - 0.81, shaft + 0.9), 0.55, face=kit.MARBLE, rim=kit.GOLD)
    ind.clock(b, (x + 0.81, y, shaft + 0.9), 0.55, face=kit.MARBLE, rim=kit.GOLD, turn=90)
    b.box((1.6, 1.6, 0.18), (x, y, shaft + 1.69), kit.OCHRE)
    for sx in (-0.55, 0.55):
        for sy in (-0.55, 0.55):
            b.cylinder(0.08, 1.1, (x + sx, y + sy, shaft + 2.33), kit.MARBLE, segments=5)
    b.box((1.5, 1.5, 0.16), (x, y, shaft + 2.96), kit.OCHRE)
    b.dome(0.72, (x, y, shaft + 3.04), kit.LEAD, segments=8, rings=2, rise=0.9)
    kit.alem(b, shaft + 3.9, 0.7)


def town_center_industrial(b):
    # The *hükümet konağı*: a two-storey stone-trimmed block under a hipped roof, a pedimented centre
    # bay with columns and a balcony over its door, a clock tower in the square before it, an iron
    # railing and gas lamps along the front, cypresses at its corners; 10 x 10 m.
    _block(b, 8.6, 4.2, 5.6, (0, 2.3, 0))
    _windows(b, (-3.4, -2.2, 2.2, 3.4), 2.3 - 2.1, (1.5, 4.2))
    b.box((2.8, 0.5, 5.6), (0, 0.05, 2.8), kit.OCHRE)  # the centre bay, forward of the walls
    _windows(b, (-0.6, 0.6), -0.2, (4.2,), w=0.6)
    b.prism([(-0.65, 0), (0.65, 0), (0.65, 1.9), (0, 2.4), (-0.65, 1.9)], 0.1, (0, -0.25, 0.5), kit.DARK)  # the door
    ind.pediment(b, 3.2, 1.0, (0, -0.1, 5.6), kit.OCHRE, depth=0.6)
    for x in (-1.1, 1.1):
        with b.at((x, -0.9, 0.0)):
            kit.column(b)
    b.box((3.0, 1.4, 0.2), (0, -0.55, 2.75), kit.MARBLE)  # the balcony on the columns
    with b.at((0, 0, 2.85)):
        ind.railing(b, -1.5, 1.5, -1.2, height=0.7, spacing=0.5)
    with b.at((0, 2.3, 0)):
        roof(b, 8.6, 4.2, 5.6, rise=1.5, eave=0.45)
    with b.at((-2.8, 2.3, 5.6 + 1.5)):
        b.cylinder(0.05, 3.0, (0, 0, 1.5), kit.DARK, segments=5)
        b.box((1.4, 0.04, 0.9), (0.72, 0, 2.5), PLAYER)
    with b.at((3.3, -2.4, 0)):
        _clock_tower(b)
    ind.railing(b, -4.8, -1.2, -4.8)
    ind.railing(b, 1.2, 4.8, -4.8)
    for x in (-1.2, 1.2):
        b.box((0.5, 0.5, 1.6), (x, -4.8, 0.8), kit.OCHRE)  # the gate piers
        b.ball(0.2, (x, -4.8, 1.8), kit.MARBLE)
        ind.gas_lamp(b, (x * 1.6, -4.3))
    for x, y in ((-4.2, -3.6), (-4.2, 0.0)):
        with b.at((x, y, 0), 0, (0.8, 0.8, 0.8)):
            kit.cypress(b)


def house_industrial(b):
    # The *konak*: a stone ground floor, two timber storeys over it, the top one's *cumba* over the
    # street, a wide-eaved hipped roof, its chimney; 4 x 4 m.
    # Shallower than the kingdom house (2.6 m), so the *cumba* stays on the footprint.
    d = 2.6
    with b.at((0, 0.55, 0)):
        walls(b, 3.4, d, front=(kit.wall_door, kit.wall_window), piece=kit.wall_stone)
        upper_floor(b, 3.4, d, front=(kit.jetty_window, kit.jetty_window))
        z2 = TOP + kit.UPPER + 0.2
        upper_floor(b, 3.4, d, z=z2, front=(kit.jetty, kit.jetty))
        with b.at((-0.4, -d / 2 + W / 2, z2)):
            kit.bay_window(b)
        with b.at((0, -kit.JETTY / 2, 0)):
            roof(b, 3.4, d + kit.JETTY, z2 + kit.UPPER + 0.2, rise=1.1, eave=0.3)
        with b.at((0.9, 0.6, z2 + kit.UPPER + 0.7)):
            kit.chimney(b)
        b.box((0.5, 0.04, 0.4), (1.0, -d / 2 - 0.02, 1.9), PLAYER)  # a painted board by the door


def barracks_industrial(b):
    # The Selimiye in small: a two-storey stone-trimmed block across the back, its corner pavilions
    # a storey higher under lead pyramids, a parade ground before it behind an iron railing, a field
    # gun and a sentry box by the gate; 8 x 8 m.
    _block(b, 5.0, 3.0, 5.2, (0, 2.3, 0))
    _windows(b, (-1.6, -0.55, 0.55, 1.6), 2.3 - 1.5, (1.4, 3.9), w=0.55, h=1.0)
    for x in (-2.85, 2.85):
        _block(b, 1.9, 3.4, 7.4, (x, 2.1, 0), floors=3)
        _windows(b, (x,), 2.1 - 1.7, (1.4, 3.9, 6.0), w=0.6, h=1.0)
        with b.at((x, 2.1, 7.4)):
            kit.hip_roof(b, 1.9, 3.4, rise=1.6, eave=0.1, swatch=kit.LEAD)
    with b.at((0, 2.3, 0)):
        roof(b, 5.0, 3.0, 5.2, rise=1.0, eave=0.3)
    b.prism([(-0.5, 0), (0.5, 0), (0.5, 1.7), (0, 2.1), (-0.5, 1.7)], 0.1, (0, 0.75, 0.5), kit.DARK)  # the door
    ind.railing(b, -3.8, -1.0, -3.8)
    ind.railing(b, 1.0, 3.8, -3.8)
    for x in (-1.0, 1.0):
        b.box((0.5, 0.5, 1.8), (x, -3.8, 0.9), kit.OCHRE)
    b.box((0.8, 0.8, 2.0), (-1.7, -3.1, 1.0), PLAYER)  # the sentry box
    b.cylinder(0.6, 0.6, (-1.7, -3.1, 2.3), kit.LEAD, segments=4, top=0.02, rot=(0, 0, 45))
    ind.field_gun(b, (1.8, -1.6), carriage=kit.TIMBER)  # its muzzle toward the gate
    b.cylinder(0.06, 7.0, (-2.9, -0.8, 3.5), kit.DARK, segments=5)  # the flagstaff, clear of the door
    b.box((1.6, 0.04, 1.0), (-2.08, -0.8, 6.4), PLAYER)


def lumber_camp_industrial(b):
    # The steam sawmill: a brick hall open to the front on iron columns under a tile roof, the
    # circular saw at its bench, the boiler and its stack at the back corner, logs in, planks out;
    # 6 x 6 m.
    b.box((5.2, 0.4, 2.8), (0, 1.9, 1.4), "brick")
    for x in (-2.4, 2.4):
        b.box((0.4, 3.0, 2.8), (x, 0.6, 1.4), "brick")
        b.box((0.46, 0.46, 2.9), (x, -0.9, 1.45), kit.OCHRE)
    b.box((0.14, 0.14, 2.8), (0, -0.9, 1.4), kit.IRON)
    with b.at((0, 0.5, 2.8)):
        kit.hip_roof(b, 5.2, 3.0, rise=1.0, eave=0.35)
    b.box((2.2, 0.8, 0.8), (-0.6, 0.4, 0.4), kit.DARK)  # the bench
    ind.wheel(b, (-0.6, 0.4, 1.1), 0.45, "steel", spokes=2, segments=8, thickness=0.06)
    b.cylinder(0.45, 1.8, (1.4, 1.1, 0.7), kit.IRON, rot=(90, 0, 0), segments=8)  # the boiler
    ind.smokestack(b, (2.0, 2.3, 0), 7.5, radius=0.32)
    for x, z in ((-2.2, 0.28), (-1.6, 0.28), (-1.9, 0.76)):
        b.cylinder(0.28, 2.2, (x, -1.8, z), "raw_wood", rot=(90, 0, 0), segments=6)
    for z in (0.1, 0.3, 0.5):
        b.box((1.6, 2.2, 0.16), (1.7, -1.9, z), "raw_wood")  # sawn planks
    with b.at((0.4, -2.6, 0)):
        kit.banner_pole(b)


def mill_industrial(b):
    # The steam flour mill: a two-storey block of brick with stone trims, sash windows in rows, its
    # hoist over the loading door, the engine's stack at the back, sacks on the dock under an
    # awning; 6 x 6 m.
    _block(b, 4.2, 3.2, 5.4, (-0.3, 0.9, 0), wall="brick")
    for z in (1.4, 4.0):
        for x in (-1.5, 0.9):
            ind.sash_window(b, (x - 0.3, 0.9 - 1.61, z), 0.6, 1.1, frame=kit.OCHRE, glass=kit.DARK)
    b.box((0.9, 0.06, 1.9), (-0.6, 0.9 - 1.62, 1.45), kit.DARK)  # the loading door
    b.box((0.9, 0.06, 1.2), (-0.6, 0.9 - 1.62, 4.0), kit.DARK)  # and the one above it
    b.box((0.14, 1.0, 0.14), (-0.6, 0.9 - 2.0, 5.1), kit.TIMBER)  # the hoist beam
    b.box((0.03, 0.03, 1.6), (-0.6, 0.9 - 2.45, 4.25), kit.IRON)
    with b.at((-0.3, 0.9, 0)):
        roof(b, 4.2, 3.2, 5.4, rise=1.2, eave=0.35)
    ind.smokestack(b, (2.3, 2.2, 0), 8.0, radius=0.34)
    b.box((1.1, 1.2, 1.8), (2.45, 0.8, 0.9), "brick")  # the engine house
    b.box((1.3, 1.4, 0.16), (2.45, 0.8, 1.88), kit.TILE)
    b.box((5.0, 1.4, 0.5), (0, -1.6, 0.25), kit.STONE)  # the dock
    for (x, y) in ((1.0, -1.5), (1.5, -1.8), (1.2, -2.1), (1.8, -1.4)):
        b.ball(0.34, (x, y, 0.8), "felt")
    with b.at((1.4, -1.1, 2.0)):
        kit.awning(b)
    pennant(b, (-2.4, -2.4, 0), 4.5)


def mining_camp_industrial(b):
    # The pit: an iron headframe over the shaft with its wheel to the camera, the winding engine's
    # brick house and stack behind it, a track out of the shaft with an ore cart, the spoil heap;
    # 6 x 6 m.
    b.box((1.8, 1.6, 0.3), (-1.0, -0.2, 0.15), kit.STONE)  # the shaft's collar
    b.box((1.2, 1.0, 0.06), (-1.0, -0.2, 0.31), kit.DARK)
    ind.headframe(b, (-1.0, -0.2), height=5.6, run=2.8)
    _block(b, 2.2, 2.0, 3.2, (1.7, 1.7, 0), wall="brick", floors=1)
    ind.sash_window(b, (1.7, 0.69, 1.7), 0.7, 1.4, frame=kit.OCHRE, glass=kit.DARK)
    with b.at((1.7, 1.7, 3.2)):
        kit.hip_roof(b, 2.2, 2.0, rise=0.8, eave=0.2)
    ind.smokestack(b, (-2.3, 2.2, 0), 7.0, radius=0.3)
    ind.rails(b, -1.0, -2.8, -0.9)
    ind.ore_cart(b, (-1.0, -2.0))
    for (x, y, r) in ((1.6, -1.9, 0.9), (2.3, -1.3, 0.6)):  # the spoil heap
        b.cylinder(r, r * 0.9, (x, y, r * 0.45), kit.STONE, segments=7, top=r * 0.2)
    pennant(b, (0.2, -2.6, 0), 4.0)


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


# --- the Industrial Age's own kinds: one model each ------------------------------------------------

def factory(b):
    # The *Fabrika-i Hümayun*: a plastered works hall trimmed in ochre under a sawtooth of tile, its
    # glass to the camera, its brick stack banded in ochre at the back corner; before it the office,
    # two storeys under a pediment with the clock in it and the gilded tughra over the gate; crates
    # and drums in the yard, the owner's pennant; 8 x 8 m.
    _block(b, 7.0, 4.4, 3.6, (0, 1.6, 0), floors=1)
    with b.at((0, 1.6, 0)):
        ind.sawtooth(b, 7.0, 4.4, 3.6, 3, 1.2, kit.TILE)
    b.box((1.8, 0.1, 2.4), (2.1, -0.65, 1.2), kit.DARK)  # the hall's doors
    b.box((2.4, 0.06, 0.55), (2.1, -0.66, 2.85), PLAYER)  # the owner's sign over them
    _block(b, 4.2, 2.4, 5.4, (-1.3, -1.8, 0))
    _windows(b, (-2.6, 0.0), -3.0, (1.5, 4.0), w=0.6, h=1.1)
    _windows(b, (-1.3,), -3.0, (4.0,), w=0.6, h=1.1)
    b.prism([(-0.55, 0), (0.55, 0), (0.55, 1.7), (0, 2.2), (-0.55, 1.7)], 0.1, (-1.3, -3.05, 0.5), kit.DARK)  # the gate
    b.box((0.9, 0.06, 0.4), (-1.3, -3.08, 2.95), kit.GOLD)  # the tughra over it
    with b.at((-1.3, -1.8, 0)):
        roof(b, 4.2, 2.4, 5.4, rise=1.0, eave=0.3)
    ind.pediment(b, 4.4, 1.0, (-1.3, -2.85, 5.4), kit.OCHRE, depth=0.4)
    ind.clock(b, (-1.3, -3.08, 5.8), 0.32, face=kit.MARBLE, rim=kit.GOLD)
    ind.smokestack(b, (2.7, 3.0, 0), 9.6, radius=0.45, swatch="brick")
    for z in (3.6, 6.6):
        b.cylinder(0.45 - 0.126 * (z - 1.0) / 8.6 + 0.03, 0.22, (2.7, 3.0, z), kit.OCHRE, segments=8)
    for x, y in ((2.4, -2.6), (3.2, -2.9)):
        b.box((0.65, 0.65, 0.6), (x, y, 0.3), kit.TIMBER)  # crates
    b.cylinder(0.26, 0.6, (1.4, -3.1, 0.3), kit.IRON, segments=6)  # a drum
    pennant(b, (-3.7, -3.4, 0), 5.5)


def telegraph_tower(b):
    # The *telgrafhane*'s tower: a plastered shaft on an ochre plinth, its courses, a band in the
    # owner's colour a little under a railed marble gallery, a lantern under a lead dome and its *alem*, the
    # mast with its insulators at the gallery's back corner; 2 x 2 m, 10 m.
    b.box((1.9, 1.9, 0.6), (0, 0, 0.3), kit.OCHRE)
    b.box((1.5, 1.5, 6.6), (0, 0, 3.3), kit.PLASTER)
    for z in (2.6, 4.8):
        b.box((1.56, 1.56, 0.16), (0, 0, z), kit.OCHRE)
    b.prism([(-0.4, 0), (0.4, 0), (0.4, 1.3), (0, 1.7), (-0.4, 1.3)], 0.1, (0, -0.76, 0.6), kit.DARK)  # the door
    for z in (3.5, 5.1):
        ind.sash_window(b, (0, -0.76, z), 0.4, 0.7, frame=kit.MARBLE, glass=kit.DARK)
    b.box((1.54, 1.54, 0.4), (0, 0, 6.0), PLAYER)  # the band, below the gallery's shadow
    b.box((2.1, 2.1, 0.18), (0, 0, 6.69), kit.MARBLE)  # the gallery
    for k in range(4):
        with b.at((0, 0, 6.78), 90 * k):
            ind.railing(b, -1.0, 1.0, -1.0, height=0.6, spacing=0.5)
    b.box((1.0, 1.0, 1.2), (0, 0, 7.38), kit.PLASTER)  # the lantern
    for k in range(2):
        with b.at((0, 0, 0), 90 * k):
            b.box((0.5, 0.06, 0.7), (0, -0.52, 7.4), kit.DARK)
    b.box((1.2, 1.2, 0.14), (0, 0, 8.05), kit.OCHRE)
    b.dome(0.6, (0, 0, 8.12), kit.LEAD, segments=8, rings=2, rise=0.7)
    kit.alem(b, 8.8, 0.6)
    ind.telegraph_mast(b, (0.55, 0.6, 6.78), 3.4)


def star_fort(b):
    # A *tabya*: stone-faced earthen walls grassed on top and coped in ochre, a diamond bastion at
    # each corner with its gun; the gate in an ochre gatehouse under a little lead dome, a pointed
    # arch and the gilded tughra; inside, the barracks under tile, the powder magazine domed in lead,
    # a cypress, the owner's pennant; 14 x 14 m.
    half = 4.4
    ind.bastions(b, half, 2.2, kit.STONE, "leaf_dark", band=kit.OCHRE)
    b.box((2.6, 1.8, 3.2), (0, -half, 1.6), kit.OCHRE)  # the gatehouse
    b.prism([(-0.6, 0), (0.6, 0), (0.6, 1.4), (0, 2.1), (-0.6, 1.4)], 0.1, (0, -half - 0.92, 0), kit.DARK)
    b.box((0.8, 0.06, 0.35), (0, -half - 0.94, 2.6), kit.GOLD)
    b.box((2.8, 2.0, 0.16), (0, -half, 3.28), kit.STONE)
    b.dome(0.8, (0, -half, 3.36), kit.LEAD, segments=8, rings=2, rise=0.75)
    with b.at((0, -half, 0)):
        kit.alem(b, 4.1, 0.6)
    _block(b, 4.2, 2.0, 2.8, (0.4, 1.7, 0), floors=1)  # the barracks
    _windows(b, (-0.9, 0.4, 1.7), 0.7, (1.5,), w=0.5, h=0.8)
    with b.at((0.4, 1.7, 0)):
        roof(b, 4.2, 2.0, 2.8, rise=0.8, eave=0.3)
    b.box((1.6, 1.6, 1.6), (-2.0, -1.3, 0.8), kit.OCHRE)  # the powder magazine
    b.dome(0.8, (-2.0, -1.3, 1.6), kit.LEAD, segments=8, rings=2, rise=0.7)
    with b.at((-2.6, 1.9, 0), 0, (0.7, 0.7, 0.7)):
        kit.cypress(b)
    pennant(b, (2.0, -1.6, 0), 7.0)


BUILDINGS = {
    f.__name__: f
    for f in (
        town_center, town_center_kingdom, house, house_kingdom, barracks, barracks_kingdom,
        lumber_camp, lumber_camp_kingdom, mill, mill_kingdom, mining_camp, mining_camp_kingdom,
        town_center_industrial, house_industrial, barracks_industrial, lumber_camp_industrial,
        mill_industrial, mining_camp_industrial,
        archery_range, stable, blacksmith, market, castle, foundry, kulliye, wonder,
        harbour, dockyard, coastal_tower, factory, telegraph_tower, star_fort,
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
