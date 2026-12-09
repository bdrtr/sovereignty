"""What rolls and what floats: siege engines, carts and wagons, the locomotive, and the ships —
each side on, facing right."""

import math

from kit import (BRONZE, CLOTH, FIRE, FUR, GOLD, INK, IRON, LEATHER, RED, SMOKE, SOOT,
                 STONE, TEAM, THATCH, TIMBER, WATER, WOOD, circle, ellipse, line, place, poly,
                 rect, shape, stroke)
from people import horse
from registry import icon


def wheel(cx, cy, r, rim=TIMBER, face=WOOD, spokes=6):
    parts = [circle(cx, cy, r, rim.base), circle(cx, cy, r - 4.5, face.base)]
    for i in range(spokes):
        a = math.pi * i / spokes
        dx, dy = math.cos(a) * (r - 4), math.sin(a) * (r - 4)
        parts.append(line([(cx - dx, cy - dy), (cx + dx, cy + dy)], rim.base, 3))
    parts.append(circle(cx, cy, max(3.5, r * 0.22), rim.dark))
    return parts


def water(y=110):
    return shape(f"M 0,{y} Q 16,{y - 6} 32,{y} T 64,{y} T 96,{y} T 128,{y} L 128,128 L 0,128 Z", WATER.base)


def hull(x0, x1, deck, keel, wood=WOOD, stern_rise=10, bow_rise=14):
    """A hull from x0 (stern) to x1 (bow), its deck at `deck` and its bottom at `keel`."""
    return [shape(f"M {x0},{deck - stern_rise} L {x0 + 10},{deck - stern_rise} L {x0 + 12},{deck} L {x1 - 14},{deck} "
                  f"L {x1},{deck - bow_rise} Q {x1 - 8},{keel} {x1 - 30},{keel} L {x0 + 18},{keel} Q {x0 + 4},{keel} {x0},{deck - stern_rise} Z", wood.base, 2),
            rect(x0 + 12, deck + 3, x1 - x0 - 30, 5, wood.dark, 2)]


def square_sail(x, top, w, h, cloth=CLOTH, emblem=None):
    parts = [line([(x, top + h + 30), (x, top - 10)], TIMBER.base, 5), rect(x - w / 2 - 4, top - 2, w + 8, 5, TIMBER.base, 2),
             shape(f"M {x - w / 2},{top} L {x + w / 2},{top} Q {x + w / 2 + 6},{top + h / 2} {x + w / 2},{top + h} "
                   f"L {x - w / 2},{top + h} Q {x - w / 2 + 6},{top + h / 2} {x - w / 2},{top} Z", cloth.base)]
    if emblem:
        parts.append(emblem)
    return parts


def lateen(x, top, foot, reach, cloth=CLOTH):
    return [line([(x, foot + 12), (x, top + 14)], TIMBER.base, 5),
            line([(x - reach * 0.5, foot - 4), (x + reach * 0.4, top)], TIMBER.base, 4),
            poly([(x + reach * 0.38, top + 2), (x + 2, foot), (x - reach * 0.48, foot - 6)], cloth.base, 3)]


def pennon(x, y, cloth=TEAM, fly=18):
    return [line([(x, y + 16), (x, y)], TIMBER.base, 3), poly([(x, y), (x + fly, y + 4), (x, y + 9)], cloth.base, 2)]


# --- Siege ----------------------------------------------------------------------------------------

@icon("ram", "siege")
def ram():
    return [rect(20, 62, 84, 30, WOOD.base, 3), poly([(12, 66), (62, 30), (114, 66)], LEATHER.base, 4),
            line([(30, 52), (94, 52)], LEATHER.dark, 3), line([(4, 82), (110, 82)], TIMBER.base, 13),
            shape("M 108,72 L 124,76 Q 128,82 124,88 L 108,92 Z", IRON.base, 2),
            wheel(38, 102, 15), wheel(88, 102, 15)]


@icon("mangonel", "siege")
def mangonel():
    return [rect(10, 88, 104, 10, TIMBER.base, 3), poly([(46, 90), (62, 56), (78, 90)], TIMBER.base, 4),
            line([(86, 88), (26, 26)], WOOD.base, 8), shape("M 12,22 Q 20,42 38,30 L 30,18 Z", LEATHER.base, 2),
            circle(22, 22, 9, STONE.base), line([(92, 88), (100, 70)], TIMBER.dark, 5), rect(94, 60, 14, 14, STONE.dark, 3),
            circle(62, 58, 5, IRON.base), wheel(28, 106, 15), wheel(96, 106, 15)]


@icon("cannon", "siege")
def cannon():
    barrel = place([rect(16, 54, 92, 22, BRONZE.base, 10), rect(96, 50, 14, 30, BRONZE.base, 5),
                    rect(28, 52, 8, 26, BRONZE.dark, 3), rect(60, 53, 6, 24, BRONZE.dark, 3), circle(16, 65, 9, BRONZE.base)],
                   turn=-14, about=(64, 66))
    return [poly([(18, 104), (70, 76), (94, 82), (48, 116)], TIMBER.base, 4), barrel, wheel(60, 94, 22),
            circle(102, 114, 7, SOOT.base), circle(116, 114, 7, SOOT.base), circle(109, 102, 7, SOOT.base)]


@icon("field_gun", "siege")
def field_gun():
    barrel = place([rect(24, 58, 90, 12, IRON.base, 6), rect(104, 55, 12, 18, IRON.dark, 4), rect(24, 56, 16, 16, IRON.dark, 6)],
                   turn=-10, about=(64, 64))
    return [line([(60, 84), (8, 116)], TIMBER.base, 9), rect(2, 112, 16, 8, TIMBER.dark, 3), barrel,
            rect(50, 66, 26, 16, TIMBER.dark, 3), wheel(62, 90, 28, spokes=7)]


@icon("shahi_cannon", "siege")
def shahi_cannon():
    barrel = place([rect(4, 46, 116, 34, GOLD.base, 14), rect(106, 40, 16, 46, GOLD.base, 7),
                    rect(22, 44, 8, 38, GOLD.dark, 3), rect(50, 45, 6, 36, GOLD.dark, 3), rect(78, 45, 6, 36, GOLD.dark, 3),
                    circle(8, 63, 12, GOLD.dark), circle(114, 63, 7, SOOT.base)], turn=-8, about=(64, 64))
    return [rect(8, 92, 112, 14, TIMBER.base, 5), barrel, wheel(26, 108, 13), wheel(102, 108, 13)]


@icon("greek_fire_siphon", "siege")
def greek_fire_siphon():
    flame = shape("M 92,50 Q 112,30 126,40 Q 116,46 126,54 Q 112,52 118,64 Q 104,56 92,62 Z", FIRE.base, 2)
    core = shape("M 94,52 Q 108,42 118,46 Q 110,52 116,58 Q 104,56 94,60 Z", FIRE.light)
    return [rect(10, 86, 70, 14, TIMBER.base, 4), rect(20, 54, 22, 34, BRONZE.dark, 6), ellipse(31, 54, 11, 5, BRONZE.base),
            place([rect(30, 52, 66, 12, BRONZE.base, 6), rect(88, 48, 10, 20, BRONZE.dark, 4)], turn=-6, about=(40, 58)),
            line([(26, 54), (8, 32)], TIMBER.base, 5), circle(8, 32, 4, TIMBER.dark), flame, core,
            wheel(28, 104, 14), wheel(68, 104, 14)]


# --- Carts and wagons ------------------------------------------------------------------------------

def ox(dx=0, dy=0, s=1.0):
    coat = FUR
    parts = [line([(72, 94), (72, 120)], coat.dark, 9), line([(104, 94), (106, 120)], coat.dark, 9),
             shape("M 64,72 Q 66,60 84,62 Q 100,58 108,66 L 110,98 Q 88,104 66,98 Z", coat.base, 4),
             shape("M 104,66 L 120,72 L 126,92 Q 120,98 112,94 L 102,84 Z", coat.base, 3),
             shape("M 106,70 Q 98,60 100,52 Q 104,62 112,66 Z", CLOTH.base), shape("M 116,70 Q 124,62 124,54 Q 126,66 120,74 Z", CLOTH.base),
             circle(116, 80, 2.2, INK), rect(118, 88, 8, 6, coat.dark, 3), line([(80, 96), (80, 122)], coat.base, 10),
             line([(98, 96), (98, 122)], coat.base, 10), stroke("M 66,74 Q 58,88 62,102", coat.dark, 4)]
    return place(parts, dx=dx, dy=dy, scale=s, about=(64, 64)) if (dx or dy or s != 1.0) else parts


def sacks(x, y):
    return [ellipse(x, y, 11, 9, CLOTH.base), ellipse(x + 18, y + 1, 11, 9, CLOTH.dark), ellipse(x + 9, y - 10, 10, 8, CLOTH.base)]


@icon("ox_cart", "vehicles")
def ox_cart():
    return [line([(50, 86), (106, 76)], TIMBER.base, 5), sacks(16, 56), rect(4, 62, 54, 26, WOOD.base, 3),
            rect(4, 62, 54, 6, WOOD.dark, 2), ox(), wheel(30, 96, 17)]


@icon("horse_wagon", "vehicles")
def horse_wagon():
    nag = place(horse(), dx=36, dy=12, scale=0.62, about=(64, 64))
    rails = [rect(0, 116, 128, 5, IRON.base, 2)] + [rect(x, 120, 8, 6, TIMBER.base, 1) for x in range(4, 128, 18)]
    return [rails, line([(50, 92), (68, 84)], TIMBER.base, 4), rect(4, 66, 52, 32, WOOD.base, 3),
            shape("M 6,68 Q 30,48 54,68 Z", SOOT.base), rect(4, 66, 52, 6, WOOD.dark, 2), nag,
            circle(16, 106, 9, IRON.dark), circle(16, 106, 4, IRON.base), circle(44, 106, 9, IRON.dark), circle(44, 106, 4, IRON.base)]


@icon("ger_cart", "vehicles")
def ger_cart():
    return [line([(96, 98), (124, 106)], TIMBER.base, 6), rect(8, 82, 96, 14, TIMBER.base, 4),
            shape("M 16,84 L 16,56 Q 56,22 96,56 L 96,84 Z", CLOTH.base), rect(16, 62, 80, 8, TEAM.base),
            shape("M 30,40 Q 56,26 82,40 Q 56,34 30,40 Z", CLOTH.dark), rect(48, 68, 16, 16, RED.base, 2),
            wheel(30, 102, 17), wheel(82, 102, 17)]


@icon("caravan", "vehicles")
def caravan():
    coat = THATCH
    camel = [line([(40, 92), (36, 122)], coat.dark, 7), line([(80, 92), (84, 122)], coat.dark, 7),
             shape("M 24,92 Q 20,70 36,64 Q 48,40 62,62 Q 74,48 86,66 L 90,92 Z", coat.base, 3),
             shape("M 84,72 Q 98,72 100,52 Q 100,34 110,34 L 120,40 L 118,48 L 110,46 Q 108,62 104,74 Q 98,88 86,88 Z", coat.base, 3),
             circle(112, 38, 2, INK), line([(30, 92), (28, 122)], coat.base, 8), line([(74, 92), (74, 122)], coat.base, 8),
             stroke("M 22,78 Q 14,86 16,98", coat.dark, 4)]
    packs = [rect(30, 66, 22, 22, RED.base, 4), rect(54, 70, 20, 20, TEAM.base, 4), rect(40, 58, 22, 10, GOLD.base, 4)]
    return [camel, packs]


@icon("steam_locomotive", "vehicles")
def steam_locomotive():
    smoke = [circle(96, 16, 10, SMOKE.base), circle(110, 12, 8, SMOKE.dark), circle(84, 24, 7, SMOKE.base)]
    rails = [rect(0, 118, 128, 5, IRON.base, 2)]
    return [smoke, rails, rect(4, 44, 36, 50, TEAM.dark, 4), rect(8, 50, 26, 18, WATER.dark, 3), rect(0, 40, 44, 8, SOOT.base, 3),
            rect(36, 60, 80, 34, TEAM.base, 14), rect(56, 58, 6, 38, GOLD.base, 2), rect(84, 58, 6, 38, GOLD.base, 2),
            rect(88, 28, 14, 34, SOOT.base, 3), rect(84, 24, 22, 8, SOOT.dark, 3), circle(68, 56, 7, GOLD.base),
            poly([(114, 98), (126, 112), (108, 112)], RED.dark, 2), rect(30, 92, 86, 8, SOOT.base, 3),
            wheel(24, 104, 14, rim=SOOT, face=RED), wheel(58, 104, 14, rim=SOOT, face=RED), wheel(92, 104, 14, rim=SOOT, face=RED)]


# --- Ships -------------------------------------------------------------------------------------------

@icon("fishing_boat", "ships")
def fishing_boat():
    net = [stroke("M 96,64 Q 112,76 108,104", TIMBER.dark, 2), line([(100, 72), (116, 88)], CLOTH.dark, 2),
           line([(104, 80), (110, 100)], CLOTH.dark, 2)]
    fish = [ellipse(110, 96, 9, 5, WATER.light), poly([(100, 96), (94, 91), (94, 101)], WATER.dark)]
    return [lateen(54, 20, 84, 70), net, hull(14, 100, 90, 108, stern_rise=6, bow_rise=10), water(112), fish]


@icon("transport", "ships")
def transport():
    crates = [rect(26, 68, 16, 16, WOOD.dark, 2), rect(44, 72, 14, 12, WOOD.base, 2)]
    return [square_sail(70, 18, 44, 40, TEAM), crates, hull(10, 118, 84, 106), water(110)]


@icon("trade_ship", "ships")
def trade_ship():
    coin = [circle(68, 42, 10, GOLD.base), circle(68, 42, 5, GOLD.dark)]
    barrels = [rect(20, 66, 14, 18, WOOD.base, 5), rect(36, 66, 14, 18, WOOD.base, 5), rect(20, 72, 30, 3, TIMBER.dark)]
    return [square_sail(68, 16, 48, 44, CLOTH, coin), pennon(68, 0), barrels, hull(8, 120, 84, 106, bow_rise=18), water(110)]


@icon("galley", "ships")
def galley():
    oars = [line([(x, 82), (x - 12, 118)], TIMBER.base, 4) for x in range(28, 104, 14)]
    return [lateen(60, 16, 72, 84, TEAM), oars, hull(4, 124, 78, 96, stern_rise=14, bow_rise=8), water(114)]


@icon("fire_ship", "ships")
def fire_ship():
    flames = [shape("M 28,80 Q 18,52 36,40 Q 34,58 48,56 Q 44,34 62,22 Q 62,46 76,46 Q 76,30 90,30 Q 84,52 100,62 Q 104,72 96,80 Z", FIRE.base, 2),
              shape("M 40,80 Q 36,64 46,58 Q 50,70 60,66 Q 58,50 70,44 Q 72,60 84,62 Q 90,72 84,80 Z", FIRE.light)]
    return [line([(62, 84), (62, 30)], TIMBER.base, 5), flames, hull(12, 116, 82, 104), water(110)]


@icon("siege_ship", "ships")
def siege_ship():
    gun = place([rect(60, 50, 50, 14, IRON.base, 7), rect(100, 47, 10, 20, IRON.dark, 4)], turn=-12, about=(70, 58))
    ports = [rect(x, 90, 9, 8, SOOT.base, 2) for x in (28, 48, 68, 88)]
    return [square_sail(36, 14, 34, 38, CLOTH), rect(48, 62, 34, 20, TIMBER.dark, 3), gun,
            hull(6, 122, 82, 108, bow_rise=10), ports, water(112)]


@icon("galleon", "ships")
def galleon():
    ports = [rect(x, 92, 8, 7, SOOT.base, 2) for x in (30, 46, 62, 78, 94)]
    return [square_sail(32, 30, 26, 30, CLOTH), square_sail(64, 12, 34, 44, CLOTH), square_sail(96, 26, 26, 30, CLOTH),
            pennon(64, -6, TEAM, 20), pennon(32, 14, TEAM, 14), hull(4, 124, 84, 108, stern_rise=18, bow_rise=12),
            rect(10, 70, 24, 10, WOOD.dark, 2), ports, water(112)]


@icon("steam_frigate", "ships")
def steam_frigate():
    smoke = [circle(70, 12, 10, SMOKE.base), circle(84, 8, 8, SMOKE.dark), circle(56, 18, 7, SMOKE.base)]
    ports = [rect(x, 94, 8, 7, GOLD.base, 2) for x in (22, 38, 86, 102)]
    return [smoke, line([(28, 84), (28, 20)], TIMBER.base, 4), line([(104, 84), (104, 26)], TIMBER.base, 4),
            rect(16, 34, 24, 4, TIMBER.base, 2), rect(92, 38, 24, 4, TIMBER.base, 2),
            rect(60, 26, 18, 54, SOOT.base, 3), rect(58, 34, 22, 6, RED.base, 2),
            hull(4, 124, 84, 108, wood=IRON, stern_rise=8, bow_rise=10), ports,
            circle(64, 92, 18, SOOT.dark), circle(64, 92, 13, RED.base), circle(64, 92, 4, SOOT.dark), water(112)]
