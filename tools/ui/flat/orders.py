"""The resources, the orders of the command grid, the work a right click would start, and the
ages' emblems."""

import math

from kit import (CLOTH, FIRE, GOLD, GRASS, GREEN, INK, IRON, LEATHER, PLASTER, RED, ROOF, SKIN, SOIL,
                 STEEL, STONE, TEAM, THATCH, TIMBER, WOOD, circle, ellipse, line, place, poly,
                 rect, shape, stroke)
from buildings import axe, gold_rock, pickaxe
from people import bow, kite_shield, spear, sword
from registry import icon
from things import ox, wheel


def arrow(points, color, width=9, head=14):
    """A thick arrow along `points`, its head at the last."""
    (ax, ay), (bx, by) = points[-2], points[-1]
    dx, dy = bx - ax, by - ay
    n = math.hypot(dx, dy)
    ux, uy = dx / n, dy / n
    base = (bx - ux * head, by - uy * head)
    body = points[:-1] + [base]
    return [line(body, color, width),
            poly([(bx + ux * 2, by + uy * 2), (base[0] + uy * head * 0.8, base[1] - ux * head * 0.8),
                  (base[0] - uy * head * 0.8, base[1] + ux * head * 0.8)], color, 3)]


# --- Resources -------------------------------------------------------------------------------------

@icon("food", "resources")
def food():
    loaf = [ellipse(54, 78, 42, 26, THATCH.dark), ellipse(54, 72, 40, 22, THATCH.base)] + \
           [stroke(f"M {x - 6},{60} Q {x},{72} {x + 4},{84}", THATCH.dark, 4) for x in (36, 52, 68)]
    apple = [circle(92, 92, 22, RED.base), circle(84, 86, 6, RED.light),
             line([(92, 72), (94, 62)], TIMBER.base, 4), shape("M 94,66 Q 106,54 116,62 Q 106,72 94,66 Z", GREEN.base)]
    return [loaf, apple]


@icon("wood", "resources")
def wood():
    def log(y, x0, x1):
        return [rect(x0, y - 15, x1 - x0, 30, WOOD.base, 6), ellipse(x0, y, 10, 15, WOOD.dark), ellipse(x0, y, 6, 10, THATCH.base),
                circle(x0, y, 2.5, WOOD.dark)]
    return [log(48, 34, 112), log(96, 18, 96), log(98, 56, 124)]


@icon("gold", "resources")
def gold():
    def coin(x, y):
        return [ellipse(x, y + 4, 22, 9, GOLD.dark), ellipse(x, y, 22, 9, GOLD.base)]
    stack = [coin(44, 110 - i * 9) for i in range(5)]
    return [stack, coin(86, 112), coin(88, 103),
            poly([(70, 82), (82, 60), (102, 54), (118, 70), (112, 88), (86, 92)], GOLD.base, 5),
            poly([(84, 66), (96, 60), (104, 70), (92, 76)], GOLD.light, 3), circle(44, 70, 4, GOLD.light)]


@icon("population", "resources")
def population():
    def person(cx, cy, s, fill):
        return place([shape("M -30,40 Q -30,10 0,10 Q 30,10 30,40 Z", fill), circle(0, -8, 15, SKIN.base)], dx=cx, dy=cy, scale=s, about=(0, 0))
    return [person(32, 78, 0.8, TEAM.dark), person(96, 78, 0.8, TEAM.dark), person(64, 82, 1.0, TEAM.base)]


# --- Orders ------------------------------------------------------------------------------------------

@icon("move", "orders")
def move():
    boot = shape("M 50,22 L 78,22 L 80,76 Q 110,80 116,96 L 116,108 L 46,108 Z", LEATHER.base, 4)
    return [line([(8, 54), (36, 54)], CLOTH.base, 6), line([(16, 72), (38, 72)], CLOTH.base, 6), line([(8, 90), (38, 90)], CLOTH.base, 6),
            boot, rect(44, 104, 74, 10, LEATHER.dark, 4), rect(48, 20, 32, 10, LEATHER.dark, 4)]


@icon("stop", "orders")
def stop():
    fingers = [rect(x, y, 15, 50, SKIN.base, 7.5) for x, y in ((34, 22), (51, 14), (68, 16), (85, 26))]
    return [fingers, shape("M 34,56 L 100,56 L 100,92 Q 98,118 66,120 Q 40,118 34,96 Z", SKIN.base),
            place([rect(-8, -26, 16, 44, SKIN.base, 8)], dx=24, dy=80, turn=-35, about=(0, 0)), rect(36, 100, 60, 6, SKIN.dark, 3)]


@icon("attack", "orders")
def attack():
    return [sword((36, 100), 45, length=84, broad=10), sword((92, 100), -45, length=84, broad=10)]


@icon("repair", "orders")
def repair():
    saw = place([shape("M -8,-46 L 8,-46 L 10,40 L -10,40 Z", STEEL.base, 3)] +
                [poly([(10, y), (15, y + 4), (10, y + 8)], STEEL.dark) for y in range(-40, 36, 8)] +
                [rect(-12, 38, 24, 26, WOOD.base, 6), rect(-5, 46, 10, 10, WOOD.dark, 4)], dx=64, dy=56, turn=-40, about=(0, 0))
    hammer = place([rect(-4, -20, 8, 76, WOOD.base, 4), rect(-22, -34, 44, 20, IRON.base, 5)], dx=64, dy=60, turn=40, about=(0, 0))
    return [saw, hammer]


@icon("rally_point", "orders")
def rally_point():
    return [ellipse(46, 112, 34, 10, GRASS.dark), line([(40, 112), (40, 14)], WOOD.base, 7), circle(40, 12, 6, GOLD.base),
            poly([(40, 20), (108, 24), (92, 44), (110, 64), (40, 62)], TEAM.base, 4), circle(66, 42, 7, GOLD.base)]


@icon("repeat", "orders")
def repeat():
    return [arrow([(24, 74), (24, 40), (40, 30), (96, 30)], GOLD.base, 12, 18),
            arrow([(104, 54), (104, 88), (88, 98), (32, 98)], GOLD.base, 12, 18)]


def gate(x=58):
    return [rect(x, 30, 64, 88, TIMBER.dark, 4)] + [rect(x + 4 + 15 * i, 38, 12, 80, WOOD.base, 3) for i in range(4)] + \
           [rect(x + 2, 58, 60, 5, TIMBER.dark), rect(x + 2, 92, 60, 5, TIMBER.dark), poly([(x - 4, 32), (x + 32, 12), (x + 68, 32)], TIMBER.base, 4)]


@icon("garrison", "orders")
def garrison():
    return [gate(), arrow([(4, 76), (78, 76)], GOLD.base, 12, 22)]


@icon("ungarrison", "orders")
def ungarrison():
    return [place(gate(), dx=-54), arrow([(48, 76), (124, 76)], GOLD.base, 12, 22)]


@icon("delete", "orders")
def delete():
    flame = [shape("M 64,66 Q 34,54 46,28 Q 52,40 58,36 Q 54,18 70,4 Q 70,22 80,26 Q 86,18 84,10 Q 102,34 88,58 Q 80,68 64,66 Z", FIRE.base),
             shape("M 66,62 Q 50,54 58,38 Q 62,46 68,44 Q 68,32 76,24 Q 78,38 84,40 Q 88,56 66,62 Z", FIRE.light)]
    return [place([rect(-7, 0, 14, 64, WOOD.base, 5), rect(-12, -6, 24, 16, LEATHER.base, 5)], dx=58, dy=60, turn=-14, about=(0, 0)), flame]


@icon("stance_aggressive", "orders")
def stance_aggressive():
    return [line([(6, 42), (40, 42)], RED.base, 6), line([(14, 64), (40, 64)], RED.base, 6), line([(6, 86), (40, 86)], RED.base, 6),
            sword((40, 64), 90, length=86, broad=12)]


@icon("stance_defensive", "orders")
def stance_defensive():
    return [kite_shield(64, 62, 1.9)]


@icon("stance_ground", "orders")
def stance_ground():
    return [spear(64, 4, 108, head_len=24, width=7), shape("M 14,120 Q 64,84 114,120 Z", SOIL.base)]


@icon("stance_passive", "orders")
def stance_passive():
    return [line([(36, 122), (36, 10)], WOOD.base, 7), circle(36, 8, 6, GOLD.base),
            shape("M 36,16 Q 64,6 82,18 Q 100,30 118,20 L 118,62 Q 100,72 82,60 Q 64,48 36,58 Z", CLOTH.base, 3)]


@icon("patrol", "orders")
def patrol():
    def foot(x, y, t):
        return place([ellipse(0, 0, 11, 17, LEATHER.base), ellipse(0, 26, 9, 9, LEATHER.base)], dx=x, dy=y, turn=t, about=(0, 0))
    return [foot(40, 30, -12), foot(76, 46, 12), line([(18, 100), (110, 100)], GOLD.base, 10),
            poly([(4, 100), (24, 86), (24, 114)], GOLD.base, 3), poly([(124, 100), (104, 86), (104, 114)], GOLD.base, 3)]


@icon("research", "orders")
def research():
    pages = [shape("M 64,40 Q 40,28 10,36 L 10,104 Q 40,96 64,108 Z", CLOTH.base), shape("M 64,40 Q 88,28 118,36 L 118,104 Q 88,96 64,108 Z", CLOTH.dark),
             [line([(20, 52 + 12 * i), (52, 56 + 12 * i)], STONE.dark, 3) for i in range(4)]]
    quill = place([shape("M 0,-50 Q 14,-30 6,0 L -2,10 L -6,0 Q -12,-30 0,-50 Z", PLASTER.base), line([(-2, 6), (-6, 22)], INK, 3)],
                  dx=92, dy=56, turn=30, about=(0, 0))
    return [rect(8, 100, 112, 10, TEAM.dark, 4), pages, quill]


@icon("cancel", "orders")
def cancel():
    return [line([(26, 26), (102, 102)], RED.base, 22), line([(102, 26), (26, 102)], RED.base, 22)]


@icon("gather", "orders")
def gather():
    basket = [shape("M 14,70 L 114,70 L 100,122 L 28,122 Z", THATCH.base, 4)] + [rect(24, y, 80, 4, THATCH.dark) for y in (84, 98, 112)]
    wheat = [line([(x, 72), (x + (x - 40) * 0.3, 22)], GOLD.dark, 3) for x in (34, 42, 50)] + \
            [ellipse(x + (x - 40) * 0.3, 20, 4.5, 10, GOLD.base, (x - 40) * 2) for x in (34, 42, 50)]
    log = [rect(62, 46, 40, 20, WOOD.base, 6), ellipse(102, 56, 7, 10, THATCH.base), circle(102, 56, 2.5, WOOD.dark)]
    return [wheat, log, circle(56, 62, 12, RED.base), poly([(80, 70), (88, 52), (104, 56), (108, 70)], GOLD.base, 3), basket]


@icon("build", "orders")
def build():
    beam = [rect(8, 88, 112, 22, WOOD.base, 4), rect(8, 88, 112, 6, WOOD.dark, 3), ellipse(110, 99, 6, 10, THATCH.base)]
    hammer = place([rect(-5, -10, 10, 78, WOOD.base, 5), rect(-26, -30, 52, 24, IRON.base, 6)], dx=60, dy=40, turn=-30, about=(0, 0))
    return [beam, hammer]


@icon("idle_villager", "orders")
def idle_villager():
    zz = [line([(90, 16), (110, 16), (90, 36), (110, 36)], CLOTH.base, 5), line([(100, 48), (114, 48), (100, 62), (114, 62)], CLOTH.base, 4)]
    head = [shape("M 10,128 Q 10,92 52,90 Q 94,92 94,128 Z", TEAM.base), circle(52, 74, 22, SKIN.base),
            stroke("M 38,76 Q 43,81 48,76", INK, 3), stroke("M 56,76 Q 61,81 66,76", INK, 3),
            ellipse(52, 58, 38, 9, THATCH.base), shape("M 34,58 Q 34,32 52,32 Q 70,32 70,58 Z", THATCH.base), rect(34, 50, 36, 6, TEAM.dark)]
    return [head, zz]


@icon("upgrade", "orders")
def upgrade():
    chev = [poly([(28, 60 - d), (64, 26 - d), (100, 60 - d), (100, 76 - d), (64, 44 - d), (28, 76 - d)], GOLD.base, 4) for d in (0, 26)]
    return [rect(28, 84, 72, 36, PLASTER.base, 3), poly([(20, 88), (64, 62), (108, 88)], ROOF.base, 4), rect(56, 98, 16, 22, TIMBER.dark, 3), chev]


@icon("logistics", "orders")
def logistics():
    nodes = [(24, 30), (100, 26), (64, 70), (22, 104), (104, 100)]
    links = [(0, 2), (1, 2), (2, 3), (2, 4), (0, 3)]
    return [rect(4, 6, 120, 116, PLASTER.base, 8)] + [line([nodes[a], nodes[b]], SOIL.base, 5) for a, b in links] + \
           [[circle(x, y, 11, TEAM.base), circle(x, y, 5, CLOTH.base)] for x, y in nodes]


@icon("haul", "orders")
def haul():
    cart = place([line([(50, 86), (106, 76)], TIMBER.base, 5), rect(4, 62, 54, 26, WOOD.base, 3), ox(), wheel(30, 96, 17)], dy=8, scale=0.86, about=(64, 128))
    return [line([(20, 18), (108, 18)], GOLD.base, 9), poly([(6, 18), (24, 6), (24, 30)], GOLD.base, 3), poly([(122, 18), (104, 6), (104, 30)], GOLD.base, 3), cart]


# --- The pointer's work ----------------------------------------------------------------------------

@icon("chop", "orders")
def chop():
    return [ellipse(64, 96, 54, 22, WOOD.dark), ellipse(64, 88, 54, 22, WOOD.base), ellipse(64, 88, 32, 12, THATCH.base),
            ellipse(64, 88, 14, 5, WOOD.dark), axe(70, 40, turn=-40, s=1.6), poly([(22, 64), (12, 52), (28, 56)], THATCH.base, 2),
            poly([(104, 60), (118, 50), (110, 66)], THATCH.base, 2)]


@icon("hunt", "orders")
def hunt():
    return [place(spear(64, 0, 128, head_len=24, width=6), turn=40, about=(64, 64)),
            place(bow(64, 8, 120, bend=24), turn=-40, about=(64, 64))]


@icon("mine", "orders")
def mine():
    return [gold_rock(10, 64, 2.4), pickaxe(70, 40, turn=28, s=1.5)]


@icon("carry", "orders")
def carry():
    sack = [shape("M 30,50 Q 18,76 24,110 Q 64,124 104,110 Q 110,76 98,50 Z", CLOTH.base), shape("M 44,50 L 84,50 L 78,36 L 50,36 Z", CLOTH.dark),
            rect(46, 32, 36, 8, LEATHER.base, 4), ellipse(64, 84, 16, 14, GOLD.base)]
    return [sack, arrow([(64, 2), (64, 30)], GOLD.base, 8, 12)]


# --- The ages ---------------------------------------------------------------------------------------

def cushion(y=104):
    return [shape(f"M 14,{y} Q 64,{y - 16} 114,{y} Q 120,{y + 14} 108,{y + 18} Q 64,{y + 10} 20,{y + 18} Q 8,{y + 14} 14,{y} Z", TEAM.base),
            circle(16, y + 14, 5, GOLD.base), circle(112, y + 14, 5, GOLD.base)]


def open_crown(cx=64, base=92, w=84, h=50, points=5):
    pts = [(cx - w / 2, base)]
    for i in range(points * 2 + 1):
        x = cx - w / 2 + w * i / (points * 2)
        pts.append((x, base - h if i % 2 == 0 else base - h * 0.55))
    pts.append((cx + w / 2, base))
    tips = [circle(cx - w / 2 + w * i / points, base - h - 3, 5, GOLD.light) for i in range(points + 1)]
    return [poly(pts, GOLD.base, 5), rect(cx - w / 2 - 2, base - 14, w + 4, 14, GOLD.dark, 4), tips,
            [circle(cx - w / 2 + 12 + i * (w - 24) / 3, base - 7, 4, RED.base if i % 2 else TEAM.base) for i in range(4)]]


def closed_crown(cx=64, base=94, w=78, orb=True):
    parts = [shape(f"M {cx - w / 2},{base - 12} Q {cx - w / 2},{base - 70} {cx},{base - 70} Q {cx + w / 2},{base - 70} {cx + w / 2},{base - 12} Z", RED.base),
             stroke(f"M {cx - w / 2 + 4},{base - 12} Q {cx - w / 2 + 4},{base - 68} {cx},{base - 68} Q {cx + w / 2 - 4},{base - 68} {cx + w / 2 - 4},{base - 12}", GOLD.base, 8),
             stroke(f"M {cx},{base - 68} L {cx},{base - 12}", GOLD.base, 8),
             rect(cx - w / 2 - 4, base - 18, w + 8, 20, GOLD.dark, 5), [circle(cx - 24 + 16 * i, base - 8, 4, GOLD.light) for i in range(4)]]
    if orb:
        parts += [circle(cx, base - 78, 9, GOLD.base), rect(cx - 2.5, base - 94, 5, 10, GOLD.base, 2), circle(cx, base - 95, 4, GOLD.light)]
    return parts


@icon("kingdom_age", "ages")
def kingdom_age():
    return [cushion(), open_crown()]


@icon("empire_age", "ages")
def empire_age():
    return [cushion(), place(closed_crown(), dy=6)]


@icon("sovereignty_age", "ages")
def sovereignty_age():
    leaves = []
    for side in (-1, 1):
        for i in range(7):
            a = math.pi / 2 + side * (0.35 + i * 0.34)
            x, y = 64 + 52 * math.cos(a), 66 + 52 * math.sin(a)
            leaves.append(ellipse(x, y, 11, 5.5, GOLD.base if i % 2 else GOLD.dark, math.degrees(a) + 90 + side * 30))
    return [leaves, place(closed_crown(orb=True), dy=10, scale=0.7, about=(64, 64))]


@icon("industrial_age", "ages")
def industrial_age():
    teeth = 10
    pts = []
    for i in range(teeth * 4):
        a = 2 * math.pi * i / (teeth * 4)
        r = 56 if (i % 4) in (1, 2) else 46
        pts.append((64 + r * math.cos(a), 70 + r * math.sin(a)))
    return [poly(pts, IRON.base, 4), circle(64, 70, 30, IRON.dark), place(open_crown(w=56, h=34, points=4), dy=-4, scale=0.9, about=(64, 76))]
