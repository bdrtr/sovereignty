"""The nations' own soldiers and super units (design document, section 6): eight models, each one
nation's, on the shared skeletons and clips.

- **Janissary** (Ottomans): the tall white *börk* with its flap hanging behind and the gilded spoon
  sheath at its front, a kaftan in the owner's colour over an ochre sash, a long musket.
- **Mangudai** (Mongols): a horse archer in a fur-brimmed hat and a *deel* in the owner's colour, a
  short recurved bow, a quiver at the saddle; it shoots from the saddle (animations.MOUNTED_SHOOT).
- **Cataphract** (Byzantium): horse and rider in steel scale to the hooves, a mail aventail, the
  long *kontos* with a pennon in the owner's colour.
- **Longbowman** (England): a kettle hat, a tunic in the owner's colour, a bow as tall as himself.
- **Şahi cannon** (Ottomans): a great bronze gun on the cannon's carriage, its barrel half again
  as long and ringed, shot stacked on the trail.
- **Keshik** (Mongols): the guard in red lamellar on a barded horse, a horsetail plume on the
  helmet and a *tug* on the lance.
- **Greek fire siphon** (Byzantium): a bronze tank, its pump and a lion-mouthed nozzle on a wheeled
  carriage behind a mantlet in the owner's colour; the nozzle is the cannon's barrel bone.
- **Royal knight** (England): a great helm crowned in gold, plate, a shield and a caparison in the
  owner's colour barred with gold.

    blender --background --factory-startup --python tools/blender/units_special.py -- [name ...]

builds each through the whole pipeline (build_models.build_one: skinned, animated, checked,
exported) into assets/models/<nation>/, where the game finds it for that nation's owner, and renders
them side by side (docs/art/special-units.png). Exits 1 if any fails.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import blockout  # noqa: E402
import build_models  # noqa: E402
import sov  # noqa: E402
from blockout import PLAYER, Builder, horse, human, rider  # noqa: E402

STEEL = "steel"
IRON = "iron"
GOLD = "gold_trim"
WHITE = "whitewash"
WOOD = "raw_wood"
DARK = "dark_timber"

#: A seated rider's crown, where a rider's helmet sits (blockout.rider).
RIDER_HEAD = 3.15
#: A standing figure's.
HEAD = 2.2


# --- the nations' own soldiers ---------------------------------------------------------------------

def janissary(b):
    human(b, tunic=PLAYER, legs="painted_timber")
    with b.bone("hips"):
        b.cylinder(0.32, 0.75, (0, 0, 0.72), PLAYER, top=0.27, segments=8)  # the kaftan's skirt
        b.box((0.5, 0.3, 0.14), (0, 0, 1.02), "ottoman_ochre")  # sash
    with b.bone("head"):
        b.cylinder(0.2, 0.62, (0, 0.02, HEAD + 0.24), WHITE, segments=8, top=0.15)  # the börk
        b.box((0.26, 0.05, 0.75), (0, 0.17, HEAD + 0.05), WHITE, rot=(12, 0, 0))  # its flap behind
        b.box((0.07, 0.06, 0.3), (0, -0.2, HEAD + 0.2), GOLD)  # the spoon sheath
    with b.bone("hand.L"):  # the musket held out, its muzzle forward
        b.box((0.07, 1.5, 0.07), (0.3, -0.55, 1.1), IRON)
        b.box((0.1, 0.6, 0.14), (0.3, 0.1, 1.06), "painted_timber")  # stock
    with b.bone("spine"):
        b.cylinder(0.07, 0.25, (0.2, 0.18, 1.2), GOLD, rot=(0, 30, 0))  # powder flask


def mangudai(b):
    horse(b, coat="horse_grey")
    rider(b, tunic=PLAYER)
    with b.bone("rider.head"):
        b.cylinder(0.2, 0.32, (0, 0, RIDER_HEAD + 0.1), "mongol_red", segments=6, top=0.06)  # hat
        b.cylinder(0.25, 0.12, (0, 0, RIDER_HEAD - 0.04), "rawhide", segments=8)  # fur brim
    with b.bone("rider.hand.L"):  # a short recurved bow: five staves, the tips turned back
        for a in (-60, -30, 0, 30, 60):
            r = math.radians(a)
            b.box((0.07, 0.07, 0.45), (0.42, -0.12 - 0.3 * (math.cos(r) - 1), 2.05 + 0.85 * math.sin(r)), "rawhide", rot=(-a, 0, 0))
    with b.bone("spine"):
        b.cylinder(0.1, 0.6, (0.42, 0.45, 1.85), "rawhide", rot=(-30, 0, 0))  # quiver at the saddle
        b.box((0.66, 0.6, 0.08), (0, 0.15, 1.95), "mongol_blue")  # saddle cloth


def cataphract(b):
    horse(b)
    with b.bone("spine"):
        b.box((0.82, 2.15, 0.55), (0, 0.05, 1.62), STEEL)  # scale barding over the back and flanks
        b.box((0.84, 2.17, 0.5), (0, 0.05, 1.12), PLAYER)  # the cloth skirt below it, to the knees
    with b.bone("neck"):
        b.box((0.4, 0.45, 0.95), (0, -0.98, 2.0), STEEL, rot=(35, 0, 0))
    with b.bone("head"):
        b.box((0.3, 0.55, 0.22), (0, -1.38, 2.4), STEEL)  # chamfron
    rider(b, tunic=PLAYER)
    with b.bone("rider.spine"):
        b.box((0.5, 0.3, 0.5), (0, 0, 2.55), STEEL)  # scale over the chest
    with b.bone("rider.head"):
        b.cylinder(0.22, 0.34, (0, 0, RIDER_HEAD + 0.04), STEEL, segments=8, top=0.05)
        b.box((0.42, 0.42, 0.28), (0, 0.02, RIDER_HEAD - 0.2), IRON)  # mail aventail
    with b.bone("rider.spine"):
        b.box((0.5, 0.06, 0.7), (0, 0.2, 2.35), "imperial_purple")  # cloak
    with b.bone("rider.upper_arm.R"):  # the kontos, rigid with the arm, a pennon below its head
        b.cylinder(0.04, 4.0, (-0.38, -1.4, 2.45), WOOD, rot=(80, 0, 0))
        b.box((0.03, 0.45, 0.3), (-0.38, -2.9, 2.55), PLAYER)


def longbowman(b):
    human(b, tunic=PLAYER, legs="oak_frame")
    with b.bone("head"):
        b.cylinder(0.32, 0.04, (0, 0, HEAD + 0.02), STEEL, segments=8)  # the kettle hat's brim
        b.cylinder(0.2, 0.2, (0, 0, HEAD + 0.12), STEEL, segments=8, top=0.12)
    with b.bone("hips"):
        b.box((0.48, 0.28, 0.12), (0, 0, 1.0), "oak_frame")  # belt
    # A bow as tall as he is, gripped at its middle by the left hand as the archer's.
    with b.bone("hand.L"):
        for i in range(7):
            a = math.radians(-60 + i * 20)
            b.box((0.06, 0.06, 0.36), (0.4, -0.12 - 0.45 * (math.cos(a) - 1), 1.1 + 1.0 * math.sin(a)), WOOD, rot=(-math.degrees(a), 0, 0))
    with b.bone("spine"):
        b.cylinder(0.1, 0.75, (0.14, 0.2, 1.55), "oak_frame", rot=(-15, 0, 0))  # quiver
        for x in (0.1, 0.18):
            b.box((0.04, 0.04, 0.2), (x, 0.26, 2.0), WHITE, rot=(-15, 0, 0))  # fletchings


# --- the super units -------------------------------------------------------------------------------

def shahi_cannon(b):
    blockout._wheels(b, "cannon", 0.7, 0.6, tyre=True)
    with b.bone("frame"):
        b.box((1.44, 0.18, 0.18), (0, -0.75, 0.6), DARK)  # axle tree
        for x in (-0.3, 0.3):
            b.box((0.12, 1.45, 0.5), (x, -0.6, 0.86), PLAYER)  # cheeks
        b.box((0.5, 1.9, 0.26), (0, 0.1, 0.42), PLAYER, rot=(-16, 0, 0))  # the trail
        b.box((0.54, 0.12, 0.26), (0, 1.02, 0.13), IRON)  # its spade, on the ground
        for x, y, z in ((-0.15, 0.35, 0.7), (0.15, 0.35, 0.7), (0.0, 0.42, 0.95)):
            b.ball(0.16, (x, y, z), "grey_ashlar")  # stone shot
    pivot = blockout.SIEGE_JOINTS["cannon"]["arm"][0]
    with b.bone("arm"):  # a long bronze barrel, ringed, a flared muzzle
        b.cylinder(0.3, 3.4, (0, -1.6, pivot[2]), GOLD, rot=(90, 0, 0), segments=10, top=0.24)
        b.cylinder(0.3, 0.3, (0, -3.4, pivot[2]), GOLD, rot=(90, 0, 0), segments=10, top=0.34)
        for y in (-2.6, -1.4, -0.3):
            b.cylinder(0.31, 0.12, (0, y, pivot[2]), "ottoman_ochre", rot=(90, 0, 0), segments=10, caps=False)
        b.ball(0.15, (0, 0.18, pivot[2]), GOLD)  # the cascabel
        b.cylinder(0.08, 0.72, pivot, IRON, rot=(0, 90, 0), segments=6)  # trunnions


def keshik(b):
    horse(b, coat="horse_bay")
    with b.bone("spine"):
        b.box((0.8, 1.0, 0.9), (0, -0.45, 1.45), "mongol_red")  # lamellar over the chest and shoulders
        b.box((0.66, 1.0, 0.6), (0, 0.55, 1.55), PLAYER)  # a cloth over the hindquarters
    with b.bone("neck"):
        b.box((0.38, 0.4, 0.8), (0, -0.98, 2.0), "mongol_red", rot=(35, 0, 0))
    rider(b, tunic=PLAYER)
    with b.bone("rider.spine"):
        b.box((0.5, 0.3, 0.5), (0, 0, 2.55), "mongol_red")  # lamellar over the chest
    with b.bone("rider.head"):
        b.cylinder(0.22, 0.32, (0, 0, RIDER_HEAD + 0.04), STEEL, segments=8, top=0.04)
        b.cylinder(0.06, 0.5, (0, 0.05, RIDER_HEAD + 0.4), "horsehair", segments=5, top=0.01)  # plume
        b.cylinder(0.26, 0.08, (0, 0, RIDER_HEAD - 0.1), "rawhide", segments=8)  # fur trim
    with b.bone("rider.spine"):
        b.box((0.5, 0.06, 0.8), (0, 0.2, 2.35), PLAYER)  # cloak
    with b.bone("rider.upper_arm.R"):  # the lance, a horsetail tug under its head
        b.cylinder(0.04, 3.4, (-0.38, -1.2, 2.45), WOOD, rot=(80, 0, 0))
        b.cylinder(0.1, 0.4, (-0.38, -2.55, 2.68), "horsehair", rot=(80, 0, 0), segments=5, top=0.03)


def greek_fire_siphon(b):
    blockout._wheels(b, "cannon", 0.7, 0.6, tyre=True)
    with b.bone("frame"):
        b.box((1.44, 0.18, 0.18), (0, -0.75, 0.6), DARK)  # axle tree
        b.box((1.2, 2.2, 0.16), (0, 0.15, 0.85), WOOD)  # the bed
        for x in (-0.62, 0.62):
            b.box((0.06, 2.2, 0.45), (x, 0.15, 1.1), PLAYER)  # side boards
            b.box((0.12, 0.12, 0.85), (x * 0.8, 0.8, 0.43), DARK)  # the rear legs, on the ground
        b.cylinder(0.45, 1.0, (0, 0.55, 1.45), GOLD, segments=10)  # the bronze tank
        b.dome(0.45, (0, 0.55, 1.95), GOLD, segments=10, rings=2, rise=0.25)
        b.box((0.08, 0.08, 1.0), (0.4, 0.95, 1.55), IRON)  # the pump's post
        b.box((0.06, 1.1, 0.06), (0.4, 0.55, 2.05), DARK, rot=(-12, 0, 0))  # its handle
        b.box((1.4, 0.1, 1.2), (0, -1.15, 1.35), PLAYER)  # mantlet
        b.box((1.44, 0.12, 0.12), (0, -1.15, 1.95), GOLD)
    pivot = blockout.SIEGE_JOINTS["cannon"]["arm"][0]
    with b.bone("arm"):  # the nozzle, through the mantlet, a lion's head at its mouth
        b.cylinder(0.09, 1.9, (0, -1.0, pivot[2] + 0.3), GOLD, rot=(90, 0, 0), segments=8)
        b.box((0.3, 0.32, 0.3), (0, -2.0, pivot[2] + 0.3), GOLD)
        b.box((0.16, 0.06, 0.1), (0, -2.17, pivot[2] + 0.27), DARK)  # its mouth


def royal_knight(b):
    horse(b, coat="horse_grey")
    with b.bone("spine"):
        b.box((0.84, 2.15, 1.0), (0, 0.05, 1.35), PLAYER)  # caparison
        for y in (-0.6, 0.05, 0.7):
            b.box((0.86, 0.14, 1.02), (0, y, 1.35), GOLD)  # its gold bars
    with b.bone("head"):
        b.box((0.3, 0.5, 0.24), (0, -1.36, 2.4), STEEL)  # chamfron
    rider(b, tunic=STEEL)
    with b.bone("rider.head"):
        b.cylinder(0.21, 0.4, (0, 0, RIDER_HEAD + 0.02), STEEL, segments=8)  # the great helm
        b.box((0.3, 0.05, 0.05), (0, -0.21, RIDER_HEAD + 0.02), DARK)  # its eye slit
        b.cylinder(0.17, 0.1, (0, 0, RIDER_HEAD + 0.27), GOLD, segments=8, caps=False)  # crown
    with b.bone("rider.upper_arm.L"):
        b.box((0.07, 0.55, 0.75), (0.4, -0.1, 2.5), PLAYER)  # shield
        b.box((0.08, 0.12, 0.76), (0.41, -0.1, 2.5), GOLD)
    with b.bone("rider.upper_arm.R"):  # the lance
        b.cylinder(0.045, 3.8, (-0.38, -1.35, 2.45), WOOD, rot=(80, 0, 0))


#: name -> (builder, nation): whose atlas it samples and whose folder it goes in.
SPECIAL = {
    "janissary": (janissary, "ottoman"),
    "mangudai": (mangudai, "mongol"),
    "cataphract": (cataphract, "byzantine"),
    "longbowman": (longbowman, "england"),
    "shahi_cannon": (shahi_cannon, "ottoman"),
    "keshik": (keshik, "mongol"),
    "greek_fire_siphon": (greek_fire_siphon, "byzantine"),
    "royal_knight": (royal_knight, "england"),
}


def build(name: str):
    make, nation = SPECIAL[name]
    b = Builder(nation)
    make(b)
    return b.to_object(name)


def render(names, out: Path):
    """The eight side by side. A file holds one `atlas` material (blockout.atlas_material), and
    these sample four nations' atlases: each gets its own copy, pinned to its nation's."""
    import atlas
    import bpy
    import sheet

    scene = sov.reset_scene()
    objs = []
    for name in names:
        obj = build(name)
        mat = obj.data.materials[0].copy()
        mat.name = f"atlas_{SPECIAL[name][1]}_sheet"
        for node in mat.node_tree.nodes:
            if node.type == "TEX_IMAGE":
                node.image = bpy.data.images.load(str(atlas.out(SPECIAL[name][1])), check_existing=True)
        obj.data.materials[0] = mat
        objs.append(obj)
    sheet.render_sheet(scene, objs, out, per_row=4)


def main():
    names = sov.args() or list(SPECIAL)
    prints = build_models.footprints()
    failed = [n for n in names if not build_models.build_one(n, prints, make=build, folder=SPECIAL[n][1], kind="unit")]
    render(names, sov.REPO / "docs/art/special-units.png")
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
