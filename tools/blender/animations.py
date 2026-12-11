"""Unit animations v0, on the shared skeletons (rigs.py).

    blender --background --factory-startup --python tools/blender/animations.py -- [unit ...]

Run as a script it renders a filmstrip per unit — a row per clip, six poses across it — to
docs/art/<unit>-animations.png, for looking at. `build_models.py` uses `skin` and `animate` to put
each unit's clips into its .glb. With `--motion` it writes instead what the game needs to play the
clips in step with the match (`assets/models/motion.ron`, [`motion`]):

    blender --background --factory-startup --python tools/blender/animations.py -- --motion

| unit | skeleton | clips |
|---|---|---|
| villager | human | idle, walk, death; its work: chop, mine, farm, gather, butcher, build, carry |
| militia | human | idle, walk, death, attack (a spear thrust) |
| archer | human | idle, walk, death, attack (draw and loose) |
| light_cavalry | mounted | idle, walk (a trot), death (the horse goes over), attack (the rider's spear) |
| scout | mounted | the light cavalry's, but attack: a blow of the fist (it carries no spear) |
| deer (a node that lives) | deer | idle (grazing), walk, run (a bound), death (it goes over) |

A clip is data: for each bone, keys of (frame, (x, y, z)) rotations in degrees in the bone's own
space, and keys of (frame, (x, y, z)) offsets of the whole body (the `root` bone, whose axes are
the world's). Limbs point down their own Y, so a turn about X swings one forward or back. Clips
loop, the last key repeating the first, except [`ONE_SHOT`] ones (death), which end where they
stop. The blockouts are rigid parts (a leg turns whole at the hip), so these are the motions a grey
box can show: swinging, bending, bobbing, falling. 24 frames a second.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402

import blockout  # noqa: E402
import rigs  # noqa: E402
import sov  # noqa: E402

FPS = 24

#: Swings a thigh or an arm forward (toward -Y, where the figure faces) for a positive angle.
FORWARD = -1.0


def swing(*keys):
    """Keys of a forward swing about X: (frame, degrees forward)."""
    return [(f, (FORWARD * a, 0.0, 0.0)) for f, a in keys]


def bend(*keys):
    """Keys of a forward bend of the spine about X: (frame, degrees forward)."""
    return [(f, (-FORWARD * a, 0.0, 0.0)) for f, a in keys]


def turn(axis, *keys):
    """Keys of a turn about one axis (0 = X, 1 = Y, 2 = Z) of the bone: (frame, degrees)."""
    return [(f, tuple(a if i == axis else 0.0 for i in range(3))) for f, a in keys]


def lift(*keys):
    """Body offsets straight up: (frame, metres)."""
    return [(f, (0.0, 0.0, dz)) for f, dz in keys]


#: Clips that play once and hold their last pose; the rest loop.
ONE_SHOT = ("death",)

# --- people ---------------------------------------------------------------------------------------

#: name -> (frames, {bone: rotation keys}, body offset keys)
HUMAN = {
    # Standing, breathing: a slight rise of the chest.
    "idle": (48, {"spine": bend((0, 0), (24, -2), (48, 0)), "upper_arm.L": swing((0, 0), (24, 2), (48, 0)),
                  "upper_arm.R": swing((0, 0), (24, 2), (48, 0))}, []),
    # One stride of each leg; arms against the legs; the body dips as each foot lands.
    "walk": (24, {
        "thigh.L": swing((0, 25), (12, -25), (24, 25)),
        "thigh.R": swing((0, -25), (12, 25), (24, -25)),
        "upper_arm.L": swing((0, -20), (12, 20), (24, -20)),
        "upper_arm.R": swing((0, 20), (12, -20), (24, 20)),
    }, lift((0, 0.0), (6, -0.05), (12, 0.0), (18, -0.05), (24, 0.0))),
    # Struck: a stagger forward, then over backwards, arms thrown up; a small bounce on the ground.
    # Raised as it lands, so the body lies on the ground rather than half in it.
    "death": (24, {
        "root": bend((0, 0), (5, 8), (16, -88), (19, -83), (24, -86)),
        "spine": bend((0, 0), (5, 15), (16, -5), (24, 0)),
        "upper_arm.L": swing((0, 0), (8, 70), (16, 110), (24, 95)),
        "upper_arm.R": swing((0, 0), (8, 60), (16, 120), (24, 100)),
        "thigh.L": swing((0, 0), (16, 20), (24, 15)),
    }, lift((0, 0.0), (16, 0.14), (24, 0.14))),
}

#: A villager's work.
VILLAGER = {
    # The axe goes up over the head and comes down into the trunk; the body leans into the blow.
    "chop": (24, {
        "upper_arm.R": swing((0, 30), (9, 165), (12, 170), (16, 40), (20, 30), (24, 30)),
        "upper_arm.L": swing((0, 30), (9, 120), (12, 125), (16, 45), (24, 30)),
        "spine": bend((0, 5), (9, -8), (16, 15), (24, 5)),
    }, []),
    # Bent over a bush, picking with one hand and then the other.
    "gather": (32, {
        "spine": bend((0, 35), (16, 40), (32, 35)),
        "upper_arm.L": swing((0, 60), (8, 85), (16, 60), (32, 60)),
        "upper_arm.R": swing((0, 60), (16, 60), (24, 85), (32, 60)),
    }, lift((0, -0.06), (16, -0.08), (32, -0.06))),
    # Crouched over the work, hammering with the right arm while the left holds the piece.
    "build": (16, {
        "spine": bend((0, 18), (16, 18)),
        "upper_arm.R": swing((0, 110), (6, 35), (8, 30), (16, 110)),
        "upper_arm.L": swing((0, 55), (16, 55)),
    }, lift((0, -0.08), (16, -0.08))),
    # At a mine face: both arms high over the head, the tool driven down to the ground in front
    # with the whole back, a pause where it bites, and up again. Lower and harder than the chop.
    "mine": (24, {
        "upper_arm.R": swing((0, 40), (9, 160), (12, 165), (15, 15), (19, 20), (24, 40)),
        "upper_arm.L": swing((0, 35), (9, 135), (12, 140), (15, 25), (19, 25), (24, 35)),
        "spine": bend((0, 15), (9, -10), (15, 42), (19, 40), (24, 15)),
        "thigh.L": swing((0, 15), (24, 15)),
        "thigh.R": swing((0, -10), (24, -10)),
    }, lift((0, 0.0), (9, 0.03), (15, -0.12), (19, -0.12), (24, 0.0))),
    # Hoeing a field: bent forward, both arms reaching out and pulling back toward the feet, the
    # body rocking forward with the reach; slow and even.
    "farm": (32, {
        "spine": bend((0, 30), (12, 38), (24, 22), (32, 30)),
        "upper_arm.R": swing((0, 80), (12, 105), (24, 50), (32, 80)),
        "upper_arm.L": swing((0, 75), (12, 100), (24, 45), (32, 75)),
        "thigh.L": swing((0, 20), (32, 20)),
        "thigh.R": swing((0, -15), (32, -15)),
    }, [(0, (0, 0, 0)), (12, (0, -0.08, -0.03)), (24, (0, 0.05, 0)), (32, (0, 0, 0))]),
    # Over a carcass on a wide stance, bent low, both hands working together in short cuts.
    "butcher": (20, {
        "spine": bend((0, 55), (10, 58), (20, 55)),
        "upper_arm.R": swing((0, 95), (5, 115), (10, 95), (15, 115), (20, 95)),
        "upper_arm.L": swing((0, 85), (5, 80), (10, 85), (15, 80), (20, 85)),
        "thigh.L": swing((0, 30), (20, 30)),
        "thigh.R": swing((0, -25), (20, -25)),
    }, lift((0, -0.14), (20, -0.14))),
    # A blow struck down at what is before it (a deer it has run down, or a foe): the right arm up
    # over the shoulder and brought down hard, the body lunging into it, the feet planted.
    "attack": (24, {
        "upper_arm.R": swing((0, 0), (7, 150), (12, 45), (16, 45), (24, 0)),
        "upper_arm.L": swing((0, 0), (7, 20), (12, 35), (24, 0)),
        "spine": bend((0, 0), (7, -8), (12, 25), (16, 25), (24, 0)),
        "thigh.L": swing((0, 0), (12, 30), (24, 0)),
        "thigh.R": swing((0, 0), (12, -15), (24, 0)),
    }, [(0, (0, 0, 0)), (12, (0, -0.2, -0.05)), (16, (0, -0.2, -0.05)), (24, (0, 0, 0))]),
    # Walking with a load held in front against the chest: the arms do not swing, the back leans
    # a little against the weight, shorter strides.
    "carry": (24, {
        "thigh.L": swing((0, 20), (12, -20), (24, 20)),
        "thigh.R": swing((0, -20), (12, 20), (24, -20)),
        "upper_arm.L": swing((0, 55), (6, 52), (12, 55), (18, 52), (24, 55)),
        "upper_arm.R": swing((0, 55), (6, 52), (12, 55), (18, 52), (24, 55)),
        "spine": bend((0, -5), (24, -5)),
    }, lift((0, 0.0), (6, -0.04), (12, 0.0), (18, -0.04), (24, 0.0))),
}


def steady_right_arm(clips):
    """`clips` with the right arm's swing in idle and walk cut to a quarter: a spear held upright
    in it would wave its tip a metre about."""
    out = dict(clips)
    for name in ("idle", "walk"):
        frames, bones, body = out[name]
        bones = dict(bones)
        bones["upper_arm.R"] = [(f, (x / 4, y, z)) for f, (x, y, z) in bones["upper_arm.R"]]
        out[name] = (frames, bones, body)
    return out


#: A healer at work: the left hand held out over the hurt, rising and falling in a slow blessing,
#: the staff kept upright in the right (rigid with the arm, a swing would plant its foot ahead), the
#: head and back bowed toward them.
HEAL = (48, {
    "upper_arm.L": swing((0, 65), (24, 95), (48, 65)),
    "forearm.L": swing((0, 10), (24, 0), (48, 10)),
    "spine": bend((0, 6), (24, 10), (48, 6)),
    "head": bend((0, 10), (24, 4), (48, 10)),
}, [])

#: A standard bearer standing: the banner swayed slowly from side to side over the ranks, the
#: body leaning against its weight. The pole is rigid with the right arm, so the arm's sideways
#: turn (about its own Z) carries the banner a third of a metre each way at the top.
WAVE = (64, {
    "upper_arm.R": turn(2, (0, -5), (32, 5), (64, -5)),
    "spine": turn(2, (0, 2), (32, -2), (64, 2)),
    "upper_arm.L": swing((0, 0), (32, 2), (64, 0)),
}, [])

#: The spear is rigid with the right arm, so the arm swung back brings the point over and forward:
#: lowered at the ready, it drives forward with a lunge of the body and comes back.
THRUST = (24, {
    "upper_arm.R": swing((0, -75), (7, -70), (11, -100), (15, -100), (24, -75)),
    "upper_arm.L": swing((0, 30), (11, 45), (24, 30)),
    "spine": bend((0, 5), (7, -3), (11, 18), (15, 18), (24, 5)),
    "thigh.L": swing((0, 20), (11, 35), (24, 20)),
    "thigh.R": swing((0, -10), (11, -20), (24, -10)),
}, [(0, (0, 0, 0)), (7, (0, 0.12, 0)), (11, (0, -0.3, 0)), (15, (0, -0.3, 0)), (24, (0, 0, 0))])

#: The bow arm up and forward (the hand turned back against it, so the bow stays upright), the
#: right hand drawn back to the chest, a hold, the loose — the right arm springs forward — and the
#: draw again.
SHOOT = (32, {
    "upper_arm.L": swing((0, 85), (32, 85)),
    "hand.L": swing((0, -85), (32, -85)),
    "upper_arm.R": swing((0, 85), (6, 85), (16, 55), (22, 55), (24, 95), (28, 90), (32, 85)),
    "spine": bend((0, 0), (16, -4), (22, -4), (24, 2), (32, 0)),
}, [])

#: A sword cut: the arm raised back over the shoulder, brought down and across in front, and back
#: to guard, the body turning into the blow.
SLASH = (24, {
    "upper_arm.R": swing((0, 20), (8, -120), (12, -120), (15, 40), (18, 50), (24, 20)),
    "upper_arm.L": swing((0, 25), (12, 35), (24, 25)),
    "spine": bend((0, 0), (8, -6), (15, 14), (18, 14), (24, 0)),
    "thigh.L": swing((0, 15), (15, 30), (24, 15)),
    "thigh.R": swing((0, -8), (15, -18), (24, -8)),
}, [(0, (0, 0, 0)), (15, (0, -0.15, 0)), (24, (0, 0, 0))])

# --- the mounted ----------------------------------------------------------------------------------

#: Horse and rider on one skeleton (rigs.MOUNTED). The horse's legs and the rider's arms point down,
#: so they swing like a person's.
MOUNTED = {
    # The horse lowers and raises its head and flicks its tail; the rider sits easy.
    "idle": (48, {
        "neck": bend((0, 0), (24, 6), (48, 0)),
        "tail": turn(2, (0, 0), (12, 12), (24, 0), (36, -12), (48, 0)),
        "rider.spine": bend((0, 0), (24, -2), (48, 0)),
    }, []),
    # A trot: the legs in diagonal pairs, the body rising over each; the rider rises with it.
    "walk": (24, {
        "front_upper.L": swing((0, 22), (12, -22), (24, 22)),
        "hind_upper.R": swing((0, 22), (12, -22), (24, 22)),
        "front_upper.R": swing((0, -22), (12, 22), (24, -22)),
        "hind_upper.L": swing((0, -22), (12, 22), (24, -22)),
        "neck": bend((0, 0), (6, 4), (12, 0), (18, 4), (24, 0)),
        "rider.spine": bend((0, 8), (6, 4), (12, 8), (18, 4), (24, 8)),
    }, lift((0, 0.0), (6, 0.07), (12, 0.0), (18, 0.07), (24, 0.0))),
    # The rider raises the spear and drives its point down and forward. It is rigid with the arm
    # and reaches above the shoulder, so the arm swings back for the point to come forward.
    # The horse tosses its head.
    "attack": (24, {
        "rider.upper_arm.R": swing((0, 0), (7, 15), (12, -65), (16, -65), (24, 0)),
        "rider.spine": bend((0, 0), (7, -6), (12, 16), (16, 16), (24, 0)),
        "neck": bend((0, 0), (10, -8), (16, 4), (24, 0)),
    }, []),
    # The horse goes over on its left side, legs folding; the rider goes with it. Raised as it
    # lands, so the body lies on the ground rather than in it.
    "death": (32, {
        "root": turn(1, (0, 0), (8, -6), (24, 88), (28, 84), (32, 86)),
        "front_upper.L": swing((0, 0), (24, 45), (32, 40)),
        "front_upper.R": swing((0, 0), (24, 30), (32, 25)),
        "hind_upper.L": swing((0, 0), (24, -30), (32, -25)),
        "hind_upper.R": swing((0, 0), (24, -40), (32, -35)),
        "neck": bend((0, 0), (24, -20), (32, -15)),
        "rider.upper_arm.L": swing((0, 0), (24, 100), (32, 90)),
        "rider.upper_arm.R": swing((0, 0), (24, 110), (32, 95)),
    }, lift((0, 0.0), (24, 0.3), (32, 0.3))),
}

#: A horse archer (the mangudai) shoots from the saddle: the rider's arms as the archer's (SHOOT).
MOUNTED_SHOOT = {
    **MOUNTED,
    "attack": (32, {
        "rider.upper_arm.L": swing((0, 85), (32, 85)),
        "rider.hand.L": swing((0, -85), (32, -85)),
        "rider.upper_arm.R": swing((0, 85), (6, 85), (16, 55), (22, 55), (24, 95), (28, 90), (32, 85)),
        "neck": bend((0, 0), (16, -4), (32, 0)),
    }, []),
}

#: A mounted unit with no spear (the scout) strikes with its fist: the arm swings forward.
SCOUT = {
    **MOUNTED,
    "attack": (24, {
        "rider.upper_arm.R": swing((0, 0), (7, -25), (12, 80), (16, 80), (24, 0)),
        "rider.spine": bend((0, 0), (7, -6), (12, 14), (16, 14), (24, 0)),
        "neck": bend((0, 0), (10, -8), (16, 4), (24, 0)),
    }, []),
}

#: The horse alone (the caravan's pack horse, rigs.HORSE): the mounted clips without a rider.
HORSE = {
    name: (frames, {b: keys for b, keys in bones.items() if not b.startswith("rider.")}, body)
    for name, (frames, bones, body) in MOUNTED.items()
    if name != "attack"
}

#: The ox standing at a store while its cart is emptied (3 s, the owner's unloading time): it leans
#: back on its haunches so the cart, rigid with its back, tips its load out behind; head down,
#: tail flicking; then up again.
UNLOAD = (72, {
    "spine": bend((0, 0), (18, -9), (54, -9), (72, 0)),
    "neck": bend((0, 0), (18, 14), (54, 14), (72, 0)),
    "hind_upper.L": swing((0, 0), (18, -10), (54, -10), (72, 0)),
    "hind_upper.R": swing((0, 0), (18, -10), (54, -10), (72, 0)),
    "tail": turn(2, (0, 0), (24, 14), (36, -14), (48, 14), (60, -10), (72, 0)),
}, lift((0, 0.0), (18, -0.06), (54, -0.06), (72, 0.0)))

# --- the deer (rigs.DEER) ---------------------------------------------------------------------------


def stride(frames, reach, phase, every=4):
    """Keys of a leg swinging forward and back `reach` degrees once over `frames`, starting
    `phase` of a cycle in (0 forward at its farthest): a key every `every` frames, the last as the
    first."""
    return swing(*[(f, reach * math.cos(2 * math.pi * (f / frames + phase))) for f in range(0, frames + 1, every)])


#: A deer grazes, walks, runs from a blow, and goes down (src/sim/animal.rs; the game picks the
#: clip by how it stands, src/view/models.rs).
DEER = {
    # Head down to the grass, three bites, a flick of the tail, up to look about, down again.
    "idle": (96, {
        "neck": bend((0, 118), (12, 126), (20, 118), (28, 126), (36, 118), (44, 126), (52, 118), (60, 20), (72, 15), (84, 20), (96, 118)),
        "head": bend((0, -30), (52, -30), (60, -5), (66, 5), (78, -8), (84, -5), (96, -30)),
        "tail": turn(2, (0, 0), (40, 0), (44, 20), (48, -20), (52, 0), (96, 0)),
    }, []),
    # A walk: each leg in turn (the left fore, the right hind, the right fore, the left hind), the
    # head nodding with the steps.
    "walk": (32, {
        "front_upper.L": stride(32, 18, 0.0),
        "hind_upper.R": stride(32, 18, 0.25),
        "front_upper.R": stride(32, 18, 0.5),
        "hind_upper.L": stride(32, 18, 0.75),
        "neck": bend((0, 0), (8, 5), (16, 0), (24, 5), (32, 0)),
    }, lift((0, 0.0), (8, 0.03), (16, 0.0), (24, 0.03), (32, 0.0))),
    # A bound: the forelegs reach together and the hind legs drive together, the body thrown up
    # off them, the neck stretched out ahead.
    "run": (16, {
        "front_upper.L": stride(16, 32, 0.0, every=2),
        "front_upper.R": stride(16, 32, 0.06, every=2),
        "hind_upper.L": stride(16, 26, 0.5, every=2),
        "hind_upper.R": stride(16, 26, 0.56, every=2),
        "neck": bend((0, -15), (8, -8), (16, -15)),
        "spine": bend((0, 4), (4, -4), (8, 4), (12, -4), (16, 4)),
    }, lift((0, 0.0), (4, 0.28), (8, 0.0), (12, 0.28), (16, 0.0))),
    # Struck down: the legs give, it goes over on its side, the head drops. Raised as it lands, so
    # the body lies on the ground rather than in it.
    "death": (24, {
        "root": turn(1, (0, 0), (6, -5), (16, 88), (20, 84), (24, 86)),
        "front_upper.L": swing((0, 0), (16, 40), (24, 35)),
        "front_upper.R": swing((0, 0), (16, 25), (24, 20)),
        "hind_upper.L": swing((0, 0), (16, -25), (24, -20)),
        "hind_upper.R": swing((0, 0), (16, -40), (24, -35)),
        "neck": bend((0, 0), (16, 30), (24, 25)),
        "head": bend((0, 0), (16, 20), (24, 15)),
    }, lift((0, 0.0), (8, -0.15), (16, 0.3), (24, 0.3))),
}

# --- siege engines (rigs.SIEGE) ---------------------------------------------------------------------


def roll(*frames):
    """A wheel turning forward a whole turn over `frames` (its first and last), in quarter turns:
    each key a quarter turn from the last, so the turn between keys is never ambiguous."""
    start, end = frames
    return turn(1, *((start + (end - start) * q // 4, 90.0 * q) for q in range(5)))


def back(*keys):
    """Body offsets straight back (+Y): (frame, metres)."""
    return [(f, (0.0, dy, 0.0)) for f, dy in keys]


#: Every engine's: standing, its frame settling a little; rolling, a wheel's turn a stride (a 0.4 m
#: wheel goes 2.5 m a turn: two seconds at a siege engine's pace), the frame pitching over the
#: ground; destroyed, it lurches and goes over on its left side, a wheel gone.
SIEGE = {
    "idle": (48, {"frame": bend((0, 0), (24, 0.5), (48, 0))}, []),
    "walk": (48, {
        "axle.front": roll(0, 48),
        "axle.back": roll(0, 48),
        "frame": bend((0, 0), (12, 1.2), (24, 0), (36, -1.2), (48, 0)),
    }, []),
    "death": (36, {
        "root": turn(1, (0, 0), (8, -5), (26, 24), (30, 21), (36, 22)),
        "frame": bend((0, 0), (26, 6), (36, 5)),
        "arm": turn(0, (0, 0), (26, -12), (36, -10)),
    }, []),
}

#: The ram: the log drawn back on its ropes and let swing into what is in front of it, once a strike
#: (3 s, its attack's interval). It hangs on two ropes, so it stays level: `arm.tip` turns it back
#: by what the ropes turn.
RAM_SWING = ((0, 0), (30, -24), (42, -26), (50, 20), (56, 15), (72, 0))
RAM = {
    **SIEGE,
    "attack": (72, {
        "arm": swing(*RAM_SWING),
        "arm.tip": swing(*((f, -a) for f, a in RAM_SWING)),
        "frame": bend((0, 0), (50, 0), (53, -1.5), (60, 0), (72, 0)),
    }, []),
}

#: The locomotive on the ram's skeleton: its wheels roll, its frame stays level (it runs on rails),
#: and it goes over as an engine does.
LOCOMOTIVE = {
    "idle": (48, {"frame": bend((0, 0), (48, 0))}, []),
    "walk": (48, {"axle.front": roll(0, 48), "axle.back": roll(0, 48)}, []),
    "death": SIEGE["death"],
}

#: The mangonel: the arm flung up against the padded beam, the shot gone, then wound back down by
#: the windlass, once a shot (6 s).
MANGONEL = {
    **SIEGE,
    "attack": (144, {
        "arm": turn(0, (0, 0), (6, 0), (12, 78), (16, 72), (40, 72), (130, 0), (144, 0)),
        "frame": bend((0, 0), (12, 0), (15, -2.5), (24, 0), (144, 0)),
    }, []),
}

#: The cannon: fired, it kicks back and its muzzle up, and is run forward again, once a shot (6 s).
#: One axle: the clips on the bones it has.
CANNON = {
    name: (frames, {b: k for b, k in bones.items() if b != "axle.back"}, body)
    for name, (frames, bones, body) in {
        **SIEGE,
        "attack": (144, {
            "arm": turn(0, (0, 0), (4, 0), (8, 7), (30, 2), (60, 0), (144, 0)),
            "axle.front": turn(1, (0, 0), (4, 0), (10, -50), (40, -50), (70, 0), (144, 0)),
        }, back((0, 0.0), (4, 0.0), (10, 0.45), (40, 0.45), (70, 0.0), (144, 0.0))),
    }.items()
}

# --- ships (rigs.SHIP) ------------------------------------------------------------------------------
# A ship rides the swell in the view (src/view/fleet.rs), and a lost one goes down by the head
# there: her clips move only her masts and oars. A mast leans forward on its own X and sways to
# either side on its Z; an oar sweeps fore and aft on its Z (aft is + on the left, - on the right)
# and lifts its blade on its X.

#: One stroke, two seconds: the blades in forward, pulled aft through the water, lifted out, carried
#: forward clear of it and dropped in again. (frame, lift, sweep aft) degrees.
STROKE = ((0, 0, -22), (20, 0, 22), (26, 14, 22), (44, 14, -22), (48, 0, -22))


def ship_clips(name):
    """Ship `name`'s clips: `idle` — her masts swaying with the swell, her oars held level out of
    the water; `walk` — her sails full, the masts leaning forward a little, the oars rowing
    (`STROKE`), both banks together; `death` — her masts going over the side and her oars
    trailing, as she goes down."""
    masts = [f"mast.{i}" for i in range(len(blockout.SHIP_MASTS[name]))]
    oars = [(f"oar.{side}.{i}", 1 if side == "L" else -1) for i in range(blockout.SHIP_OARS.get(name, (0,))[0]) for side in "LR"]
    idle = {m: [(0, (0, 0, 0)), (24, (0, 0, 1.2)), (72, (0, 0, -1.2)), (96, (0, 0, 0))] for m in masts}
    idle.update({o: [(0, (14, 0, 0)), (96, (14, 0, 0))] for o, _ in oars})
    walk = {m: [(0, (3, 0, 0.8)), (24, (3, 0, -0.8)), (48, (3, 0, 0.8))] for m in masts}
    walk.update({o: [(f, (lift, 0, aft * side)) for f, lift, aft in STROKE] for o, side in oars})
    death = {m: [(0, (0, 0, 0)), (10, (2, 0, 6)), (40, (8, 0, 70)), (48, (8, 0, 74))] for i, m in enumerate(masts)}
    death.update({o: [(0, (0, 0, 0)), (30, (-8, 0, 18 * side)), (48, (-8, 0, 20 * side))] for o, side in oars})
    return {"idle": (96, idle, []), "walk": (48, walk, []), "death": (48, death, [])}


#: unit -> (skeleton, clips).
UNITS = {
    # Not a unit but a resource node that lives (src/sim/animal.rs): skinned and played as one.
    "deer": ("deer", DEER),
    "villager": ("human", {**HUMAN, **VILLAGER}),
    "militia": ("human", {**steady_right_arm(HUMAN), "attack": THRUST}),
    "archer": ("human", {**HUMAN, "attack": SHOOT}),
    "light_cavalry": ("mounted", MOUNTED),
    "scout": ("mounted", SCOUT),
    "swordsman": ("human", {**HUMAN, "attack": SLASH}),
    # The banner pole stands in the right hand: the arm kept steady, as the spearman's.
    "standard_bearer": ("human", {**steady_right_arm(HUMAN), "idle": WAVE}),
    "caravan": ("horse", HORSE),
    # The upgrade lines play the clips of the tier below.
    "spearman": ("human", {**steady_right_arm(HUMAN), "attack": THRUST}),
    "pikeman": ("human", {**steady_right_arm(HUMAN), "attack": THRUST}),
    "long_swordsman": ("human", {**HUMAN, "attack": SLASH}),
    "crossbowman": ("human", {**HUMAN, "attack": SHOOT}),
    "cavalry_company": ("mounted", MOUNTED),
    "halberdier": ("human", {**steady_right_arm(HUMAN), "attack": THRUST}),
    "guard": ("human", {**HUMAN, "attack": SLASH}),
    "heavy_crossbowman": ("human", {**HUMAN, "attack": SHOOT}),
    "elite_light_cavalry": ("mounted", MOUNTED),
    "armoured_cavalry": ("mounted", MOUNTED),
    # The ox walks as the horse; the cart, rigid with its back, sways with it.
    "ox_cart": ("horse", {**HORSE, "unload": UNLOAD}),
    # The horse walks; the wagon, rigid with its back, as the ox cart's.
    "horse_wagon": ("horse", {**HORSE, "unload": UNLOAD}),
    "heavy_cavalry": ("mounted", MOUNTED),
    # The staff stands in the right hand, the arm kept steady; a healer has no attack clip, but
    # one to heal with.
    "priest": ("human", {**steady_right_arm(HUMAN), "heal": HEAL}),
    "ram": ("ram", RAM),
    "mangonel": ("mangonel", MANGONEL),
    "cannon": ("cannon", CANNON),
    # The nations' own soldiers and super units (units_special.py), on the shared skeletons.
    "janissary": ("human", {**HUMAN, "attack": SHOOT}),
    "longbowman": ("human", {**HUMAN, "attack": SHOOT}),
    "mangudai": ("mounted", MOUNTED_SHOOT),
    "cataphract": ("mounted", MOUNTED),
    "keshik": ("mounted", MOUNTED),
    "royal_knight": ("mounted", MOUNTED),
    # The great gun recoils as the cannon; the siphon's nozzle kicks as its barrel.
    "shahi_cannon": ("cannon", CANNON),
    "greek_fire_siphon": ("cannon", CANNON),
    # The Industrial Age's: the rifleman aims as the janissary, the dragoon shoots from the saddle as
    # the mangudai, the field gun recoils as the cannon; the locomotive's driving wheels roll on the
    # ram's two axles, its frame steady.
    "rifleman": ("human", {**HUMAN, "attack": SHOOT}),
    "dragoon": ("mounted", MOUNTED_SHOOT),
    "field_gun": ("cannon", CANNON),
    "steam_locomotive": ("ram", LOCOMOTIVE),
    # The ships, each on her own skeleton (rigs.SHIP).
    **{ship: (ship, ship_clips(ship)) for ship in blockout.SHIPS},
}


#: The frame each attack clip's blow lands on, or its shot leaves at: the game plays an attack so
#: that this frame meets the simulation's strike — the wind-up before it, the recovery after
#: (src/view/models.rs).
STRIKES = [
    (THRUST, 11), (SHOOT, 24), (SLASH, 15), (VILLAGER["attack"], 12),
    (MOUNTED["attack"], 12), (MOUNTED_SHOOT["attack"], 24), (SCOUT["attack"], 12),
    (RAM["attack"], 50), (MANGONEL["attack"], 12), (CANNON["attack"], 8),
]

#: Legs, metres from the joint the clips swing them about to the ground: a person's hip (rigs.HUMAN,
#: 1.0 m), a horse's shoulder and hip (rigs.HORSE, 1.3 m, its hoof 0.15 m up), a deer's (rigs.DEER,
#: 1.05 m).
LEG = {"human": 1.0, "mounted": 1.15, "horse": 1.15, "deer": 1.05}

#: Units drawn larger than their skeleton (blockout: the ox cart and the horse wagon at 1.3).
SCALE = {"ox_cart": 1.3, "horse_wagon": 1.3}

#: The wheels a siege engine's or an engine's walk turns once a cycle, radius in metres
#: (blockout._wheels, units_special, the locomotive's driving wheels).
WHEEL = {"ram": 0.42, "mangonel": 0.4, "cannon": 0.6, "shahi_cannon": 0.6, "greek_fire_siphon": 0.6,
         "field_gun": 0.6, "steam_locomotive": 0.42}


def ground_speed(unit, clip):
    """How fast `unit` goes over the ground as its clip `clip` (a walk or a carry) plays at its own
    pace, metres a second: a leg of length l swung ±a covers 2·l·sin a a step, two steps a cycle; a
    wheel of radius r, 2πr a turn, one turn a cycle. None for what has no feet or wheels (a ship,
    whose oars are not on the ground)."""
    skeleton, clips = UNITS[unit]
    frames, bones, _ = clips[clip]
    seconds = frames / FPS
    if unit in WHEEL:
        return 2 * math.pi * WHEEL[unit] / seconds
    leg = LEG.get(skeleton)
    swung = bones.get("thigh.L") or bones.get("front_upper.L")
    if leg is None or not swung:
        return None
    reach = max(abs(rot[0]) for _, rot in swung)
    return 2 * 2 * leg * SCALE.get(unit, 1.0) * math.sin(math.radians(reach)) / seconds


def motion():
    """Per unit, what the game plays its clips by: `walk`, `carry` and `run`, the ground speed each
    clip is drawn for (m/s; the game plays it faster or slower as the unit goes); `attack`, the second its
    blow lands and the clip's length (s)."""
    out = {}
    for unit, (_, clips) in UNITS.items():
        entry = {}
        for clip in ("walk", "carry", "run"):
            speed = ground_speed(unit, clip) if clip in clips else None
            if speed:
                entry[clip] = round(speed, 3)
        if "attack" in clips:
            frame = next((f for c, f in STRIKES if c is clips["attack"]), None)
            if frame is None:
                raise SystemExit(f"{unit}: its attack clip has no strike frame in STRIKES")
            entry["attack"] = [round(frame / FPS, 4), round(clips["attack"][0] / FPS, 4)]
        out[unit] = entry
    return out


def skin(mesh, rig):
    """Binds `mesh` to `rig`: parented, with an Armature modifier on the mesh's vertex groups."""
    mesh.parent = rig
    mod = mesh.modifiers.new("skeleton", "ARMATURE")
    mod.object = rig
    mod.use_vertex_groups = True


def unbound_vertices(mesh) -> int:
    """Vertices in no group of a deforming bone: they would stay behind when the body moves."""
    deform = {b.name for b in mesh.parent.data.bones if b.use_deform} if mesh.parent else set()
    names = {g.index: g.name for g in mesh.vertex_groups}
    return sum(1 for v in mesh.data.vertices if not any(names.get(g.group) in deform and g.weight > 0 for g in v.groups))


def rest(rig):
    for pb in rig.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = (0, 0, 0)
        pb.location = (0, 0, 0)


def animate(rig, clips) -> list:
    """Writes each of `clips` as an action of `rig`, each stashed on its own NLA track (so the glTF
    exporter writes them all). Returns the actions."""
    rig.animation_data_create()
    actions = []
    for name, (frames, bones, body) in clips.items():
        action = bpy.data.actions.new(name)
        action.use_fake_user = True
        rig.animation_data.action = action
        rest(rig)
        for bone, keys in bones.items():
            pb = rig.pose.bones[bone]
            for frame, rot in keys:
                pb.rotation_euler = [math.radians(a) for a in rot]
                pb.keyframe_insert("rotation_euler", frame=frame)
        for frame, offset in body:
            pb = rig.pose.bones["root"]
            pb.location = offset  # the root lies along +Y, unrolled: its axes are the world's
            pb.keyframe_insert("location", frame=frame)
        action.frame_range = (0, frames)
        track = rig.animation_data.nla_tracks.new()
        track.name = name
        track.strips.new(name, 0, action)
        track.mute = True
        actions.append(action)
        rig.animation_data.action = None
    # Back to the rest pose: keying left the last clip's values on the bones, and the model is
    # measured (and saved) at rest.
    rest(rig)
    return actions


def unit_on_rig(unit, location=(0, 0, 0)):
    """A skinned blockout of `unit` on its own copy of its skeleton, at `location`: the deer's
    final model (nodes.py), a resource node's."""
    import nodes  # (here: nodes imports build_models, which imports this module)

    mesh = nodes.make(unit) if unit in nodes.NODES else blockout.build(unit)
    name, bones = rigs.RIGS[UNITS[unit][0]]
    rig = rigs.armature(name, bones, 0.0)
    skin(mesh, rig)
    rig.location = location
    return mesh, rig


def pose_at(rig, source, action, frame):
    """Gives `rig` the pose `source` has at `frame` of `action`, as a still pose: Blender plays the
    action on `source` (its own interpolation) and the bone values are copied over. Bones the
    action does not key are at rest, not where the last action left them."""
    rest(source)
    source.animation_data.action = action
    source.animation_data.action_slot = action.slots[0]
    scene = bpy.context.scene
    scene.frame_set(int(frame), subframe=frame - int(frame))
    for pb in source.pose.bones:
        target = rig.pose.bones[pb.name]
        target.rotation_mode = pb.rotation_mode
        target.rotation_euler = pb.rotation_euler.copy()
        target.location = pb.location.copy()
    source.animation_data.action = None


def filmstrip(unit, out: Path, columns=6):
    scene = sov.reset_scene()
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.view_settings.view_transform = "Standard"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    world = bpy.data.worlds.new("bg")
    world.color = sov.srgb_hex_to_linear(sov.palette()["grass"])
    scene.world = world

    _, clips = UNITS[unit]
    # One skeleton carries the actions; every copy in the sheet holds a pose of one of them.
    body, source = unit_on_rig(unit, (0, 0, -100))
    actions = {a.name: a for a in animate(source, clips)}
    # Seen from the side, poses run along +Y (to the right of the picture) and clips down the page.
    # Each pose a body's length apart, and a little more: a figure's, a rider's, an engine's.
    ys = [v.co.y for v in body.data.vertices]
    length = max(ys) - min(ys)
    mounted = UNITS[unit][0] == "mounted"
    gap_y, gap_z = (4.4, 4.2) if mounted else (2.8, 3.9)
    gap_y = max(gap_y, length + 1.0)
    for r, (name, (frames, _, _)) in enumerate(clips.items()):
        z = (len(clips) - 1 - r) * gap_z
        label = bpy.data.curves.new(f"label_{name}", "FONT")
        label.body = name
        ink = bpy.data.materials.get("label_ink") or bpy.data.materials.new("label_ink")
        ink.diffuse_color = (0.02, 0.02, 0.02, 1.0)
        label.materials.append(ink)
        label.size = 0.6
        text = bpy.data.objects.new(f"label_{name}", label)
        text.location = (0, -gap_y, z + 1.0)
        text.rotation_euler = (math.radians(90), 0, math.radians(90))  # facing +X, the camera
        scene.collection.objects.link(text)
        # A loop is sampled over one cycle; a one-shot clip from its start to its last frame.
        last = columns - 1 if name in ONE_SHOT else columns
        for c in range(columns):
            mesh, rig = unit_on_rig(unit, (0, c * gap_y, z))
            mesh.name, rig.name = f"{name}_{c}", f"{name}_{c}_rig"
            pose_at(rig, source, actions[name], frames * c / last)
    bpy.data.materials[sov.PLAYER_MATERIAL].diffuse_color = (*sov.srgb_hex_to_linear(sov.palette()["Blue"]), 1)

    # From the labels (left of the first pose) to a body lying at the last one (a death).
    width = (columns + 1.3) * gap_y
    height = len(clips) * gap_z + 1.0
    scene.render.resolution_x = 1800
    scene.render.resolution_y = int(1800 * height / width)
    cam_data = bpy.data.cameras.new("side")
    cam_data.type = "ORTHO"
    cam_data.ortho_scale = max(width, height) * 1.02  # Blender fits it to the longer side
    cam = bpy.data.objects.new("side", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam
    # From the figure's left, a little in front and above: the figure faces the left of the picture,
    # so a forward swing or bend reads as one.
    centre = Vector((0, (columns - 1.4) * gap_y / 2, (len(clips) - 1) * gap_z / 2 + 1.3))
    direction = Vector((1.0, -0.3, 0.12)).normalized()
    cam.location = centre + direction * 40
    cam.rotation_euler = (-direction).to_track_quat("-Z", "Y").to_euler()
    scene.render.filepath = str(out)
    bpy.ops.render.render(write_still=True)
    print(f"rendered {out}")


def main():
    if "--motion" in sov.args():
        path = sov.REPO / "assets/models/motion.ron"
        units = motion()

        def fields(entry):
            return ", ".join(f"{k}: ({v[0]}, {v[1]})" if isinstance(v, list) else f"{k}: {v}" for k, v in sorted(entry.items()))

        lines = [f'    "{u}": ({fields(units[u])}),' for u in sorted(units)]
        path.write_text("// Written by tools/blender/animations.py --motion: do not edit.\n{\n" + "\n".join(lines) + "\n}\n")
        print(f"wrote {path}")
        return
    for unit in sov.args() or list(UNITS):
        filmstrip(unit, sov.REPO / f"docs/art/{unit.replace('_', '-')}-animations.png")


if __name__ == "__main__":
    main()
