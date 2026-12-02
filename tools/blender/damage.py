"""A building's damaged states (design document, section 10): below 66% of its hit points it shows
`<model>_damaged1`, below 33% `_damaged2` — a share of its upper faces gone (holes in roofs, a
storey half fallen), heaps of rubble and charred timber about its foot, soot on its larger upper
faces (a roof of a few large faces loses little or a whole plane, so the soot is what shows the
first state from afar). The same faces every build: the choice is seeded by the level.
"""

import math
import random

#: Per level: share of the upper faces gone, rubble heaps, soot marks.
DAMAGE = {1: (0.35, 3, 6), 2: (0.6, 7, 4)}
#: A building narrower than this, metres, gets heaps in proportion.
SMALL = 3.0


def damaged(name: str) -> tuple[str, int]:
    """`house_damaged2` -> (`house`, 2); an undamaged name -> (name, 0)."""
    for level in DAMAGE:
        if name.endswith(f"_damaged{level}"):
            return name[: -len(f"_damaged{level}")], level
    return name, 0


def ruin(b, level: int, above: float, rubble=("cut_stone", "raw_wood"), char="dark_timber", soot="iron"):
    """Knocks the building in builder `b` about to damage `level`: faces whose centre is higher
    than `above` metres are the upper ones; heaps alternate the two `rubble` swatches."""
    import bmesh

    share, heaps, scorches = DAMAGE[level]
    rng = random.Random(level * 7919)
    bm = b.bm
    bm.faces.ensure_lookup_table()
    xs = [v.co.x for v in bm.verts]
    ys = [v.co.y for v in bm.verts]
    small = min(1.0, min(max(xs) - min(xs), max(ys) - min(ys)) / SMALL)
    upper = [f for f in bm.faces if f.calc_center_median().z > above and f.calc_area() > 0.5]
    if small < 1.0:
        # On a small piece soot on its sides would stand out past it: only on what faces up.
        upper = [f for f in upper if f.normal.z > 0.5]
    marks = []
    for f in rng.sample(upper, min(scorches, len(upper))):
        c, n = f.calc_center_median(), f.normal
        tilt = n.to_track_quat("Z", "Y").to_euler()
        marks.append((f, (c.x + n.x * 0.04, c.y + n.y * 0.04, c.z + n.z * 0.04), tuple(math.degrees(a) for a in tilt)))
    gone = [f for f in bm.faces if f.calc_center_median().z > above and rng.random() < share]
    # No soot on a face that falls: it would hang in the air where the face was.
    fallen = set(gone)
    marks = [(at, rot) for f, at, rot in marks if f not in fallen]
    bmesh.ops.delete(bm, geom=gone, context="FACES")
    loose = [v for v in bm.verts if not v.link_faces]
    bmesh.ops.delete(bm, geom=loose, context="VERTS")
    for at, rot in marks:
        b.box((1.0 * small, 0.8 * small, 0.05), at, soot, rot=rot)
    xs = [v.co.x for v in bm.verts]
    ys = [v.co.y for v in bm.verts]
    # Inside the building's own bounds, a heap's whole length in from each side; on a piece under
    # 3 m across (a gate, a tower), smaller heaps about its middle.
    w, d = max(0.0, (max(xs) - min(xs)) / 2 - 1.1), max(0.0, (max(ys) - min(ys)) / 2 - 1.1)
    for k in range(heaps):
        x, y = rng.uniform(-w, w), rng.uniform(-d, d)
        s = rng.uniform(0.35, 0.7) * small
        b.box((s * 1.3, s, s * 0.5), (x, y, s * 0.25), rubble[k % 2], rot=(0, 0, rng.uniform(0, 90)))
        b.box((s * 1.6, 0.14, 0.14), (x + 0.2 * small, y - 0.3 * small, s * 0.55), char, rot=(rng.uniform(-20, 20), 0, rng.uniform(0, 180)))


def recentre(obj):
    """Moves `obj`'s mesh so its bounds centre on its origin: what fell may have been to one side."""
    xs = [v.co.x for v in obj.data.vertices]
    ys = [v.co.y for v in obj.data.vertices]
    dx, dy = (max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2
    for v in obj.data.vertices:
        v.co.x -= dx
        v.co.y -= dy
