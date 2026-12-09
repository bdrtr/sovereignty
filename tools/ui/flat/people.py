"""People and horses: a figure from the waist up — its head, what it wears on it and on its body —
the weapons and shields it holds, and a horse seen from the side for a rider to sit.

The figure stands with its middle at `cx`: its head a circle of radius 17 at (cx, 62), its
shoulders from cx - 36 to cx + 36 at y = 86 down to the bottom of the square. Its right hand (on
our right) is where a weapon is held.
"""

from kit import (CLOTH, FUR, GOLD, GREEN, HAIR, HORSE, INK, IRON, LEATHER, RED, SKIN, SOOT, STEEL,
                 TEAM, THATCH, WOOD, circle, ellipse, line, place, poly, rect, shape, stroke)

HEAD_Y, HEAD_R = 62, 17
SHOULDER_Y = 86


def torso(cx, fill):
    return shape(f"M {cx - 36},128 C {cx - 36},101 {cx - 25},{SHOULDER_Y} {cx},{SHOULDER_Y} "
                 f"C {cx + 25},{SHOULDER_Y} {cx + 36},101 {cx + 36},128 Z", fill)


def head(cx, skin=SKIN):
    return [rect(cx - 7, 74, 14, 16, skin.dark, 3), circle(cx, HEAD_Y, HEAD_R, skin.base)]


# --- What the body wears ---------------------------------------------------------------------

def body(cx, kind):
    """The torso dressed as `kind`; returns (parts, the sleeve's colour)."""
    t = torso
    if kind == "tunic":
        return [t(cx, TEAM.base), rect(cx - 34, 116, 68, 7, LEATHER.base)], TEAM.base
    if kind == "mail":
        return [t(cx, STEEL.dark), shape(f"M {cx - 14},88 L {cx + 14},88 L {cx + 16},128 L {cx - 16},128 Z", TEAM.base),
                rect(cx - 16, 114, 32, 6, LEATHER.base)], STEEL.dark
    if kind == "surcoat":
        return [t(cx, STEEL.dark), shape(f"M {cx - 20},90 L {cx + 20},90 L {cx + 24},128 L {cx - 24},128 Z", TEAM.base),
                circle(cx, 104, 7, GOLD.base), rect(cx - 24, 116, 48, 6, GOLD.base, 3)], STEEL.dark
    if kind == "plate":
        return [t(cx, STEEL.base), shape(f"M {cx - 26},96 Q {cx},84 {cx + 26},96 L {cx + 22},128 L {cx - 22},128 Z", STEEL.dark),
                shape(f"M {cx - 22},98 Q {cx},88 {cx + 22},98 L {cx + 19},128 L {cx - 19},128 Z", STEEL.base),
                line([(cx - 30, 100), (cx + 26, 126)], TEAM.base, 9)], STEEL.base
    if kind == "leather":
        return [t(cx, TEAM.base), shape(f"M {cx - 22},90 L {cx + 22},90 L {cx + 24},128 L {cx - 24},128 Z", LEATHER.base),
                line([(cx, 92), (cx, 126)], LEATHER.dark, 3)], TEAM.base
    if kind == "robe":
        return [t(cx, CLOTH.base), rect(cx - 13, 88, 8, 40, GOLD.base, 2), rect(cx + 5, 88, 8, 40, GOLD.base, 2)], CLOTH.base
    if kind == "coat":
        return [t(cx, TEAM.base), line([(cx - 24, 92), (cx + 20, 128)], CLOTH.base, 6),
                line([(cx + 24, 92), (cx - 20, 128)], CLOTH.base, 6), circle(cx, 108, 5, GOLD.base)], TEAM.base
    if kind == "kaftan":
        return [t(cx, TEAM.base), shape(f"M {cx - 4},88 L {cx + 4},88 L {cx + 6},128 L {cx - 6},128 Z", GOLD.base),
                rect(cx - 34, 112, 68, 8, RED.base, 3)], TEAM.base
    if kind == "lamellar":
        return [t(cx, TEAM.base)] + [rect(cx - 26 + 2 * i, 94 + 9 * i, 52 - 4 * i, 6, LEATHER.base, 2) for i in range(4)], TEAM.base
    if kind == "scale":
        scales = [shape(f"M {x - 5},{y} Q {x},{y + 8} {x + 5},{y} Z", STEEL.base)
                  for y in range(94, 126, 8) for x in range(cx - 25 + (y // 8) % 2 * 5, cx + 26, 10)]
        return [t(cx, STEEL.dark)] + scales + [rect(cx - 34, 116, 68, 7, TEAM.base)], STEEL.dark
    raise ValueError(kind)


# --- What the head wears ---------------------------------------------------------------------

def hat(cx, kind):
    if kind == "bare":
        return shape(f"M {cx - 17},60 Q {cx - 18},43 {cx},43 Q {cx + 18},43 {cx + 17},60 Q {cx},50 {cx - 17},60 Z", HAIR.base)
    if kind == "straw":
        return [ellipse(cx, 52, 31, 7, THATCH.base), shape(f"M {cx - 15},52 Q {cx - 15},30 {cx},30 Q {cx + 15},30 {cx + 15},52 Z", THATCH.base),
                rect(cx - 15, 44, 30, 6, TEAM.base)]
    if kind == "cap":
        return shape(f"M {cx - 18},62 Q {cx - 19},40 {cx},40 Q {cx + 19},40 {cx + 18},62 L {cx + 14},54 Q {cx},50 {cx - 14},54 Z", LEATHER.base)
    if kind == "helm":
        return [shape(f"M {cx - 19},60 Q {cx - 19},36 {cx},36 Q {cx + 19},36 {cx + 19},60 Z", STEEL.base),
                rect(cx - 20, 54, 40, 7, STEEL.dark, 3), rect(cx - 3, 56, 6, 15, STEEL.dark, 2)]
    if kind == "kettle":
        return [shape(f"M {cx - 16},54 Q {cx - 16},32 {cx},32 Q {cx + 16},32 {cx + 16},54 Z", STEEL.base),
                ellipse(cx, 54, 29, 6, STEEL.dark)]
    if kind == "morion":
        return [shape(f"M {cx - 30},50 Q {cx},62 {cx + 30},50 Q {cx + 18},56 {cx},56 Q {cx - 18},56 {cx - 30},50 Z", STEEL.dark),
                shape(f"M {cx - 16},54 Q {cx - 16},34 {cx},34 Q {cx + 16},34 {cx + 16},54 Z", STEEL.base),
                shape(f"M {cx - 10},38 Q {cx},20 {cx + 10},38 Z", STEEL.dark)]
    if kind == "great_helm":
        return [rect(cx - 19, 38, 38, 42, STEEL.base, 9), rect(cx - 15, 54, 30, 5, INK, 2),
                rect(cx - 2, 59, 4, 16, STEEL.dark, 2)]
    if kind == "crowned_helm":
        return hat(cx, "great_helm") + [poly([(cx - 17, 40), (cx - 17, 28), (cx - 9, 35), (cx, 24), (cx + 9, 35), (cx + 17, 28), (cx + 17, 40)], GOLD.base, 3)]
    if kind == "plumed_helm":
        return [shape(f"M {cx},40 Q {cx + 26},22 {cx + 30},44 Q {cx + 20},34 {cx},46 Z", TEAM.base)] + hat(cx, "great_helm")
    if kind == "hood":
        return [shape(f"M {cx - 23},84 Q {cx - 25},46 {cx - 2},36 L {cx + 4},26 Q {cx + 24},40 {cx + 23},84 Z", GREEN.dark),
                circle(cx + 1, 64, 13, SKIN.base)]
    if kind == "turban":
        return [ellipse(cx, 47, 21, 12, CLOTH.base), ellipse(cx, 40, 14, 9, CLOTH.base),
                stroke(f"M {cx - 18},50 Q {cx},40 {cx + 18},44", CLOTH.dark, 3), circle(cx, 33, 4, RED.base)]
    if kind == "bork":
        return [shape(f"M {cx - 8},22 Q {cx - 34},32 {cx - 32},90 L {cx - 22},90 Q {cx - 24},44 {cx - 2},30 Z", CLOTH.dark),
                shape(f"M {cx - 16},50 L {cx - 10},18 Q {cx},8 {cx + 10},18 L {cx + 16},50 Z", CLOTH.base),
                rect(cx - 18, 44, 36, 9, GOLD.base, 3), ellipse(cx, 34, 4, 9, GOLD.base)]
    if kind == "mongol":
        return [shape(f"M {cx - 14},48 Q {cx - 12},28 {cx},22 Q {cx + 12},28 {cx + 14},48 Z", TEAM.base),
                rect(cx - 20, 44, 40, 11, FUR.base, 5), circle(cx, 21, 4, RED.base)]
    if kind == "spangen":
        return [shape(f"M {cx - 21},58 L {cx - 22},90 L {cx - 12},90 L {cx - 12},62 Z", STEEL.dark),
                shape(f"M {cx + 21},58 L {cx + 22},90 L {cx + 12},90 L {cx + 12},62 Z", STEEL.dark),
                shape(f"M {cx - 19},58 Q {cx - 18},36 {cx},26 Q {cx + 18},36 {cx + 19},58 Z", GOLD.base),
                rect(cx - 20, 53, 40, 7, GOLD.dark, 3), rect(cx - 2, 28, 4, 26, GOLD.dark, 2)]
    if kind == "shako":
        return [shape(f"M {cx - 15},50 L {cx - 17},22 L {cx + 17},22 L {cx + 15},50 Z", SOOT.base),
                rect(cx - 18, 20, 36, 5, GOLD.base, 2), ellipse(cx + 6, 50, 16, 4, SOOT.dark),
                circle(cx, 36, 5, GOLD.base), ellipse(cx, 13, 5, 9, RED.base)]
    if kind == "cowl":
        return [shape(f"M {cx - 22},84 Q {cx - 26},40 {cx},38 Q {cx + 26},40 {cx + 22},84 Z", CLOTH.dark),
                circle(cx, 64, 13, SKIN.base), stroke(f"M {cx - 16},76 Q {cx - 19},48 {cx},47 Q {cx + 19},48 {cx + 16},76", GOLD.base, 3)]
    raise ValueError(kind)


def figure(cx=56, wears="tunic", hat_kind="helm", skin=SKIN):
    """The figure: torso, then head, then hat. Returns (parts, sleeve colour)."""
    parts, sleeve = body(cx, wears)
    return [parts, head(cx, skin), hat(cx, hat_kind)], sleeve


def arm(shoulder, hand, sleeve, skin=SKIN):
    """An arm from `shoulder` to `hand`, and the hand."""
    return [line([shoulder, hand], sleeve, 13), circle(hand[0], hand[1], 7, skin.base)]


# --- Weapons -----------------------------------------------------------------------------------

def spear(x, top, bottom=128, head_len=18, width=5, shaft=WOOD):
    return [line([(x, bottom), (x, top + head_len - 2)], shaft.base, width),
            poly([(x, top), (x + 6, top + head_len * 0.6), (x, top + head_len), (x - 6, top + head_len * 0.6)], STEEL.base, 2)]


def halberd(x, top, bottom=128):
    return [line([(x, bottom), (x, top + 8)], WOOD.base, 5),
            poly([(x, top), (x + 4, top + 14), (x - 4, top + 14)], STEEL.base, 2),
            shape(f"M {x + 2},{top + 14} L {x + 20},{top + 10} Q {x + 24},{top + 24} {x + 20},{top + 38} L {x + 2},{top + 32} Z", STEEL.base, 2),
            poly([(x - 2, top + 18), (x - 14, top + 24), (x - 2, top + 28)], STEEL.dark, 2)]


def sword(hand, angle, length=56, blade=STEEL, broad=8):
    """A sword in `hand`, its blade pointing at `angle` degrees (0 = up, clockwise)."""
    hx, hy = hand
    parts = [rect(hx - broad / 2, hy - length, broad, length - 8, blade.base, broad / 2),
             rect(hx - 1.5, hy - length + 6, 3, length - 20, blade.dark, 1),
             rect(hx - 13, hy - 10, 26, 6, GOLD.base, 3), rect(hx - 3.5, hy - 6, 7, 14, LEATHER.base, 2),
             circle(hx, hy + 10, 4.5, GOLD.base)]
    return place(parts, turn=angle, about=(hx, hy))


def bow(x, top, bottom, bend=16, facing=1):
    """A bow drawn upright, its belly toward `facing` (1 = right)."""
    mid = (top + bottom) / 2
    return [stroke(f"M {x},{top} Q {x + facing * bend * 2},{mid} {x},{bottom}", WOOD.base, 6),
            line([(x, top), (x, bottom)], CLOTH.base, 2)]


def along(a, b, t, side=0.0):
    """The point a fraction `t` of the way from `a` to `b`, moved `side` units to its left."""
    (ax, ay), (bx, by) = a, b
    dx, dy = bx - ax, by - ay
    n = (dx * dx + dy * dy) ** 0.5 or 1
    return (ax + dx * t + dy / n * side, ay + dy * t - dx / n * side)


def crossbow(back, front, span=28, heavy=False):
    """A crossbow's stock from `back` to `front`, its prod across the front end."""
    tip_a, tip_b = along(back, front, 0.92, span), along(back, front, 0.92, -span)
    bend = along(back, front, 1.18)
    nut = along(back, front, 0.5)
    return [line([back, front], WOOD.base, 10),
            stroke(f"M {tip_a[0]:.1f},{tip_a[1]:.1f} Q {bend[0]:.1f},{bend[1]:.1f} {tip_b[0]:.1f},{tip_b[1]:.1f}",
                   IRON.base if heavy else WOOD.dark, 7 if heavy else 6),
            line([tip_a, nut, tip_b], CLOTH.base, 2.5), circle(front[0], front[1], 5, IRON.base)]


def gun(butt, muzzle, bayonet=False, stock=WOOD, barrel=IRON):
    """A long gun from `butt` to `muzzle`: the wooden stock along most of it, the barrel beyond."""
    (bx, by), (mx, my) = butt, muzzle
    sx, sy = bx + (mx - bx) * 0.62, by + (my - by) * 0.62
    parts = [line([(bx, by), (sx, sy)], stock.base, 9), line([(sx, sy), (mx, my)], barrel.base, 5)]
    if bayonet:
        dx, dy = (mx - bx), (my - by)
        n = (dx * dx + dy * dy) ** 0.5
        parts.append(line([(mx, my), (mx + dx / n * 16, my + dy / n * 16)], STEEL.base, 3))
    return parts


def club(hand, angle):
    hx, hy = hand
    return place([shape(f"M {hx - 4},{hy + 8} L {hx - 7},{hy - 40} Q {hx},{hy - 52} {hx + 7},{hy - 40} L {hx + 4},{hy + 8} Z", WOOD.base),
                  circle(hx - 4, hy - 30, 2.5, WOOD.dark), circle(hx + 3, hy - 38, 2.5, WOOD.dark)], turn=angle, about=(hx, hy))


# --- Shields -----------------------------------------------------------------------------------

def round_shield(cx, cy, r=20, face=TEAM, rim=WOOD):
    return [circle(cx, cy, r, rim.base), circle(cx, cy, r - 4, face.base), circle(cx, cy, 6, STEEL.base)]


def kite_shield(cx, cy, s=1.0, face=TEAM, rim=STEEL):
    def d(k):
        return (f"M {cx - 18 * k},{cy - 22 * k} Q {cx},{cy - 28 * k} {cx + 18 * k},{cy - 22 * k} "
                f"Q {cx + 18 * k},{cy + 6 * k} {cx},{cy + 30 * k} Q {cx - 18 * k},{cy + 6 * k} {cx - 18 * k},{cy - 22 * k} Z")
    return [shape(d(s), rim.base), shape(d(s * 0.8), face.base), rect(cx - 2.5, cy - 18 * s, 5, 38 * s, rim.base, 2)]


def heater_shield(cx, cy, s=1.0, face=TEAM, rim=GOLD, charge=None):
    def d(k):
        return (f"M {cx - 19 * k},{cy - 20 * k} L {cx + 19 * k},{cy - 20 * k} L {cx + 19 * k},{cy} "
                f"Q {cx + 17 * k},{cy + 18 * k} {cx},{cy + 26 * k} Q {cx - 17 * k},{cy + 18 * k} {cx - 19 * k},{cy} Z")
    parts = [shape(d(s), rim.base), shape(d(s * 0.8), face.base)]
    if charge:
        parts.append(charge)
    return parts


def banner(pole_x, top, bottom=128, fly=40, deep=34, cloth=TEAM, emblem=True):
    """A pole with a swallow-tailed flag flying right from its top."""
    t = top + 6
    parts = [line([(pole_x, bottom), (pole_x, top + 2)], WOOD.base, 5), circle(pole_x, top, 5, GOLD.base),
             poly([(pole_x, t), (pole_x + fly, t), (pole_x + fly - 10, t + deep / 2), (pole_x + fly, t + deep), (pole_x, t + deep)], cloth.base, 2)]
    if emblem:
        parts.append(circle(pole_x + fly * 0.4, t + deep / 2, deep * 0.18, GOLD.base))
    return parts


# --- Horses ------------------------------------------------------------------------------------

def horse(coat=HORSE, mane=HAIR, gait="stand", barding=None, cloth=None):
    """A horse side on, facing right, its back at about y = 70 under x = 40..80. `barding`: a
    Tone of plate on its head, neck and body; `cloth`: a Tone of a caparison hanging over it."""
    if gait == "gallop":
        far = [line([(44, 92), (28, 108), (16, 110)], coat.dark, 7), line([(82, 92), (100, 106), (110, 100)], coat.dark, 7)]
        near = [line([(50, 94), (36, 114), (26, 120)], coat.base, 8), line([(78, 94), (92, 114), (104, 116)], coat.base, 8)]
    else:
        far = [line([(46, 94), (44, 122)], coat.dark, 7), line([(80, 94), (84, 122)], coat.dark, 7)]
        near = [line([(38, 94), (34, 122)], coat.base, 8), line([(72, 94), (72, 122)], coat.base, 8)]
    body_parts = [ellipse(60, 84, 32, 16, coat.base),
                  shape("M 74,94 L 76,72 Q 86,52 100,42 L 112,52 Q 100,62 94,86 Z", coat.base),
                  ellipse(110, 58, 14, 8, coat.base, turn=48), poly([(96, 44), (98, 32), (104, 42)], coat.base, 2)]
    mane_parts = [stroke("M 98,40 Q 84,50 76,70", mane.base, 7), stroke("M 30,78 Q 16,90 20,110", mane.base, 8)]
    parts = [mane_parts[1], far, body_parts, mane_parts[0]]
    if barding:
        parts += [shape("M 76,76 Q 86,56 99,46 L 106,52 Q 96,64 92,84 Z", barding.base),
                  shape("M 102,48 L 116,64 L 112,68 L 98,54 Z", barding.dark),
                  shape("M 30,80 Q 60,62 92,80 L 90,96 Q 60,104 32,96 Z", barding.base)]
    if cloth:
        parts += [shape("M 28,76 Q 60,62 92,76 L 96,104 Q 60,110 26,104 Z", cloth.base),
                  rect(28, 98, 68, 6, GOLD.base, 3)]
    parts.append(circle(112, 54, 2.2, INK))
    parts.append(near)
    hooves = [(34, 122), (72, 122), (44, 122), (84, 122)] if gait == "stand" else [(26, 120), (104, 116)]
    parts += [rect(x - 5, y - 2, 10, 5, SOOT.base, 2) for x, y in hooves]
    return parts


def rider(wears="tunic", hat_kind="helm", cx=58, leg=True):
    """A figure set on the horse's back: smaller, its waist at the saddle. Returns (parts, sleeve,
    a function placing a point from figure space onto the horse)."""
    scale, dy = 0.6, -50
    fig, sleeve = figure(cx, wears, hat_kind)

    def at(p):
        x, y = p
        return (cx + (x - cx) * scale, 128 + dy + (y - 128) * scale)

    parts = [place(fig, dx=0, dy=dy, scale=scale, about=(cx, 128))]
    if leg:
        parts.append(shape(f"M {cx - 8},76 L {cx + 8},76 L {cx + 6},104 L {cx - 6},104 Z", TEAM.dark))
    return parts, sleeve, at

