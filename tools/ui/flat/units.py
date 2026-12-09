"""The units on foot and on horseback, each by what it wears and what it holds."""

from kit import (CLOTH, GOLD, IRON, SKIN, STEEL, TEAM, TIMBER, WOOD,
                 circle, line, poly, rect, shape)
from people import (along, arm, banner, bow, club, crossbow, figure, gun, halberd, heater_shield, horse,
                    kite_shield, rider, round_shield, spear, sword)
from registry import icon

CX = 52  # the figure's middle: a little left, leaving its right hand's side for the weapon


def holding(wears, hat_kind, hand, weapon, shield=None, cx=CX, behind=None):
    """A figure, its right arm out to `hand` holding `weapon`, and a shield on its left."""
    fig, sleeve = figure(cx, wears, hat_kind)
    sleeve_part, hand_part = arm((cx + 26, 98), hand, sleeve)
    return [behind or [], fig, sleeve_part, weapon, hand_part, shield or []]


# --- Villagers, priests, bearers -----------------------------------------------------------------

@icon("villager", "units")
def villager():
    axe = [line([(88, 126), (88, 36)], WOOD.base, 6),
           shape("M 88,36 L 110,30 Q 116,44 110,58 L 88,52 Z", STEEL.base, 2), rect(84, 34, 8, 20, STEEL.dark, 2)]
    return holding("tunic", "straw", (88, 100), axe)


@icon("priest", "units")
def priest():
    staff = [line([(90, 126), (90, 30)], WOOD.base, 5), circle(90, 26, 8, GOLD.base), circle(90, 26, 3.5, WOOD.dark)]
    return holding("robe", "cowl", (90, 98), staff)


@icon("standard_bearer", "units")
def standard_bearer():
    return holding("mail", "helm", (84, 100), banner(84, 8, fly=38, deep=36))


# --- Infantry -------------------------------------------------------------------------------------

@icon("militia", "units")
def militia():
    return holding("tunic", "cap", (86, 102), club((86, 102), 20),
                   shield=round_shield(CX - 22, 106, 20, face=WOOD, rim=TIMBER))


@icon("spearman", "units")
def spearman():
    return holding("tunic", "helm", (88, 102), spear(88, 6), shield=round_shield(CX - 22, 106, 20))


@icon("pikeman", "units")
def pikeman():
    pike = [line([(80, 128), (110, 14)], WOOD.base, 5), poly([(114, 0), (115, 18), (107, 16)], STEEL.base, 2)]
    return holding("mail", "kettle", (92, 100), pike)


@icon("halberdier", "units")
def halberdier():
    return holding("plate", "morion", (88, 100), halberd(88, 4))


@icon("swordsman", "units")
def swordsman():
    return holding("mail", "helm", (88, 98), sword((88, 98), 18), shield=kite_shield(CX - 20, 102, 0.9))


@icon("long_swordsman", "units")
def long_swordsman():
    return holding("surcoat", "great_helm", (86, 104), sword((86, 104), 8, length=76, broad=9))


@icon("guard", "units")
def guard():
    return holding("plate", "plumed_helm", (88, 98), sword((88, 98), 18, length=58),
                   shield=heater_shield(CX - 20, 104, 0.95, rim=GOLD))


@icon("archer", "units")
def archer():
    return holding("leather", "hood", (92, 92), bow(94, 24, 126, bend=14))


@icon("longbowman", "units")
def longbowman():
    return holding("tunic", "hood", (92, 90), bow(96, 4, 128, bend=12)) + [line([(70, 64), (118, 64)], WOOD.dark, 3),
                                                                            poly([(118, 60), (126, 64), (118, 68)], STEEL.base)]


@icon("crossbowman", "units")
def crossbowman():
    return holding("mail", "kettle", (84, 96), crossbow((64, 118), (104, 68)))


@icon("heavy_crossbowman", "units")
def heavy_crossbowman():
    pavise = [rect(4, 70, 30, 58, WOOD.dark, 6), rect(8, 74, 22, 54, TEAM.base, 4), rect(16, 74, 6, 54, GOLD.base, 2)]
    return holding("plate", "helm", (86, 96), crossbow((64, 118), (106, 66), span=32, heavy=True), behind=pavise)


@icon("janissary", "units")
def janissary():
    return holding("kaftan", "bork", (82, 104), gun((70, 124), (120, 20)))


@icon("rifleman", "units")
def rifleman():
    return holding("coat", "shako", (82, 104), gun((72, 126), (116, 24), bayonet=True))


# --- Riders -----------------------------------------------------------------------------------------

def lance(butt=(40, 80), tip=(118, 14), pennant=TEAM, tassel=None):
    parts = [line([butt, along(butt, tip, 0.9)], WOOD.base, 5),
             poly([along(butt, tip, 0.86, 4), tip, along(butt, tip, 0.86, -4)], STEEL.base, 2)]
    if pennant:
        a, b = along(butt, tip, 0.62), along(butt, tip, 0.82)
        parts.append(poly([a, b, (b[0] - 26, b[1] + 16), (a[0] - 14, a[1] + 6), (b[0] - 28, b[1] + 26)], pennant.base, 2))
    if tassel:
        a = along(butt, tip, 0.8)
        parts.append(shape(f"M {a[0] - 4},{a[1]} Q {a[0] - 16},{a[1] + 18} {a[0] - 10},{a[1] + 34} "
                           f"Q {a[0] - 2},{a[1] + 18} {a[0] + 4},{a[1]} Z", tassel.base))
    return parts


def mounted(wears, hat_kind, weapon, gait="stand", barding=None, cloth=None, hand=(76, 62), behind=None):
    """A rider on a horse, its right hand at `hand` holding `weapon`."""
    person, sleeve, _ = rider(wears, hat_kind)
    return [behind or [], horse(gait=gait, barding=barding, cloth=cloth), person,
            line([(70, 56), hand], sleeve, 8), weapon, circle(hand[0], hand[1], 4.5, SKIN.base)]


@icon("scout", "riders")
def scout():
    cloak = shape("M 52,52 Q 30,50 14,64 Q 30,62 34,74 Q 44,60 56,60 Z", TEAM.dark)
    return mounted("leather", "bare", [], gait="gallop", behind=cloak, hand=(74, 66))


@icon("light_cavalry", "riders")
def light_cavalry():
    return mounted("tunic", "helm", lance())


@icon("cavalry_company", "riders")
def cavalry_company():
    flag = banner(40, 2, bottom=74, fly=30, deep=24)
    return mounted("mail", "kettle", lance(), behind=flag)


@icon("elite_light_cavalry", "riders")
def elite_light_cavalry():
    return mounted("plate", "plumed_helm", lance(pennant=GOLD), cloth=TEAM)


@icon("heavy_cavalry", "riders")
def heavy_cavalry():
    return mounted("mail", "great_helm", sword((78, 60), 30, length=40, broad=6), cloth=TEAM, hand=(78, 60))


@icon("armoured_cavalry", "riders")
def armoured_cavalry():
    return mounted("plate", "great_helm", sword((78, 60), 30, length=40, broad=6), barding=STEEL, hand=(78, 60))


@icon("royal_knight", "riders")
def royal_knight():
    return mounted("plate", "crowned_helm", lance(pennant=GOLD), cloth=TEAM)


@icon("cataphract", "riders")
def cataphract():
    return mounted("scale", "spangen", lance(pennant=None), barding=IRON)


@icon("keshik", "riders")
def keshik():
    return mounted("lamellar", "mongol", lance(pennant=None, tassel=CLOTH))


@icon("mangudai", "riders")
def mangudai():
    return mounted("lamellar", "mongol", bow(84, 6, 74, bend=14), gait="gallop", hand=(84, 44))


@icon("dragoon", "riders")
def dragoon():
    return mounted("coat", "shako", gun((46, 82), (116, 22)), hand=(74, 62))
