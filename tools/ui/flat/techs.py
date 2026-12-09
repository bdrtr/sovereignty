"""The technologies: each by what it is about — a tool, a document, a machine — or, where it
improves one thing, that thing's own icon with a badge: two chevrons for a line's upgrade, a
numeral for a tier, a star for the rest."""

import math

from kit import (BRONZE, CLOTH, FIRE, FOREST, GOLD, GRASS, GREEN, HAIR, HORSE, INK, IRON,
                 LEATHER, PLASTER, RED, SKIN, SMOKE, SOIL, SOOT, STEEL, STONE, TEAM, THATCH, TIMBER,
                 WATER, WOOD, circle, ellipse, line, place, poly, rect, shape, stroke)
from buildings import gold_rock, merlons, rails, stones
from orders import arrow
from people import bow
from registry import ICONS, icon
from things import hull, square_sail, water, wheel

BADGE_INK = "#6b4706"


# --- Badges ---------------------------------------------------------------------------------------

def badged(subject, mark):
    """`subject` drawn a little smaller toward the top left, a gold badge carrying `mark` at the
    bottom right."""
    return [place(subject, dx=-8, dy=-8, scale=0.86, about=(64, 64)),
            circle(104, 104, 22, GOLD.dark), circle(104, 104, 18, GOLD.base), mark]


def chevrons():
    return [poly([(92, 108 - d), (104, 96 - d), (116, 108 - d), (116, 114 - d), (104, 102 - d), (92, 114 - d)], BADGE_INK, 1.5) for d in (0, 11)]


def numeral(n):
    bars = [rect(104 - (n - 1) * 5 + i * 10 - 2.5, 94, 5, 20, BADGE_INK, 1) for i in range(n)]
    w = (n - 1) * 10 + 12
    return bars + [rect(104 - w / 2, 92, w, 4, BADGE_INK, 1), rect(104 - w / 2, 112, w, 4, BADGE_INK, 1)]


def star():
    pts = []
    for i in range(8):
        a = -math.pi / 2 + i * math.pi / 4
        r = 13 if i % 2 == 0 else 4.5
        pts.append((104 + r * math.cos(a), 104 + r * math.sin(a)))
    return poly(pts, BADGE_INK, 1.5)


def line_upgrade(tech, unit):
    icon(tech, "lines")(lambda: badged(ICONS[unit](), chevrons()))


def improves(tech, subject, group="techs"):
    icon(tech, group)(lambda: badged(ICONS[subject](), star()))


def tiers(tech):
    for n in (2, 3):
        icon(f"{tech}_{n}", "tiers")(lambda n=n: badged(ICONS[tech](), numeral(n)))


# --- Villagers' tools ---------------------------------------------------------------------------------

@icon("wheelbarrow", "techs")
def wheelbarrow():
    return [line([(60, 96), (118, 112)], WOOD.dark, 6), line([(60, 82), (122, 92)], WOOD.dark, 6),
            shape("M 6,54 L 84,54 L 74,92 L 22,92 Z", WOOD.base, 4), rect(4, 50, 84, 8, WOOD.dark, 3),
            ellipse(28, 50, 12, 8, CLOTH.base), ellipse(50, 46, 14, 9, CLOTH.dark), wheel(32, 104, 16), line([(40, 92), (34, 120)], WOOD.dark, 5)]


@icon("hand_cart", "techs")
def hand_cart():
    logs = [rect(14, 50, 64, 12, WOOD.dark, 6), rect(20, 40, 60, 12, WOOD.base, 6), ellipse(14, 56, 5, 6, THATCH.base)]
    return [line([(80, 74), (124, 54)], WOOD.dark, 6), logs, ellipse(60, 46, 16, 12, CLOTH.base),
            rect(8, 62, 76, 22, WOOD.base, 3), rect(8, 62, 76, 5, WOOD.dark, 2), wheel(44, 98, 22)]


@icon("census", "techs")
def census():
    people = [[circle(x, y - 8, 5, SKIN.dark), shape(f"M {x - 8},{y + 6} Q {x - 8},{y - 2} {x},{y - 2} Q {x + 8},{y - 2} {x + 8},{y + 6} Z", TEAM.base)]
              for y in (44, 70, 96) for x in (36, 56, 76)]
    return [rect(18, 16, 92, 98, PLASTER.base, 6), ellipse(64, 16, 50, 9, PLASTER.dark), ellipse(64, 114, 50, 9, PLASTER.dark), people,
            [line([(88, y), (100, y)], STONE.dark, 3) for y in (42, 68, 94)]]


@icon("double_axe", "techs")
def double_axe():
    head = shape("M 64,22 Q 32,10 16,26 Q 26,44 16,62 Q 32,78 64,66 Q 96,78 112,62 Q 102,44 112,26 Q 96,10 64,22 Z", STEEL.base, 3)
    return [rect(58, 22, 12, 104, WOOD.base, 6), head, rect(54, 26, 20, 38, STEEL.dark, 5)]


@icon("bow_saw", "techs")
def bow_saw():
    return [stroke("M 14,92 Q 14,20 64,18 Q 114,20 114,92", WOOD.base, 9), rect(10, 88, 108, 10, STEEL.base, 2)] + \
           [poly([(x, 98), (x + 4, 106), (x + 8, 98)], STEEL.dark) for x in range(14, 112, 8)] + \
           [rect(6, 84, 14, 30, WOOD.dark, 5), rect(108, 84, 14, 30, WOOD.dark, 5), line([(30, 50), (98, 50)], LEATHER.dark, 3)]


@icon("two_man_saw", "techs")
def two_man_saw():
    blade = shape("M 16,48 L 112,48 L 112,64 Q 64,92 16,64 Z", STEEL.base, 3)
    teeth = [poly([(16 + i * 8, 64 + 14 * math.sin(math.pi * i / 12)), (20 + i * 8, 72 + 16 * math.sin(math.pi * (i + 0.5) / 12)),
                   (24 + i * 8, 64 + 14 * math.sin(math.pi * (i + 1) / 12))], STEEL.dark) for i in range(12)]
    return [blade, teeth, rect(0, 30, 16, 42, WOOD.base, 6), rect(112, 30, 16, 42, WOOD.base, 6)]


@icon("plow", "techs")
def plow():
    return [line([(18, 26), (66, 88)], WOOD.base, 8), line([(40, 22), (70, 70)], WOOD.dark, 6), line([(66, 84), (126, 64)], WOOD.base, 7),
            shape("M 56,82 L 84,80 L 98,104 L 62,104 Z", IRON.base, 3), shape("M 4,118 Q 64,96 124,118 L 124,128 L 4,128 Z", SOIL.base),
            rect(12, 20, 16, 10, WOOD.dark, 4)]


@icon("irrigation", "techs")
def irrigation():
    sprouts = [[line([(x, 70), (x, 54)], GREEN.dark, 4), ellipse(x - 6, 54, 6, 3, GREEN.base, -30), ellipse(x + 6, 52, 6, 3, GREEN.base, 30)]
               for x in (20, 44, 92, 116)]
    return [rect(0, 66, 128, 62, SOIL.base), shape("M 50,66 L 78,66 L 92,128 L 36,128 Z", WATER.base), sprouts,
            rect(42, 20, 8, 70, TIMBER.base, 2), rect(78, 20, 8, 70, TIMBER.base, 2), rect(46, 30, 36, 28, WOOD.base, 3), rect(40, 16, 48, 8, TIMBER.dark, 3)]


@icon("three_field_system", "techs")
def three_field_system():
    def field(x0, x1, fill):
        return shape(f"M {64 + (x0 - 64) * 0.55},26 L {64 + (x1 - 64) * 0.55},26 L {x1},116 L {x0},116 Z", fill)
    wheat = [ellipse(x, y, 3, 6, GOLD.dark) for y in (50, 74, 98) for x in (60 + (y - 26) * 0.0, 64 + (y - 26) * 0.05)]
    return [field(4, 46, GREEN.base), field(46, 84, GOLD.base), field(84, 124, SOIL.base), wheat,
            [line([(64 + (x - 64) * 0.55 + 4, 30), (x + 6, 112)], SOIL.dark, 3) for x in (90, 104)],
            [ellipse(16 + (y - 26) * 0.1 + i * 10, y, 5, 4, GREEN.dark) for y in (60, 96) for i in range(2)]]


@icon("gold_mining", "techs")
def gold_mining():
    lantern = [line([(84, 10), (84, 22)], IRON.dark, 3), rect(72, 22, 24, 6, IRON.dark, 2), rect(74, 28, 20, 28, FIRE.light, 4),
               rect(70, 54, 28, 6, IRON.dark, 2), line([(74, 28), (74, 54)], IRON.dark, 3), line([(94, 28), (94, 54)], IRON.dark, 3)]
    return [gold_rock(6, 58, 2.5), lantern]


@icon("deep_gallery", "techs")
def deep_gallery():
    return [shape("M 0,128 L 0,40 Q 64,-6 128,40 L 128,128 Z", STONE.dark), shape("M 26,128 L 26,52 L 102,52 L 102,128 Z", SOOT.dark),
            rect(20, 44, 88, 12, TIMBER.base, 3), rect(20, 44, 12, 84, TIMBER.base, 3), rect(96, 44, 12, 84, TIMBER.base, 3),
            stroke("M 40,128 L 58,70", IRON.base, 4), stroke("M 88,128 L 70,70", IRON.base, 4),
            [rect(46 + (128 - y) * 0.05, y, 36 - (128 - y) * 0.1, 4, TIMBER.dark, 1) for y in (78, 94, 112)],
            [circle(x, y, 4, GOLD.base) for x, y in ((10, 64), (116, 76), (12, 100))]]


# --- Arms and armour ---------------------------------------------------------------------------------------

@icon("iron_casting", "techs")
def iron_casting():
    ladle = place([shape("M -24,-14 L 24,-14 Q 24,18 0,18 Q -24,18 -24,-14 Z", IRON.base, 3), rect(20, -12, 52, 8, IRON.dark, 4)], dx=44, dy=36, turn=-30, about=(0, 0))
    stream = shape("M 26,48 Q 30,70 42,92 L 50,92 Q 38,70 38,46 Z", FIRE.base)
    mould = [rect(14, 92, 100, 24, STONE.dark, 4), rect(24, 98, 80, 10, FIRE.base, 5), rect(30, 100, 40, 6, FIRE.light, 3)]
    return [mould, stream, ladle, circle(74, 84, 3, FIRE.light), circle(64, 78, 2.5, FIRE.light), circle(84, 90, 2.5, FIRE.light)]


@icon("fletching", "techs")
def fletching():
    def arrow_(dx, t):
        return place([line([(0, 50), (0, -40)], WOOD.base, 5), poly([(0, -58), (8, -38), (-8, -38)], STEEL.base, 2),
                      poly([(0, 30), (10, 40), (10, 58), (0, 48)], TEAM.base, 2), poly([(0, 30), (-10, 40), (-10, 58), (0, 48)], TEAM.dark, 2)],
                     dx=64 + dx, dy=64, turn=t, about=(0, 0))
    return [arrow_(-26, -18), arrow_(26, 18), arrow_(0, 0), rect(36, 78, 56, 9, LEATHER.base, 4)]


@icon("scale_armor", "techs")
def scale_armor():
    body = "M 30,20 L 50,14 Q 64,26 78,14 L 98,20 L 104,46 L 96,50 L 96,114 L 32,114 L 32,50 L 24,46 Z"
    scales = [shape(f"M {x - 7},{y} Q {x},{y + 11} {x + 7},{y} Z", STEEL.base) for y in range(34, 112, 10) for x in range(40 + (y // 10) % 2 * 7, 92, 14)]
    return [shape(body, STEEL.dark, 4), scales, rect(30, 92, 68, 9, LEATHER.base, 3), circle(64, 96, 5, GOLD.base)]


@icon("horse_armor", "techs")
def horse_armor():
    head = [shape("M 24,128 L 28,84 Q 40,46 70,30 L 94,40 Q 78,60 74,128 Z", HORSE.base),
            ellipse(94, 62, 26, 15, HORSE.base, turn=48), poly([(62, 34), (66, 10), (78, 32)], HORSE.base, 3), stroke("M 60,28 Q 36,52 28,96", HAIR.base, 10)]
    chanfron = [shape("M 70,34 L 90,44 L 116,84 L 104,92 L 76,56 Z", STEEL.base, 3), circle(84, 50, 5, GOLD.base),
                shape("M 30,96 Q 50,76 76,80 L 74,128 L 26,128 Z", STEEL.dark), circle(86, 64, 3, INK)]
    return [head, chanfron]


@icon("leather_vest", "techs")
def leather_vest():
    return [shape("M 30,22 L 52,14 Q 64,34 76,14 L 98,22 L 100,50 L 94,54 L 96,116 L 70,116 L 64,40 L 58,116 L 32,116 L 34,54 L 28,50 Z", LEATHER.base, 4),
            [circle(54, y, 3.5, GOLD.base) for y in (60, 78, 96)], [circle(74, y, 3.5, GOLD.base) for y in (60, 78, 96)],
            line([(36, 100), (92, 100)], LEATHER.dark, 4)]


# --- The army -------------------------------------------------------------------------------------------

@icon("drill", "techs")
def drill():
    drum = [ellipse(64, 104, 46, 14, TEAM.dark), rect(18, 60, 92, 44, TEAM.base), ellipse(64, 60, 46, 14, CLOTH.base)] + \
           [line([(x, 72), (x + 14, 102)], GOLD.base, 3) for x in (22, 50, 78)] + [line([(x + 14, 72), (x, 102)], GOLD.base, 3) for x in (22, 50, 78)]
    sticks = [line([(30, 14), (56, 56)], WOOD.base, 6), circle(56, 56, 6, CLOTH.dark), line([(100, 12), (76, 54)], WOOD.base, 6), circle(76, 54, 6, CLOTH.dark)]
    return [drum, sticks]


@icon("mobilisation", "techs")
def mobilisation():
    horn = shape("M 14,86 Q 30,40 80,36 L 112,14 L 118,70 L 84,56 Q 40,58 26,94 Z", BRONZE.base, 3)
    return [horn, rect(8, 82, 22, 14, BRONZE.dark, 4), ellipse(114, 42, 8, 28, BRONZE.dark), rect(46, 44, 6, 18, BRONZE.dark, 2),
            stroke("M 88,92 Q 100,100 96,116", CLOTH.base, 5), stroke("M 104,86 Q 120,98 114,120", CLOTH.base, 5)]


@icon("shoeing", "techs")
def shoeing():
    shoe = [stroke("M 34,22 Q 14,90 64,94 Q 114,90 94,22", IRON.base, 18)] + [circle(x, y, 3, SOOT.base) for x, y in ((28, 50), (32, 72), (100, 50), (96, 72))]
    hammer = place([rect(-4, -8, 8, 56, WOOD.base, 4), rect(-16, -20, 32, 14, STEEL.dark, 4)], dx=96, dy=82, turn=40, about=(0, 0))
    return [shoe, hammer]


@icon("bloodline", "techs")
def bloodline():
    head = [shape("M 14,128 L 18,84 Q 30,46 60,30 L 84,40 Q 68,60 64,128 Z", HORSE.base),
            ellipse(84, 62, 26, 15, HORSE.base, turn=48), poly([(52, 34), (56, 10), (68, 32)], HORSE.base, 3),
            stroke("M 50,28 Q 26,52 18,96", HAIR.base, 10), circle(76, 54, 3, INK), shape("M 78,44 L 84,50 L 88,72 L 80,58 Z", CLOTH.base)]
    rosette = [poly([(96, 92), (90, 126), (100, 116), (108, 126), (106, 92)], TEAM.base, 2), circle(100, 86, 16, GOLD.base), circle(100, 86, 9, GOLD.dark)]
    return [head, rosette]


@icon("thumb_ring", "techs")
def thumb_ring():
    def ring(color, width, top):
        half = "M 28,70 A 36,22 0 0 0 100,70" if not top else "M 28,70 A 36,22 0 0 1 100,70"
        return stroke(half, color, width)
    return [ring(GREEN.dark, 16, True), line([(4, 104), (120, 22)], WOOD.base, 6), poly([(126, 16), (108, 22), (118, 34)], STEEL.base, 2),
            poly([(10, 100), (0, 90), (18, 94)], TEAM.base, 2), poly([(14, 106), (4, 116), (22, 106)], TEAM.base, 2),
            ring(GREEN.base, 16, False), stroke("M 40,80 A 26,12 0 0 0 88,80", GOLD.base, 4)]


@icon("gunpowder_casting", "techs")
def gunpowder_casting():
    keg = [rect(20, 30, 66, 84, WOOD.base, 16), rect(20, 44, 66, 7, IRON.base), rect(20, 94, 66, 7, IRON.base),
           [rect(x, 32, 3, 80, WOOD.dark) for x in (36, 52, 68)], ellipse(53, 30, 30, 8, WOOD.dark)]
    fuse = [stroke("M 60,26 Q 70,6 88,14", SOOT.base, 4), circle(90, 12, 7, FIRE.base), circle(90, 12, 3.5, FIRE.light)]
    balls = [circle(98, 110, 13, SOOT.base), circle(118, 112, 10, SOOT.base), circle(108, 92, 10, SOOT.dark)]
    return [keg, fuse, balls]


@icon("matchlock", "techs")
def matchlock():
    return [shape("M 4,96 L 50,70 L 120,44 L 124,54 L 60,84 L 24,116 Q 6,116 4,96 Z", WOOD.base, 3), line([(56, 70), (124, 42)], IRON.base, 7),
            stroke("M 52,84 Q 44,98 56,104", IRON.dark, 4), stroke("M 66,74 Q 60,52 48,46", IRON.dark, 5),
            stroke("M 48,46 Q 30,40 26,24 Q 22,10 40,8", CLOTH.dark, 3), circle(48, 46, 5, FIRE.base), circle(48, 46, 2.5, FIRE.light)]


@icon("steel_casting", "techs")
def steel_casting():
    vessel = place([shape("M -26,-30 L 26,-30 L 30,20 Q 0,36 -30,20 Z", IRON.base, 4), rect(-34, -6, 68, 10, IRON.dark, 3),
                    ellipse(0, -30, 26, 8, FIRE.base)], dx=50, dy=58, turn=-40, about=(0, 0))
    sparks = [circle(x, y, r, FIRE.light) for x, y, r in ((30, 14, 4), (46, 8, 3), (18, 26, 3), (60, 16, 2.5))]
    return [rect(64, 100, 58, 20, STONE.dark, 4), rect(72, 104, 42, 9, FIRE.base, 4), shape("M 66,46 Q 86,70 90,102 L 82,102 Q 78,74 60,52 Z", FIRE.base),
            vessel, rect(40, 86, 12, 34, IRON.dark, 3), sparks]


@icon("siege_engineering", "techs")
def siege_engineering():
    sheet = [rect(6, 20, 98, 92, WATER.dark, 6), line([(20, 90), (90, 90)], CLOTH.base, 3), line([(30, 90), (70, 40)], CLOTH.base, 3),
             line([(46, 90), (58, 62), (70, 90)], CLOTH.base, 3), circle(32, 98, 6, "none"), stroke("M 26,98 A 6 6 0 1 0 38,98 A 6 6 0 1 0 26,98", CLOTH.base, 3),
             stroke("M 70,98 A 6 6 0 1 0 82,98 A 6 6 0 1 0 70,98", CLOTH.base, 3), circle(72, 36, 6, CLOTH.base)]
    dividers = [line([(96, 22), (80, 104)], STEEL.base, 6), line([(96, 22), (118, 100)], STEEL.base, 6), circle(96, 20, 8, GOLD.base)]
    return [sheet, dividers]


@icon("ballistics", "techs")
def ballistics():
    dots = [circle(10 + i * 12, 100 - 76 * math.sin(math.pi * (i * 12) / 110) * 0.9, 3.5, CLOTH.base) for i in range(8)]
    target = [circle(108, 92, 18, CLOTH.base), circle(108, 92, 12, RED.base), circle(108, 92, 5, CLOTH.base)]
    bolt = place([line([(-18, 0), (12, 0)], WOOD.base, 5), poly([(12, -6), (24, 0), (12, 6)], STEEL.base, 2), poly([(-18, 0), (-26, -7), (-22, 0), (-26, 7)], TEAM.base)],
                 dx=94, dy=66, turn=50, about=(0, 0))
    return [target, dots, bolt]


@icon("chemistry", "techs")
def chemistry():
    flask = shape("M 50,14 L 78,14 L 78,22 L 74,22 L 74,52 L 112,108 Q 116,120 104,120 L 24,120 Q 12,120 16,108 L 54,52 L 54,22 L 50,22 Z", CLOTH.base, 3)
    liquid = shape("M 38,80 L 90,80 L 108,108 Q 110,114 104,114 L 24,114 Q 18,114 20,108 Z", GREEN.base)
    bubbles = [circle(56, 96, 5, GREEN.dark), circle(74, 102, 4, GREEN.dark), circle(64, 66, 4, CLOTH.dark), circle(70, 44, 3, CLOTH.dark)]
    return [flask, liquid, bubbles, rect(50, 10, 28, 8, LEATHER.base, 3)]


# --- Defence ----------------------------------------------------------------------------------------------

@icon("watch_lantern", "techs")
def watch_lantern():
    return [stroke("M 46,22 Q 64,2 82,22", IRON.dark, 5), poly([(38, 32), (64, 18), (90, 32)], IRON.dark, 4),
            rect(36, 32, 56, 70, FIRE.light, 6), rect(50, 46, 28, 44, FIRE.base, 8),
            [line([(x, 32), (x, 102)], IRON.base, 5) for x in (38, 64, 90)], rect(30, 100, 68, 12, IRON.dark, 4), rect(40, 112, 48, 6, IRON.base, 3)]


@icon("architecture", "techs")
def architecture():
    column = [rect(18, 110, 60, 10, STONE.dark, 3), rect(28, 44, 40, 66, STONE.base, 3)] + [rect(x, 48, 3, 60, STONE.dark) for x in (38, 47, 56)] + \
             [rect(20, 34, 56, 12, STONE.dark, 4), ellipse(24, 40, 8, 8, STONE.base), ellipse(72, 40, 8, 8, STONE.base)]
    square = [poly([(64, 8), (124, 8), (124, 22), (78, 22), (78, 76), (64, 76)], GOLD.base, 3)]
    dividers = [line([(98, 30), (84, 116)], STEEL.base, 5), line([(98, 30), (118, 112)], STEEL.base, 5), circle(98, 28, 7, GOLD.dark)]
    return [column, square, dividers]


@icon("murder_holes", "techs")
def murder_holes():
    top = [rect(10, 12, 108, 22, STONE.base, 3)] + merlons(10, 12, 108, STONE.dark, 11, 7) + \
          [shape(f"M {x},34 L {x + 18},34 L {x + 14},46 L {x + 4},46 Z", STONE.dark) for x in (16, 55, 94)]
    rocks = [poly([(x - 8, y), (x - 2, y - 8), (x + 8, y - 4), (x + 6, y + 6), (x - 4, y + 7)], STONE.base, 3) for x, y in ((25, 62), (64, 78), (103, 64), (40, 100), (88, 104))]
    return [top, rect(14, 34, 100, 6, STONE.dark), rocks, [line([(x, y - 18), (x, y - 10)], CLOTH.base, 3) for x, y in ((25, 62), (64, 78), (103, 64))]]


@icon("hot_oil", "techs")
def hot_oil():
    pot = place([shape("M -36,-26 L 36,-26 Q 38,24 0,28 Q -38,24 -36,-26 Z", IRON.base, 4), rect(-40, -30, 80, 10, IRON.dark, 4),
                 ellipse(0, -30, 34, 7, GOLD.dark)], dx=56, dy=44, turn=-28, about=(0, 0))
    pour = shape("M 82,52 Q 96,70 92,120 L 104,120 Q 108,70 92,46 Z", GOLD.base)
    return [line([(4, 10), (110, 10)], TIMBER.base, 6), line([(30, 10), (40, 20)], IRON.dark, 3), pot, pour,
            [circle(x, y, 4, SMOKE.base) for x, y in ((80, 22), (90, 14), (100, 26))], rect(70, 116, 54, 8, STONE.dark, 3)]


@icon("theodosian_walls", "techs")
def theodosian_walls():
    inner = [rect(4, 30, 120, 50, STONE.dark, 2), rect(4, 26, 120, 6, STONE.dark, 2)] + merlons(4, 26, 120, STONE.dark, 8, 8) + \
            [rect(x, 14, 22, 66, STONE.dark, 2) for x in (14, 92)] + [merlons(x, 14, 22, STONE.dark, 7, 4) for x in (14, 92)]
    outer = stones(4, 72, 120, 46, STONE, 3) + [rect(2, 68, 124, 6, STONE.base, 2)] + merlons(2, 68, 124, STONE.base, 9, 7) + \
            [rect(4, 86, 120, 4, RED.base), rect(4, 104, 120, 4, RED.base)]
    return [inner, outer]


# --- Faith, banners, the state ----------------------------------------------------------------------------------

@icon("holy_banner", "techs")
def holy_banner():
    rays = [line([(64, 62), (64 + 26 * math.cos(a), 62 + 26 * math.sin(a))], GOLD.base, 4) for a in [i * math.pi / 6 for i in range(12)]]
    return [line([(64, 124), (64, 10)], WOOD.base, 7), line([(24, 22), (104, 22)], WOOD.base, 6), circle(64, 8, 6, GOLD.base),
            shape("M 28,22 L 100,22 L 100,100 L 82,88 L 64,104 L 46,88 L 28,100 Z", TEAM.base, 3), rays, circle(64, 62, 12, GOLD.base)]


@icon("healing_mastery", "techs")
def healing_mastery():
    mortar = [shape("M 18,64 L 110,64 Q 106,116 64,118 Q 22,116 18,64 Z", STONE.base, 4), rect(12, 58, 104, 10, STONE.dark, 4)]
    leaves = [ellipse(44, 46, 16, 8, GREEN.base, -40), ellipse(30, 36, 14, 7, FOREST.base, -70), line([(40, 58), (24, 22)], GREEN.dark, 3)]
    pestle = place([rect(-7, -46, 14, 70, WOOD.base, 7), ellipse(0, 26, 11, 9, WOOD.dark)], dx=84, dy=40, turn=30, about=(0, 0))
    return [leaves, pestle, mortar]


@icon("divan", "techs")
def divan():
    return [rect(6, 72, 116, 34, RED.dark, 8), rect(10, 60, 108, 22, RED.base, 8), rect(14, 100, 10, 18, WOOD.dark, 3), rect(104, 100, 10, 18, WOOD.dark, 3),
            rect(14, 30, 34, 36, TEAM.base, 10), rect(48, 26, 34, 40, GOLD.base, 10), rect(82, 30, 34, 36, TEAM.base, 10),
            [rect(x, 82, 108, 4, GOLD.base) for x in (10,)]]


@icon("tumen", "techs")
def tumen():
    tails = [shape(f"M {x - 6},40 Q {x - 12},80 {x - 4},{112 + (i % 3) * 4} L {x + 4},{110 + (i % 3) * 4} Q {x},80 {x + 6},40 Z", CLOTH.base if i % 2 else HAIR.base)
             for i, x in enumerate(range(32, 100, 9))]
    return [line([(64, 128), (64, 18)], TIMBER.base, 6), tails, rect(26, 34, 76, 10, GOLD.dark, 4), circle(64, 30, 9, GOLD.base),
            poly([(64, 0), (72, 22), (56, 22)], STEEL.base, 2)]


@icon("statute_of_archery", "techs")
def statute_of_archery():
    scroll = [rect(14, 26, 74, 84, PLASTER.base, 4), ellipse(51, 26, 40, 8, PLASTER.dark), ellipse(51, 110, 40, 8, PLASTER.dark),
              [line([(26, y), (76, y)], STONE.dark, 3) for y in (44, 56, 68, 80)], circle(70, 96, 9, RED.base)]
    return [scroll, bow(100, 6, 122, bend=12), line([(56, 120), (118, 8)], WOOD.dark, 4), poly([(120, 2), (122, 18), (110, 12)], STEEL.base, 2)]


@icon("magna_carta", "techs")
def magna_carta():
    return [rect(18, 12, 92, 96, PLASTER.base, 4), ellipse(64, 12, 50, 9, PLASTER.dark), ellipse(64, 108, 50, 9, PLASTER.dark),
            [line([(30, y), (98, y)], STONE.dark, 3) for y in (30, 42, 54, 66)], line([(30, 78), (70, 78)], STONE.dark, 3),
            poly([(72, 98), (66, 126), (76, 118), (84, 126), (82, 98)], TEAM.base, 2), circle(78, 94, 13, RED.base), circle(78, 94, 6, RED.dark)]


# --- Trade and transport ---------------------------------------------------------------------------------------

def coin(x, y, r=12):
    return [circle(x, y + 2, r, GOLD.dark), circle(x, y, r, GOLD.base), circle(x, y, r * 0.5, GOLD.dark)]


@icon("trade_routes", "techs")
def trade_routes():
    road = stroke("M 8,120 Q 40,96 30,70 Q 20,44 70,40 Q 104,38 96,18", SOIL.base, 12)
    dash = stroke("M 8,120 Q 40,96 30,70 Q 20,44 70,40 Q 104,38 96,18", THATCH.base, 3)
    return [rect(0, 0, 128, 128, GRASS.dark, 10), road, dash, coin(96, 18, 13), coin(98, 98, 16), [circle(x, y, 7, FOREST.base) for x, y in ((60, 92), (66, 70), (20, 30))]]


@icon("tax_ledger", "techs")
def tax_ledger():
    return [rect(10, 22, 82, 96, TEAM.dark, 6), rect(18, 18, 76, 94, PLASTER.base, 4), [line([(28, y), (82, y)], STONE.dark, 3) for y in (34, 50, 66, 82)],
            [line([(60, y - 6), (60, y + 4)], STONE.dark, 2) for y in (36, 52, 68, 84)], coin(98, 98, 15), coin(108, 76, 12)]


@icon("banking", "techs")
def banking():
    def stack(x, n):
        return [[ellipse(x, 116 - i * 8 + 3, 18, 7, GOLD.dark), ellipse(x, 116 - i * 8, 18, 7, GOLD.base)] for i in range(n)]
    note = [rect(14, 14, 72, 46, PLASTER.base, 4), [line([(24, y), (60, y)], STONE.dark, 3) for y in (28, 38, 48)], circle(72, 44, 8, RED.base)]
    return [note, stack(34, 5), stack(74, 7), stack(108, 4)]


@icon("axle_grease", "techs")
def axle_grease():
    pot = [rect(78, 70, 40, 46, SOOT.base, 6), ellipse(98, 70, 20, 6, SOOT.dark), rect(90, 40, 6, 32, WOOD.base, 3),
           shape("M 82,72 Q 98,62 114,72 Q 108,84 98,80 Q 88,84 82,72 Z", "#3a3328")]
    return [wheel(46, 64, 40, spokes=8), pot, shape("M 46,74 Q 54,90 46,96 Q 38,90 46,74 Z", "#3a3328")]


@icon("big_granary", "techs")
def big_granary():
    def sack(x, y, fill):
        return [shape(f"M {x - 18},{y - 22} Q {x - 30},{y} {x - 24},{y + 22} Q {x},{y + 30} {x + 24},{y + 22} Q {x + 30},{y} {x + 18},{y - 22} Z", fill.base),
                shape(f"M {x - 12},{y - 22} L {x + 12},{y - 22} L {x + 8},{y - 34} L {x - 8},{y - 34} Z", fill.dark), rect(x - 12, y - 27, 24, 6, LEATHER.base, 3)]
    sacks = [sack(62, 62, CLOTH), sack(32, 96, CLOTH), sack(92, 96, CLOTH)]
    wheat = [line([(x, 60), (x + 4, 28)], GOLD.dark, 3) for x in (94, 104, 114)] + [ellipse(x + 4, 24, 4, 8, GOLD.base) for x in (94, 104, 114)]
    return [wheat, sacks, arrow([(20, 58), (20, 8)], GOLD.base, 9, 14)]


@icon("post_relays", "techs")
def post_relays():
    return [stroke("M 106,30 Q 120,64 92,80 Q 60,96 40,70 Q 30,52 50,44 Q 70,40 74,58", GOLD.base, 9),
            shape("M 102,30 L 124,6 L 128,44 Z", GOLD.dark, 3), rect(60, 52, 18, 10, GOLD.dark, 4),
            stroke("M 10,92 Q 4,104 10,116", CLOTH.base, 4), stroke("M 22,86 Q 14,104 22,122", CLOTH.base, 4)]


@icon("switch", "techs")
def switch():
    return [shape("M 0,128 L 0,0 L 128,0 L 128,128 Z", SOIL.dark),
            [rect(18, y, 44, 6, TIMBER.base, 2) for y in range(10, 128, 16)],
            line([(28, 0), (28, 128)], IRON.base, 6), line([(52, 0), (52, 128)], IRON.base, 6),
            stroke("M 52,128 Q 52,70 104,0", IRON.base, 6), stroke("M 28,104 Q 30,60 80,0", IRON.base, 6),
            rect(20, 108, 16, 10, RED.base, 3)]


@icon("iron_rail", "techs")
def iron_rail():
    return rails(rail=IRON)


# --- At sea -----------------------------------------------------------------------------------------------------

@icon("fishing_net", "techs")
def fishing_net():
    net = [stroke("M 8,16 Q 64,4 120,16 L 104,108 Q 64,124 24,108 Z", CLOTH.dark, 4)] + \
          [line([(14 + i * 16, 12), (30 + i * 10, 112)], CLOTH.dark, 2.5) for i in range(7)] + [stroke(f"M 14,{y} Q 64,{y + 8} 114,{y}", CLOTH.dark, 2.5) for y in (36, 60, 84)]
    fish = [place([ellipse(0, 0, 20, 10, WATER.base), poly([(-18, 0), (-30, -10), (-30, 10)], WATER.dark), circle(10, -2, 2.5, INK)],
                  dx=x, dy=y, turn=t, about=(0, 0)) for x, y, t in ((50, 64, -10), (82, 86, 15), (60, 98, 0))]
    return [fish, net, [circle(x, 14, 5, WOOD.base) for x in (14, 46, 82, 114)]]


@icon("compass", "techs")
def compass():
    return [circle(64, 64, 56, WOOD.dark), circle(64, 64, 48, CLOTH.base), [circle(64 + 40 * math.cos(a), 64 + 40 * math.sin(a), 3, STONE.dark) for a in [i * math.pi / 4 for i in range(8)]],
            poly([(64, 16), (74, 64), (64, 112), (54, 64)], STONE.dark, 2), poly([(64, 16), (74, 64), (54, 64)], RED.base, 2),
            poly([(16, 64), (64, 56), (112, 64), (64, 72)], STONE.base, 2), circle(64, 64, 7, GOLD.base)]


@icon("merchant_fleet", "techs")
def merchant_fleet():
    back = place([square_sail(64, 16, 40, 38, CLOTH), hull(16, 112, 82, 102)], dx=-20, dy=-22, scale=0.7, about=(64, 64))
    return [back, square_sail(72, 30, 40, 38, CLOTH, coin(72, 50, 9)), hull(18, 124, 92, 112, bow_rise=16), water(116)]


@icon("caulking", "techs")
def caulking():
    planks = [rect(4, y, 120, 16, WOOD.base if i % 2 else WOOD.dark, 2) for i, y in enumerate((78, 96, 114))]
    bucket = [shape("M 16,30 L 56,30 L 52,74 L 20,74 Z", TIMBER.base, 3), ellipse(36, 30, 20, 6, "#3a3328"), stroke("M 16,30 Q 36,4 56,30", IRON.dark, 3)]
    mallet = place([rect(-4, -6, 8, 50, WOOD.base, 4), rect(-18, -22, 36, 18, WOOD.dark, 5)], dx=94, dy=44, turn=30, about=(0, 0))
    return [planks, line([(4, 95), (124, 95)], "#3a3328", 3), line([(4, 113), (124, 113)], "#3a3328", 3), bucket, mallet]


@icon("long_oars", "techs")
def long_oars():
    def oar(t):
        return place([rect(-4, -60, 8, 92, WOOD.base, 4), shape("M -12,30 L 12,30 L 10,62 Q 0,70 -10,62 Z", WOOD.dark, 3)], dx=64, dy=58, turn=t, about=(0, 0))
    return [water(108), oar(-34), oar(34)]


@icon("naval_gunnery", "techs")
def naval_gunnery():
    return [rect(0, 104, 128, 24, WOOD.dark, 2), [rect(x, 104, 2.5, 24, TIMBER.dark) for x in (30, 70, 110)],
            rect(14, 72, 70, 22, TIMBER.base, 4), place([rect(18, 46, 96, 20, IRON.base, 9), rect(104, 42, 12, 28, IRON.dark, 4), circle(18, 56, 9, IRON.dark)], turn=-6, about=(64, 56)),
            circle(30, 98, 10, TIMBER.dark), circle(70, 98, 10, TIMBER.dark), circle(106, 94, 9, SOOT.base), circle(118, 98, 7, SOOT.base)]


@icon("steam_ship", "techs")
def steam_ship():
    paddles = [place([rect(-5, -40, 10, 80, TIMBER.base, 3)], dx=64, dy=70, turn=t, about=(0, 0)) for t in (0, 45, 90, 135)]
    return [circle(64, 70, 44, RED.dark), circle(64, 70, 34, "#232a36"), paddles, circle(64, 70, 12, RED.base), circle(64, 70, 5, SOOT.base),
            water(108), [circle(x, y, r, SMOKE.base) for x, y, r in ((106, 18, 10), (118, 8, 7))]]


# --- Industry ----------------------------------------------------------------------------------------------------

@icon("steam_engine", "techs")
def steam_engine():
    return [rect(8, 96, 112, 18, IRON.dark, 4), rect(12, 54, 38, 42, IRON.base, 6), rect(8, 64, 46, 6, IRON.dark, 2),
            line([(50, 74), (82, 60)], STEEL.dark, 7), wheel(88, 56, 32, rim=IRON, face=IRON, spokes=5),
            [circle(x, y, r, SMOKE.base) for x, y, r in ((26, 34, 10), (16, 20, 7), (36, 16, 6))], rect(24, 40, 10, 16, IRON.dark, 2)]


@icon("mass_production", "techs")
def mass_production():
    teeth = 8
    pts = []
    for i in range(teeth * 4):
        a = 2 * math.pi * i / (teeth * 4)
        r = 30 if (i % 4) in (1, 2) else 23
        pts.append((64 + r * math.cos(a), 36 + r * math.sin(a)))
    belt = [rect(4, 90, 120, 14, SOOT.base, 7)] + [circle(x, 97, 5, IRON.base) for x in (14, 39, 64, 89, 114)]
    crates = [[rect(x, 62, 26, 26, WOOD.base, 3), line([(x + 3, 65), (x + 23, 85)], WOOD.dark, 3)] for x in (8, 51, 94)]
    return [poly(pts, IRON.base, 3), circle(64, 36, 10, IRON.dark), belt, crates]


@icon("telegraph_network", "techs")
def telegraph_network():
    def pole(x, y, h):
        return [line([(x, y), (x, y - h)], WOOD.base, 6), line([(x - 12, y - h + 6), (x + 12, y - h + 6)], WOOD.dark, 5),
                circle(x - 10, y - h + 2, 3, CLOTH.base), circle(x + 10, y - h + 2, 3, CLOTH.base)]
    return [pole(18, 124, 90), pole(64, 118, 72), pole(110, 112, 56),
            stroke("M 8,38 Q 40,60 54,50 Q 84,66 100,60 Q 112,64 120,62", IRON.dark, 2.5),
            stroke("M 28,38 Q 52,58 74,50 Q 96,62 120,58", IRON.dark, 2.5),
            poly([(78, 8), (62, 34), (74, 34), (64, 56), (90, 24), (76, 24), (86, 8)], GOLD.base, 2)]


# --- A unit's or a building's own icon, badged ------------------------------------------------------------------

for _tech, _unit in (("spearman_line", "spearman"), ("pikeman_line", "pikeman"), ("halberdier_line", "halberdier"),
                     ("long_swordsman_line", "long_swordsman"), ("guard_line", "guard"), ("crossbowman_line", "crossbowman"),
                     ("heavy_crossbowman_line", "heavy_crossbowman"), ("cavalry_company_line", "cavalry_company"),
                     ("elite_light_cavalry_line", "elite_light_cavalry"), ("armoured_cavalry_line", "armoured_cavalry"),
                     ("firearm_reform", "rifleman")):
    line_upgrade(_tech, _unit)

for _tech, _subject in (("devshirme", "janissary"), ("imperial_gunners", "shahi_cannon"), ("fortified_bastions", "castle")):
    improves(_tech, _subject)

for _tech in ("iron_casting", "fletching", "scale_armor", "horse_armor", "leather_vest"):
    tiers(_tech)
