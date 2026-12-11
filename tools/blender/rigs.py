"""The shared skeletons: assets/source/rigs.blend with `rig_human`, `rig_horse` and `rig_mounted`,
and each siege engine's (`rig_ram`, `rig_mangonel`, `rig_cannon`); and the deer's (`rig_deer`),
which only the deer wears.

    blender --background --factory-startup --python tools/blender/rigs.py

Every common unit binds to one of these, so one set of animations drives them all (design document,
section 10). Bone names are a contract with the game's animation code: rename one and every clip
breaks. Joints sit on the blockouts' proportions (human 2.3 m, horse 1.95 m at the withers), and
each rig is saved next to its blockout so the fit can be checked by eye.

Attachment bones carry props and are never deformed: `prop.R` (weapon hand), `prop.L` (shield or
bow hand), `saddle` (where a rider's `root` goes).

A mounted unit is one skeleton, `rig_mounted`: the horse's bones, and the rider's — the human
skeleton without legs (a seated rider has none), named `rider.<bone>` — with `rider.root` under
`saddle`. One skeleton, so one glTF skin and one set of clips moves horse and rider together.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402

import blockout  # noqa: E402
import sov  # noqa: E402

OUT = sov.REPO / "assets/source/rigs.blend"

# (name, parent, head, tail). The figure faces -Y, so its left is +X: Blender's .L convention.
HUMAN = [
    ("root", None, (0, 0, 0), (0, 0.3, 0)),
    ("hips", "root", (0, 0, 1.0), (0, 0, 1.2)),
    ("spine", "hips", (0, 0, 1.2), (0, 0, 1.45)),
    ("chest", "spine", (0, 0, 1.45), (0, 0, 1.76)),
    ("neck", "chest", (0, 0, 1.76), (0, 0, 1.88)),
    ("head", "neck", (0, 0, 1.88), (0, 0, 2.28)),
]
for side, x in (("L", 1), ("R", -1)):
    HUMAN += [
        (f"upper_arm.{side}", "chest", (0.25 * x, 0, 1.72), (0.31 * x, 0, 1.4)),
        (f"forearm.{side}", f"upper_arm.{side}", (0.31 * x, 0, 1.4), (0.31 * x, -0.02, 1.08)),
        (f"hand.{side}", f"forearm.{side}", (0.31 * x, -0.02, 1.08), (0.31 * x, -0.04, 0.96)),
        (f"prop.{side}", f"hand.{side}", (0.31 * x, -0.04, 1.01), (0.31 * x, -0.25, 1.01)),
        (f"thigh.{side}", "hips", (0.11 * x, 0, 1.0), (0.11 * x, -0.02, 0.52)),
        (f"shin.{side}", f"thigh.{side}", (0.11 * x, -0.02, 0.52), (0.11 * x, 0, 0.08)),
        (f"foot.{side}", f"shin.{side}", (0.11 * x, 0, 0.08), (0.11 * x, -0.18, 0.02)),
    ]

HORSE = [
    ("root", None, (0, 0, 0), (0, 0.4, 0)),
    ("pelvis", "root", (0, 0.75, 1.6), (0, 0.4, 1.65)),
    ("spine", "pelvis", (0, 0.4, 1.65), (0, -0.2, 1.7)),
    ("chest", "spine", (0, -0.2, 1.7), (0, -0.75, 1.75)),
    ("saddle", "spine", (0, 0.05, 1.95), (0, 0.05, 2.2)),
    ("neck", "chest", (0, -0.8, 1.8), (0, -1.2, 2.35)),
    ("head", "neck", (0, -1.2, 2.35), (0, -1.65, 2.3)),
    ("tail", "pelvis", (0, 0.95, 1.7), (0, 1.25, 1.15)),
]
for side, x in (("L", 1), ("R", -1)):
    for leg, y in (("front", -0.68), ("hind", 0.72)):
        HORSE += [
            (f"{leg}_upper.{side}", "chest" if leg == "front" else "pelvis", (0.18 * x, y, 1.3), (0.18 * x, y, 0.75)),
            (f"{leg}_lower.{side}", f"{leg}_upper.{side}", (0.18 * x, y, 0.75), (0.18 * x, y, 0.15)),
            (f"{leg}_hoof.{side}", f"{leg}_lower.{side}", (0.18 * x, y, 0.15), (0.18 * x, y - 0.1, 0.0)),
        ]

#: The deer (a resource node that lives, src/sim/animal.rs), on its own proportions (nodes.py's
#: deer, 1.3x a red deer): its body, a neck and head that lower to graze, a tail that flicks, and
#: four rigid legs, each turning whole at the shoulder or hip — named as the horse's, so a leg
#: swings as a horse's does.
DEER = [
    ("root", None, (0, 0, 0), (0, 0.4, 0)),
    ("spine", "root", (0, 0.62, 1.25), (0, -0.55, 1.3)),
    ("neck", "spine", (0, -0.55, 1.35), (0, -0.9, 1.9)),
    ("head", "neck", (0, -0.9, 1.9), (0, -1.25, 1.95)),
    ("tail", "spine", (0, 0.6, 1.47), (0, 0.76, 1.3)),
]
for side, x in (("L", 1), ("R", -1)):
    for leg, y in (("front", -0.48), ("hind", 0.5)):
        DEER.append((f"{leg}_upper.{side}", "spine", (0.13 * x, y, 1.05), (0.13 * x, y, 0.0)))

#: Leg bones a seated rider does not have.
_LEGS = ("thigh.", "shin.", "foot.")


def _raised(p):
    return (p[0], p[1], p[2] + sov.RIDER_LIFT)


MOUNTED = HORSE + [
    (f"rider.{name}", "saddle" if parent is None else f"rider.{parent}", _raised(head), _raised(tail))
    for name, parent, head, tail in HUMAN
    if not name.startswith(_LEGS)
]



def _siege(engine):
    """A siege engine's skeleton: `frame` on the `root`, an `axle.<name>` across each of its axles
    (pointing along +X, so a wheel rolls about the bone's own Y), and its `arm` from where it
    turns. The joints are the model's (blockout.SIEGE_JOINTS); the names are every engine's."""
    joints = blockout.SIEGE_JOINTS[engine]
    bones = [("root", None, (0, 0, 0), (0, 0.4, 0)), ("frame", "root", (0, 0, 0.5), (0, 0, 1.0))]
    for axle, (y, z) in joints["axles"].items():
        bones.append((f"axle.{axle}", "frame", (-0.9, y, z), (0.9, y, z)))
    pivot, end = joints["arm"]
    bones.append(("arm", "frame", pivot, end))
    if engine == "ram":  # the log, level on its two ropes: pointing as the ropes do, so the same
        # turn of its own undoes theirs
        bones.append(("arm.tip", "arm", end, (end[0], end[1], end[2] - 0.3)))
    return bones


def _ship(name):
    """A ship's skeleton: `hull` on the `root`; a `mast.<i>` up each mast from its foot, its sails
    and flag on it; an `oar.<L|R>.<i>` out along each oar from its oarlock (L to the ship's left,
    +X: she faces -Y). The joints are the model's (blockout.SHIP_MASTS, blockout.oarlocks)."""
    deck = blockout.ship_deck(name)
    bones = [("root", None, (0, 0, 0), (0, 0.4, 0)), ("hull", "root", (0, 0, 0), (0, 0, 0.6))]
    for i, (x, foot, _) in enumerate(blockout.SHIP_MASTS[name]):
        bx, by, _ = blockout.to_world((x, 0, 0))
        bones.append((f"mast.{i}", "hull", (bx, by, deck + foot), (bx, by, deck + foot + 1.0)))
    for k, (_, side, pivot) in enumerate(blockout.oarlocks(name)):
        head = blockout.to_world(pivot)
        bones.append((f"oar.{'L' if side > 0 else 'R'}.{k // 2}", "hull", head, (head[0] + side, head[1], head[2])))
    return bones


#: ship -> its skeleton.
SHIP = {name: _ship(name) for name in blockout.SHIPS}

#: engine -> its skeleton.
SIEGE = {engine: _siege(engine) for engine in blockout.SIEGE_JOINTS}

#: rig kind (export_glb.py's --rig) -> (armature name, bones).
RIGS = {
    "human": (sov.HUMAN_RIG, HUMAN),
    "horse": (sov.HORSE_RIG, HORSE),
    "mounted": (sov.MOUNTED_RIG, MOUNTED),
    "deer": ("rig_deer", DEER),
    **{engine: (f"rig_{engine}", bones) for engine, bones in SIEGE.items()},
    **{ship: (f"rig_{ship}", bones) for ship, bones in SHIP.items()},
}


def deforms(bone: str) -> bool:
    """Whether a bone moves vertices: attachment bones and the roots do not."""
    base = bone.removeprefix("rider.")
    return not (base.startswith("prop.") or base in ("root", "saddle"))


def armature(name, bones, x_offset):
    data = bpy.data.armatures.new(name)
    obj = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = (x_offset, 0, 0)
    obj.show_in_front = True
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.mode_set(mode="EDIT")
    edit = {}
    for bone, parent, head, tail in bones:
        b = data.edit_bones.new(bone)
        b.head, b.tail = head, tail
        if parent:
            b.parent = edit[parent]
            b.use_connect = tuple(edit[parent].tail) == tuple(b.head)
        b.use_deform = deforms(bone)
        edit[bone] = b
    bpy.ops.object.mode_set(mode="OBJECT")
    return obj


def main():
    sov.reset_scene()
    human = armature(sov.HUMAN_RIG, HUMAN, 0.0)
    horse = armature(sov.HORSE_RIG, HORSE, 4.0)
    mounted = armature(sov.MOUNTED_RIG, MOUNTED, 8.0)
    # Blockouts beside them, for fitting by eye.
    villager = blockout.build_unit("villager")
    villager.location = human.location
    villager.display_type = "WIRE"
    steed = blockout.build_unit("scout")
    steed.location = horse.location
    steed.display_type = "WIRE"
    cavalry = blockout.build_unit("light_cavalry")
    cavalry.location = mounted.location
    cavalry.display_type = "WIRE"
    engines = []
    for k, engine in enumerate(SIEGE):
        rig = armature(RIGS[engine][0], SIEGE[engine], 12.0 + 4.0 * k)
        model = blockout.build_unit(engine)
        model.location = rig.location
        model.display_type = "WIRE"
        engines.append(rig)
    sov.save(OUT)
    for rig in (human, horse, mounted, *engines):
        print(f"{rig.name}: {len(rig.data.bones)} bones — {', '.join(b.name for b in rig.data.bones)}")


if __name__ == "__main__":
    main()
