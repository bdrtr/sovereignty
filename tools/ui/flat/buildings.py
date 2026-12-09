"""The buildings, seen from the front: walls, roofs, doors and what each is for set before it."""

import math

from kit import (BRONZE, CLOTH, FIRE, FUR, GOLD, GRASS, GREEN, HORSE, INK, IRON,
                 PLASTER, RED, ROOF, SMOKE, SOIL, SOOT, STEEL, STONE, TEAM, THATCH, TIMBER, WATER,
                 WOOD, circle, ellipse, line, place, poly, rect, shape, stroke)
from people import spear
from registry import icon
from things import water, wheel

BASE = 118  # where the buildings stand


# --- Parts --------------------------------------------------------------------------------------------

def gable(x, y, w, h, fill, over=6):
    """A roof whose eaves run from x to x + w at height y, its ridge h above."""
    return poly([(x - over, y), (x + w / 2, y - h), (x + w + over, y)], fill, 4)


def hip(x, y, w, h, fill, over=6, ridge=0.4):
    inset = w * (1 - ridge) / 2
    return poly([(x - over, y), (x + inset, y - h), (x + w - inset, y - h), (x + w + over, y)], fill, 4)


def door(cx, bottom, w, h, fill=TIMBER.dark):
    r = w / 2
    return shape(f"M {cx - r},{bottom} L {cx - r},{bottom - h + r} A {r},{r} 0 0 1 {cx + r},{bottom - h + r} L {cx + r},{bottom} Z", fill)


def window(x, y, w=10, h=12, fill=SOOT.base, arch=False):
    return door(x + w / 2, y + h, w, h, fill) if arch else rect(x, y, w, h, fill, 2)


def merlons(x, y, w, fill, size=9, gap=7):
    n = max(2, int((w + gap) // (size + gap)))
    step = (w - size) / (n - 1)
    return [rect(x + i * step, y - size, size, size + 2, fill, 1.5) for i in range(n)]


def tower(cx, top, w, fill=STONE, cap="crenel", cap_fill=ROOF, base=BASE):
    parts = [rect(cx - w / 2, top, w, base - top, fill.base, 2)]
    if cap == "crenel":
        parts += [rect(cx - w / 2 - 3, top - 2, w + 6, 8, fill.dark, 2)] + merlons(cx - w / 2 - 3, top - 2, w + 6, fill.dark)
    elif cap == "cone":
        parts += [poly([(cx - w / 2 - 5, top + 2), (cx, top - w * 0.9), (cx + w / 2 + 5, top + 2)], cap_fill.base, 4)]
    return parts


def dome(cx, y, r, fill=GOLD, finial=True):
    parts = [shape(f"M {cx - r},{y} A {r},{r} 0 0 1 {cx + r},{y} Z", fill.base), rect(cx - r - 2, y - 2, 2 * r + 4, 5, fill.dark, 2)]
    if finial:
        parts += [line([(cx, y - r), (cx, y - r - 10)], fill.dark, 3), circle(cx, y - r - 12, 3.5, fill.dark)]
    return parts


def minaret(cx, top, base=BASE, w=10):
    return [rect(cx - w / 2, top + 10, w, base - top - 10, PLASTER.base, 2), rect(cx - w / 2 - 3, top + 26, w + 6, 5, PLASTER.dark, 2),
            poly([(cx - w / 2 - 1, top + 12), (cx, top - 6), (cx + w / 2 + 1, top + 12)], TEAM.base, 2)]


def pennant(x, y, h=20, cloth=TEAM):
    return [line([(x, y + h), (x, y)], TIMBER.dark, 3), poly([(x, y), (x + 18, y + 5), (x, y + 11)], cloth.base, 2)]


def logs(x, y, n=3, r=7):
    out = []
    for row in range(n):
        for i in range(n - row):
            cx, cy = x + i * 2 * r + row * r, y - row * (2 * r - 2)
            out += [circle(cx, cy, r, WOOD.base), circle(cx, cy, r * 0.45, WOOD.dark)]
    return out


def gold_rock(x, y, s=1.0):
    return place([poly([(0, 30), (8, 6), (26, 0), (42, 12), (46, 30)], STONE.dark, 4),
                  poly([(10, 18), (16, 12), (22, 18), (16, 24)], GOLD.base, 2), poly([(28, 22), (34, 16), (38, 22), (32, 28)], GOLD.base, 2),
                  poly([(22, 6), (26, 4), (28, 9)], GOLD.base, 2)], dx=x, dy=y, scale=s, about=(0, 0))


def pickaxe(x, y, turn=0, s=1.0):
    return place([line([(0, 34), (0, -8)], WOOD.base, 5), shape("M -22,-2 Q 0,-16 22,-2 Q 0,-10 -22,-2 Z", IRON.base, 4)],
                 dx=x, dy=y, turn=turn, scale=s, about=(0, 0))


def axe(x, y, turn=0, s=1.0):
    return place([line([(0, 32), (0, -14)], WOOD.base, 5), shape("M 0,-14 L 14,-20 Q 20,-8 14,4 L 0,-2 Z", STEEL.base, 2)],
                 dx=x, dy=y, turn=turn, scale=s, about=(0, 0))


def anvil(x, y, s=1.0):
    return place([shape("M -26,-12 L 18,-12 Q 30,-12 34,-20 Q 30,-2 16,-2 L 10,-2 L 10,6 L 18,14 L -18,14 L -10,6 L -10,-2 L -20,-2 Z", IRON.base, 3)],
                 dx=x, dy=y, scale=s, about=(0, 0))


def timbered(x, y, w, h, wall=PLASTER, beam=TIMBER):
    """A timber-framed wall: plaster between dark posts, a rail and braces."""
    return [rect(x, y, w, h, wall.base, 2), rect(x, y, w, 5, beam.base), rect(x, y + h - 5, w, 5, beam.base),
            rect(x, y, 5, h, beam.base), rect(x + w - 5, y, 5, h, beam.base), rect(x, y + h * 0.45, w, 4, beam.base)]


def stones(x, y, w, h, fill=STONE, rows=4):
    """A stone wall coursed in blocks."""
    out = [rect(x, y, w, h, fill.base, 2)]
    rh = h / rows
    for r in range(1, rows):
        out.append(rect(x + 2, y + r * rh - 1, w - 4, 2.5, fill.dark))
        off = 10 if r % 2 else 0
        for bx in range(int(x + 8 + off), int(x + w - 4), 20):
            out.append(rect(bx, y + r * rh, 2.5, rh - 1, fill.dark))
    return out


# --- The centre and homes -----------------------------------------------------------------------------

@icon("town_center", "buildings")
def town_center():
    return [pennant(64, 2, 22), timbered(10, 72, 30, 46), timbered(88, 72, 30, 46), hip(10, 74, 30, 18, ROOF.dark, 4),
            hip(88, 74, 30, 18, ROOF.dark, 4), stones(32, 56, 64, 62), gable(32, 58, 64, 34, ROOF.base),
            window(58, 36, 12, 12, TIMBER.dark, arch=True), door(64, BASE, 24, 34), rect(50, 66, 28, 5, GOLD.base, 2),
            window(18, 86, 12, 12), window(98, 86, 12, 12)]


@icon("house", "buildings")
def house():
    return [rect(80, 26, 12, 30, STONE.dark, 2), timbered(24, 66, 80, 52), gable(24, 68, 80, 44, THATCH.base, 8),
            door(48, BASE, 18, 28), window(72, 82, 16, 14, SOOT.base), rect(79, 82, 2, 14, TIMBER.base)]


@icon("barracks", "buildings")
def barracks():
    return [stones(12, 62, 104, 56), hip(12, 64, 104, 30, ROOF.base, 6, ridge=0.6), door(64, BASE, 26, 36),
            spear(28, 54, 112, head_len=16), spear(100, 54, 112, head_len=16),
            place([poly([(-12, -14), (12, -14), (12, 2), (0, 12), (-12, 2)], TEAM.base, 3), circle(0, -3, 4, GOLD.base)], dx=64, dy=74, about=(0, 0))]


@icon("granary", "buildings")
def granary():
    piers = [shape(f"M {x - 5},{BASE} L {x - 4},{98} L {x - 9},{94} L {x + 9},{94} L {x + 4},{98} L {x + 5},{BASE} Z", STONE.base) for x in (30, 64, 98)]
    sack = [ellipse(108, 108, 12, 11, CLOTH.base), rect(104, 94, 8, 6, CLOTH.dark, 2)]
    return [piers, rect(18, 52, 92, 42, WOOD.base, 3)] + [rect(x, 52, 3, 42, WOOD.dark) for x in range(28, 108, 14)] + \
           [gable(18, 54, 92, 36, THATCH.base, 8), door(64, 94, 18, 26, TIMBER.dark), sack]


@icon("market", "buildings")
def market():
    stripes = [shape(f"M {x},{40} L {x + 16},{40} L {x + 16},{58} Q {x + 8},{64} {x},{58} Z", RED.base if i % 2 == 0 else CLOTH.base)
               for i, x in enumerate(range(8, 120, 16))]
    goods = [circle(30, 80, 7, RED.base), circle(42, 80, 7, GOLD.base), circle(36, 72, 7, GREEN.base),
             rect(60, 68, 14, 18, BRONZE.base, 5), rect(80, 72, 12, 14, TEAM.base, 4), ellipse(104, 80, 10, 7, CLOTH.base)]
    return [line([(12, 118), (12, 40)], TIMBER.base, 6), line([(116, 118), (116, 40)], TIMBER.base, 6),
            rect(6, 30, 116, 12, RED.dark, 4), stripes, goods, rect(10, 86, 108, 32, WOOD.base, 3), rect(10, 86, 108, 6, WOOD.dark, 2)]


# --- Gathering ---------------------------------------------------------------------------------------

@icon("lumber_camp", "buildings")
def lumber_camp():
    return [line([(22, 118), (22, 50)], TIMBER.base, 6), line([(106, 118), (106, 50)], TIMBER.base, 6),
            poly([(8, 56), (64, 22), (120, 56)], WOOD.dark, 4), logs(24, 108, 4, 8), rect(84, 102, 28, 16, WOOD.base, 4),
            axe(98, 86, turn=30, s=0.9)]


@icon("mining_camp", "buildings")
def mining_camp():
    return [line([(20, 118), (20, 56)], TIMBER.base, 6), line([(62, 118), (62, 56)], TIMBER.base, 6),
            poly([(10, 60), (40, 34), (72, 60)], WOOD.dark, 4), gold_rock(56, 72, 1.4), pickaxe(30, 90, turn=-20, s=0.9),
            rect(14, 104, 30, 14, WOOD.base, 3), circle(22, 102, 5, GOLD.base), circle(34, 102, 5, GOLD.base)]


@icon("mill", "buildings")
def mill():
    blades = []
    for a in (35, 125, 215, 305):
        blades.append(place([rect(-4, -56, 8, 56, TIMBER.base, 2), rect(-14, -52, 12, 40, CLOTH.base, 2)], dx=64, dy=44, turn=a, about=(0, 0)))
    return [shape("M 44,118 L 50,50 L 78,50 L 84,118 Z", PLASTER.base), poly([(42, 54), (64, 22), (86, 54)], THATCH.base, 4),
            door(64, BASE, 16, 24), window(59, 66, 10, 12, SOOT.base, arch=True), blades, circle(64, 44, 6, TIMBER.dark)]


@icon("farm", "buildings")
def farm():
    rows = [shape(f"M {64 + (x - 64) * 0.6},{40} L {64 + (x + 12 - 64) * 0.6},{40} L {x + 12},{104} L {x},{104} Z", SOIL.base if i % 2 else SOIL.dark)
            for i, x in enumerate(range(4, 124, 12))]
    wheat = [line([(x, 102), (x, 84)], GOLD.dark, 3) for x in range(14, 120, 12)] + [ellipse(x, 82, 3.5, 7, GOLD.base) for x in range(14, 120, 12)]
    fence = [rect(4, 104, 120, 5, WOOD.base, 2), rect(4, 112, 120, 5, WOOD.base, 2)] + [rect(x, 100, 6, 20, WOOD.dark, 2) for x in (6, 40, 76, 112)]
    return [shape("M 30,40 L 98,40 L 124,104 L 4,104 Z", GRASS.dark), rows, wheat, fence]


# --- Roads and rails ---------------------------------------------------------------------------------------

def road(fill, edge):
    return [shape("M 4,124 L 124,124 L 80,12 L 48,12 Z", GRASS.dark), shape("M 18,124 L 110,124 L 74,12 L 54,12 Z", fill.base),
            stroke("M 36,124 L 60,12", edge, 3), stroke("M 92,124 L 68,12", edge, 3)]


@icon("track", "buildings")
def track():
    return road(SOIL, SOIL.dark) + [ellipse(56, 90, 6, 3, SOIL.dark), ellipse(76, 52, 4, 2, SOIL.dark)]


@icon("stone_road", "buildings")
def stone_road():
    flags = []
    for i, y in enumerate(range(20, 124, 14)):
        k = (y - 12) / 112
        left, right = 54 - 36 * k, 74 + 36 * k
        cols = 3 if i % 2 else 2
        for c in range(cols):
            w = (right - left) / cols
            flags.append(rect(left + c * w + 1.5, y - 6 + 1.5, w - 3, 11 * (0.6 + 0.4 * k), STONE.base, 2))
    return [shape("M 4,124 L 124,124 L 80,12 L 48,12 Z", GRASS.dark), shape("M 18,124 L 110,124 L 74,12 L 54,12 Z", STONE.dark), flags]


def rails(rail=IRON, sleeper=TIMBER):
    ties = []
    for y in range(18, 128, 14):
        k = (y - 8) / 116
        ties.append(rect(52 - 44 * k, y, 24 + 88 * k, 5 + 3 * k, sleeper.base, 2))
    return [shape("M 4,124 L 124,124 L 82,8 L 46,8 Z", SOIL.dark), ties,
            stroke("M 28,128 L 56,8", rail.base, 6), stroke("M 100,128 L 72,8", rail.base, 6)]


@icon("wagon_rail", "buildings")
def wagon_rail():
    return rails(rail=WOOD)


@icon("bridge", "buildings")
def bridge():
    return [water(98), shape("M 0,62 L 128,62 L 128,104 L 108,104 Q 108,78 86,78 Q 64,78 64,104 Q 64,78 42,78 Q 20,78 20,104 L 0,104 Z", STONE.base, 2),
            rect(0, 54, 128, 10, STONE.dark, 2)] + merlons(0, 54, 128, STONE.dark, 8, 8)


@icon("station", "buildings")
def station():
    clock = [circle(64, 34, 11, CLOTH.base), line([(64, 34), (64, 26)], INK, 2.5), line([(64, 34), (70, 36)], INK, 2.5)]
    return [rect(14, 44, 100, 56, RED.dark, 3), gable(30, 46, 68, 30, SOOT.base, 6), clock,
            [window(x, 56, 12, 18, SOOT.base, arch=True) for x in (22, 42, 74, 94)], door(64, 100, 16, 30, TIMBER.dark),
            rect(4, 86, 120, 8, STONE.base, 2), rect(0, 110, 128, 5, IRON.base, 2), rect(0, 120, 128, 5, IRON.base, 2)] + \
           [rect(x, 108, 6, 20, TIMBER.base, 1) for x in range(4, 128, 16)]


# --- Fences, walls, towers, gates ------------------------------------------------------------------------

@icon("wooden_fence", "buildings")
def wooden_fence():
    return [rect(4, 62, 120, 10, WOOD.base, 3), rect(4, 90, 120, 10, WOOD.base, 3)] + \
           [poly([(x, 118), (x, 52), (x + 7, 44), (x + 14, 52), (x + 14, 118)], WOOD.dark, 3) for x in (10, 57, 104)]


def palisade(x0=4, x1=124, top=34, fill=WOOD):
    return [poly([(x, BASE), (x, top + 8 + (i % 2) * 4), (x + 7, top + (i % 2) * 4), (x + 14, top + 8 + (i % 2) * 4), (x + 14, BASE)],
                 fill.base if i % 2 else fill.dark, 2) for i, x in enumerate(range(x0, x1 - 12, 16))]


@icon("wooden_wall", "buildings")
def wooden_wall():
    return palisade() + [rect(4, 70, 120, 6, TIMBER.base, 2)]


@icon("wooden_gate", "buildings")
def wooden_gate():
    return palisade(top=26) + [rect(30, 54, 68, 64, TIMBER.dark, 3), rect(34, 58, 28, 60, WOOD.base, 2), rect(66, 58, 28, 60, WOOD.base, 2),
                               rect(34, 70, 60, 5, TIMBER.dark), rect(34, 98, 60, 5, TIMBER.dark), rect(22, 46, 84, 10, TIMBER.base, 3)]


@icon("watch_tower", "buildings")
def watch_tower():
    legs = [line([(30, 118), (44, 50)], TIMBER.base, 7), line([(98, 118), (84, 50)], TIMBER.base, 7),
            line([(36, 90), (92, 64)], TIMBER.dark, 4), line([(92, 90), (36, 64)], TIMBER.dark, 4)]
    return [legs, rect(34, 34, 60, 22, WOOD.base, 3), rect(30, 52, 68, 6, TIMBER.dark, 2), window(52, 38, 24, 10, SOOT.base),
            poly([(26, 36), (64, 8), (102, 36)], THATCH.base, 4), pennant(64, -4, 14)]


@icon("arrow_tower", "buildings")
def arrow_tower():
    return [tower(64, 40, 44, STONE, "cone", ROOF), rect(61, 62, 6, 18, INK, 3), rect(61, 90, 6, 16, INK, 3),
            rect(38, 50, 52, 5, STONE.dark, 2), pennant(64, -6, 12)]


@icon("stone_tower", "buildings")
def stone_tower():
    return [stones(36, 34, 56, 84, STONE, 6), rect(33, 30, 62, 8, STONE.dark, 2)] + merlons(33, 30, 62, STONE.dark, 10, 7) + \
           [rect(60, 52, 8, 18, INK, 3), rect(60, 84, 8, 18, INK, 3)]


@icon("stone_wall", "buildings")
def stone_wall():
    return [stones(4, 52, 120, 66, STONE, 4), rect(2, 46, 124, 8, STONE.dark, 2)] + merlons(2, 46, 124, STONE.dark, 11, 7)


@icon("stone_gate", "buildings")
def stone_gate():
    portcullis = [rect(x, 70, 3, 48, IRON.base) for x in range(48, 82, 8)] + [rect(44, 80 + i * 12, 40, 3, IRON.base) for i in range(3)]
    return [stones(30, 40, 68, 78, STONE, 5), rect(28, 36, 72, 7, STONE.dark, 2), merlons(28, 36, 72, STONE.dark, 9, 6),
            door(64, BASE, 40, 52, SOOT.base), portcullis, tower(16, 24, 28, STONE, "crenel"), tower(112, 24, 28, STONE, "crenel")]


@icon("castle", "buildings")
def castle():
    return [pennant(64, 0, 18), stones(40, 26, 48, 60, STONE, 4), rect(37, 22, 54, 7, STONE.dark, 2), merlons(37, 22, 54, STONE.dark, 9, 6),
            stones(14, 70, 100, 48, STONE, 3), rect(12, 66, 104, 6, STONE.dark, 2), merlons(12, 66, 104, STONE.dark, 9, 7),
            tower(16, 46, 24, STONE, "cone", TEAM), tower(112, 46, 24, STONE, "cone", TEAM),
            door(64, BASE, 24, 32, TIMBER.dark), window(59, 40, 10, 14, INK, arch=True)]


@icon("coastal_tower", "buildings")
def coastal_tower():
    return [tower(64, 30, 40, STONE, "crenel"), rect(42, 54, 44, 6, RED.base), rect(42, 76, 44, 6, RED.base),
            circle(64, 44, 7, SOOT.base), poly([(4, 128), (20, 96), (44, 100), (54, 128)], STONE.dark, 3),
            poly([(74, 128), (90, 100), (112, 96), (124, 128)], STONE.dark, 3), water(116)]


# --- Military buildings ---------------------------------------------------------------------------------

@icon("archery_range", "buildings")
def archery_range():
    target = [circle(64, 60, 40, CLOTH.base), circle(64, 60, 31, RED.base), circle(64, 60, 21, CLOTH.base), circle(64, 60, 11, RED.base)]
    arrows = [place([line([(0, 0), (-30, 0)], WOOD.dark, 3), poly([(-30, -5), (-40, -5), (-36, 0), (-40, 5), (-30, 5)], TEAM.base)],
                    dx=x, dy=y, turn=t, about=(0, 0)) for x, y, t in ((70, 56, -20), (58, 70, 20), (80, 74, -40))]
    return [line([(36, 118), (52, 60)], TIMBER.base, 7), line([(92, 118), (76, 60)], TIMBER.base, 7), target, arrows,
            rect(14, 104, 30, 14, THATCH.base, 4), rect(84, 104, 30, 14, THATCH.base, 4)]


@icon("stable", "buildings")
def stable():
    head = [shape("M 52,98 L 54,78 Q 60,64 72,60 L 82,64 Q 74,72 72,98 Z", HORSE.base),
            ellipse(80, 72, 12, 7, HORSE.base, turn=40), poly([(66, 62), (68, 52), (74, 60)], HORSE.base, 2),
            stroke("M 66,60 Q 58,70 54,86", FUR.dark, 6), circle(76, 68, 2, INK)]
    return [timbered(14, 54, 100, 64), gable(14, 56, 100, 38, ROOF.base, 8), rect(42, 70, 44, 48, SOOT.base, 3),
            head, rect(42, 96, 44, 22, WOOD.dark, 2), line([(42, 96), (86, 118)], TIMBER.base, 4), line([(86, 96), (42, 118)], TIMBER.base, 4)]


@icon("blacksmith", "buildings")
def blacksmith():
    return [rect(84, 14, 16, 44, STONE.dark, 2), circle(92, 10, 7, SMOKE.base), circle(102, 4, 5, SMOKE.dark),
            stones(10, 54, 92, 64, STONE, 4), hip(10, 56, 92, 26, SOOT.base, 6), door(36, BASE, 26, 40, SOOT.base),
            shape("M 26,118 Q 36,94 46,118 Z", FIRE.base), anvil(86, 102, 1.0), line([(100, 80), (114, 70)], WOOD.base, 4),
            rect(108, 62, 14, 10, IRON.dark, 2)]


@icon("siege_workshop", "buildings")
def siege_workshop():
    return [line([(14, 118), (14, 40)], TIMBER.base, 7), line([(14, 42), (74, 20)], TIMBER.base, 6), line([(70, 22), (70, 56)], CLOTH.dark, 2),
            rect(64, 56, 12, 10, STONE.dark, 2), line([(14, 80), (40, 52)], TIMBER.dark, 4),
            rect(36, 66, 84, 52, WOOD.base, 3), gable(36, 68, 84, 26, WOOD.dark, 6), rect(54, 82, 48, 36, SOOT.base, 3),
            wheel(78, 104, 15), line([(56, 108), (104, 84)], WOOD.base, 5)]


# --- The ages' great buildings ------------------------------------------------------------------------

@icon("university", "buildings")
def university():
    cols = [rect(x, 66, 8, 44, PLASTER.base, 2) for x in range(22, 108, 17)]
    book = [shape("M 64,46 Q 52,40 44,44 L 44,58 Q 52,54 64,60 Z", CLOTH.base), shape("M 64,46 Q 76,40 84,44 L 84,58 Q 76,54 64,60 Z", CLOTH.dark)]
    return [dome(64, 30, 14, TEAM), rect(12, 108, 104, 10, PLASTER.dark, 2), rect(16, 62, 96, 6, PLASTER.dark, 2), cols,
            poly([(10, 64), (64, 30), (118, 64)], PLASTER.base, 4), book]


@icon("temple", "buildings")
def temple():
    cols = [rect(x, 66, 8, 42, CLOTH.base, 2) for x in (24, 42, 78, 96)]
    return [dome(64, 52, 32, TEAM), rect(18, 50, 92, 14, CLOTH.dark, 3), cols, door(64, 108, 18, 30, GOLD.dark),
            rect(10, 106, 108, 6, CLOTH.dark, 2), rect(4, 112, 120, 6, STONE.base, 2)]


@icon("kulliye", "buildings")
def kulliye():
    return [minaret(16, 10), minaret(112, 10), rect(26, 70, 76, 48, PLASTER.base, 2), dome(64, 64, 26, STONE),
            dome(36, 74, 10, STONE, finial=False), dome(92, 74, 10, STONE, finial=False), rect(26, 66, 76, 6, PLASTER.dark, 2),
            [window(x, 82, 9, 14, TEAM.dark, arch=True) for x in (34, 50, 69, 85)], door(64, BASE, 16, 18, TEAM.dark)]


@icon("wonder", "buildings")
def wonder():
    cols = [rect(x, 60, 7, 40, PLASTER.base, 2) for x in range(24, 106, 13)]
    return [rect(4, 112, 120, 6, STONE.dark, 2), rect(12, 104, 104, 8, STONE.base, 2), rect(18, 98, 92, 7, PLASTER.dark, 2), cols,
            rect(16, 54, 96, 8, GOLD.dark, 3), rect(30, 40, 68, 14, PLASTER.base, 3), dome(64, 40, 26, GOLD),
            tower(14, 30, 10, PLASTER, "cone", GOLD, base=100), tower(114, 30, 10, PLASTER, "cone", GOLD, base=100)]


# --- The nations' own -----------------------------------------------------------------------------------

def ger(cx, base, w, h):
    return [shape(f"M {cx - w / 2},{base} L {cx - w / 2},{base - h * 0.45} Q {cx},{base - h * 1.25} {cx + w / 2},{base - h * 0.45} L {cx + w / 2},{base} Z", CLOTH.base),
            rect(cx - w / 2, base - h * 0.5, w, h * 0.12, TEAM.base), door(cx, base, w * 0.24, h * 0.38, RED.base)]


@icon("ordu", "buildings")
def ordu():
    tug = [line([(64, 118), (64, 14)], TIMBER.base, 4), poly([(64, 2), (69, 14), (59, 14)], STEEL.base, 2),
           shape("M 58,16 Q 52,36 56,52 L 64,40 L 72,52 Q 76,36 70,16 Z", CLOTH.base)]
    return [tug, ger(30, BASE, 48, 50), ger(98, BASE, 48, 50), ger(64, BASE, 40, 36)]


@icon("thema_fort", "buildings")
def thema_fort():
    banded = [rect(22, 56, 84, 62, STONE.base, 2)] + [rect(22, y, 84, 5, RED.base) for y in (68, 84, 100)]
    return [dome(64, 52, 18, TEAM), banded, rect(20, 52, 88, 6, STONE.dark, 2), merlons(20, 52, 88, STONE.dark, 8, 8),
            tower(14, 38, 26, STONE, "crenel"), tower(114, 38, 26, STONE, "crenel"),
            rect(4, 60, 20, 4, RED.base), rect(104, 60, 20, 4, RED.base), rect(4, 82, 20, 4, RED.base), rect(104, 82, 20, 4, RED.base),
            door(64, BASE, 22, 32, TIMBER.dark)]


@icon("motte", "buildings")
def motte():
    return [shape("M 0,124 Q 30,74 64,70 Q 98,74 128,124 Z", GRASS.dark), palisade(30, 102, 62, WOOD),
            rect(44, 28, 40, 44, WOOD.base, 3), rect(40, 24, 48, 8, TIMBER.base, 2), merlons(40, 24, 48, TIMBER.base, 8, 5),
            window(59, 40, 10, 14, SOOT.base, arch=True), pennant(64, 0, 14)]


@icon("star_fort", "buildings")
def star_fort():
    pts = []
    for i in range(10):
        a = -math.pi / 2 + i * math.pi / 5
        r = 60 if i % 2 == 0 else 34
        pts.append((64 + r * math.cos(a), 66 + r * math.sin(a)))
    inner = [(64 + 26 * math.cos(-math.pi / 2 + i * 2 * math.pi / 5), 66 + 26 * math.sin(-math.pi / 2 + i * 2 * math.pi / 5)) for i in range(5)]
    return [poly(pts, STONE.dark, 4), poly([(64 + (x - 64) * 0.82, 66 + (y - 66) * 0.82) for x, y in pts], STONE.base, 3),
            poly(inner, GRASS.dark, 3), rect(56, 58, 16, 14, PLASTER.base, 2), pennant(64, 36, 22)]


# --- Water ------------------------------------------------------------------------------------------------

@icon("harbour", "buildings")
def harbour():
    anchor = [circle(84, 30, 6, STEEL.dark), line([(84, 36), (84, 74)], STEEL.dark, 6), line([(72, 44), (96, 44)], STEEL.dark, 5),
              stroke("M 64,62 Q 70,80 84,80 Q 98,80 104,62", STEEL.dark, 6)]
    return [water(100), rect(0, 86, 128, 10, WOOD.base, 2)] + [rect(x, 94, 8, 34, TIMBER.base, 2) for x in (10, 52, 94)] + \
           [rect(24, 74, 10, 14, TIMBER.dark, 3), rect(110, 74, 10, 14, TIMBER.dark, 3), anchor, line([(29, 76), (30, 40), (14, 20)], CLOTH.dark, 3)]


@icon("dockyard", "buildings")
def dockyard():
    ribs = [stroke(f"M {x},{48 + abs(x - 64) * 0.2} Q {x + 2},{96} {x + 8},{100}", WOOD.base, 5) for x in range(32, 100, 13)]
    return [line([(112, 118), (112, 14)], TIMBER.base, 7), line([(112, 16), (66, 16)], TIMBER.base, 6),
            line([(72, 16), (72, 36)], CLOTH.dark, 2), rect(66, 36, 12, 10, WOOD.dark, 2),
            rect(18, 98, 92, 8, WOOD.dark, 3), ribs, line([(24, 52), (104, 52)], WOOD.dark, 5),
            poly([(4, 118), (10, 104), (118, 104), (124, 118)], STONE.base, 3), water(120)]


# --- Industry -------------------------------------------------------------------------------------------------

@icon("foundry", "buildings")
def foundry():
    smoke = [circle(30, 14, 9, SMOKE.base), circle(42, 8, 7, SMOKE.dark)]
    return [smoke, rect(18, 20, 20, 60, RED.dark, 2), rect(16, 18, 24, 6, SOOT.base, 2), rect(10, 56, 108, 62, RED.dark, 3),
            hip(10, 58, 108, 18, SOOT.base, 4, 0.8), shape("M 40,118 L 40,90 Q 64,70 88,90 L 88,118 Z", SOOT.base),
            shape("M 48,118 Q 64,88 80,118 Z", FIRE.base), shape("M 56,118 Q 64,100 72,118 Z", FIRE.light),
            [window(x, 74, 10, 14, GOLD.dark, arch=True) for x in (18, 100)]]


@icon("factory", "buildings")
def factory():
    teeth = poly([(8, 60)] + [p for x in range(8, 112, 26) for p in ((x, 60), (x, 38), (x + 26, 60))] + [(112, 60)], SOOT.base, 3)
    smoke = [circle(108, 12, 10, SMOKE.base), circle(120, 6, 7, SMOKE.dark), circle(96, 20, 7, SMOKE.base)]
    return [smoke, rect(98, 20, 16, 50, RED.dark, 2), rect(96, 18, 20, 6, SOOT.base, 2), teeth, rect(8, 60, 104, 58, RED.base, 3),
            [window(x, 72, 16, 14, WATER.dark) for x in (16, 42, 68)], [window(x, 94, 16, 14, WATER.dark) for x in (16, 68)],
            rect(42, 92, 18, 26, SOOT.base, 2)]


@icon("telegraph_tower", "buildings")
def telegraph_tower():
    return [poly([(40, 118), (56, 40), (72, 40), (88, 118)], WOOD.base, 3), rect(50, 70, 28, 48, WOOD.dark, 2),
            door(64, BASE, 12, 20, SOOT.base), line([(64, 40), (64, 6)], TIMBER.base, 6),
            line([(36, 14), (92, 26)], SOOT.base, 7), line([(36, 14), (30, 34)], SOOT.base, 6), line([(92, 26), (100, 6)], SOOT.base, 6),
            circle(64, 20, 4, GOLD.base), line([(0, 60), (44, 84)], IRON.dark, 2), line([(84, 84), (128, 60)], IRON.dark, 2)]
