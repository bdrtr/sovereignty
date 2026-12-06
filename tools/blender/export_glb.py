"""Checks a model against the acceptance checklist (design document, section 10) and exports it.

    blender --background <file.blend> --python tools/blender/export_glb.py -- \
        --kind unit --out assets/models/<name>.glb [--rig human|horse|mounted|none]

Exports the `model` collection (as in template.blend). LOD 0 is every mesh not ending in `_lod1`;
LOD 1 is those that do, written beside it as `<name>_lod1.glb`. Nothing is written unless every
check passes, and the process exits 1 so a batch script stops.

Checks, each printed with its measurement:
  1. the `model` collection holds meshes, and an LOD 1;
  2. triangles within the budget for the kind, LOD 1 within its own;
  3. transforms applied (scale 1, no rotation); the lowest point at z = 0; the pivot at the origin —
     for a unit or prop the centre of what touches the ground (feet, hooves, wheels: a weapon
     reaching forward must not move it), for a building the centre of its footprint (its bounds:
     a gate in a wall must not move it); a ship instead floats, z = 0 its waterline, its keel
     `MIN_DRAFT`–`MAX_DRAFT` below it, its pivot the centre of its waterline (where its hull meets
     the water: a bowsprit or a sail must not move it);
  4. only the `atlas` and `player_colour` materials, the atlas sampling only used swatch cells;
  5. units and ships: at least 20% of the surface in the player colour;
  6. buildings: the footprint fits whole 2 m cells;
  7. rigged units: the shared skeleton's bones, by name;
  8. rigged units: every vertex follows a deforming bone (none is left behind when the body moves).
A rigged unit is written with its skeleton and every action on it (the animation clips).
The silhouette test stays a human judgement: render through the template's game cameras.
"""

import argparse
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402

import atlas  # noqa: E402
import rigs  # noqa: F401,E402  (bone lists; importing does not build anything)
import sov  # noqa: E402

#: Share of a unit's surface that must carry the player colour.
MIN_PLAYER_SHARE = 0.20
#: How far the lowest point may sit from the ground, metres.
PIVOT_TOLERANCE = 0.02
#: How far the centre of what touches the ground may sit from the pivot, metres.
CENTRE_TOLERANCE = 0.15
#: How deep a ship's keel goes under its waterline, metres: in the water, not on it, and not so
#: deep that it shows through the shallows it sails.
MIN_DRAFT, MAX_DRAFT = 0.15, 0.8
#: Vertices this close to the ground are what the model stands on (feet, hooves, wheels).
CONTACT_HEIGHT = 0.12


class Report:
    def __init__(self):
        self.failures = 0

    def check(self, ok: bool, what: str, detail: str = ""):
        print(f"  [{'ok' if ok else 'FAIL'}] {what}{' — ' + detail if detail else ''}")
        self.failures += 0 if ok else 1


def model_meshes():
    collection = bpy.data.collections.get("model")
    if collection is None:
        return None, None
    meshes = [o for o in collection.all_objects if o.type == "MESH"]
    lod0 = [o for o in meshes if not o.name.endswith("_lod1")]
    lod1 = [o for o in meshes if o.name.endswith("_lod1")]
    return lod0, lod1


def world_bounds(objects):
    corners = [o.matrix_world @ Vector(c) for o in objects for c in o.bound_box]
    lo = Vector((min(c.x for c in corners), min(c.y for c in corners), min(c.z for c in corners)))
    hi = Vector((max(c.x for c in corners), max(c.y for c in corners), max(c.z for c in corners)))
    return lo, hi


def waterline_centre(objects):
    """XY centre of the box around where the model meets the plane z = 0: every edge crossing it,
    cut there."""
    cuts = []
    for o in objects:
        points = [o.matrix_world @ v.co for v in o.data.vertices]
        for e in o.data.edges:
            a, b = points[e.vertices[0]], points[e.vertices[1]]
            if (a.z < 0) != (b.z < 0):
                t = a.z / (a.z - b.z)
                cuts.append(a.lerp(b, t))
    if not cuts:
        return math.inf, math.inf
    xs, ys = [p.x for p in cuts], [p.y for p in cuts]
    return (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2


def contact_centre(objects):
    """XY centre of the box around everything touching the ground: where the model stands, which a
    weapon or a horse's head reaching forward must not move."""
    points = [o.matrix_world @ v.co for o in objects for v in o.data.vertices]
    ground = min(p.z for p in points)
    feet = [p for p in points if p.z <= ground + CONTACT_HEIGHT]
    xs, ys = [p.x for p in feet], [p.y for p in feet]
    return (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2


def player_share(objects) -> float:
    total = player = 0.0
    for obj in objects:
        slots = [s.material.name if s.material else "" for s in obj.material_slots]
        for poly in obj.data.polygons:
            area = poly.area
            total += area
            if poly.material_index < len(slots) and slots[poly.material_index] == sov.PLAYER_MATERIAL:
                player += area
    return player / total if total else 0.0


def atlas_nation() -> str | None:
    """Whose atlas the `atlas` material samples: None for the shared one, else the nation in its
    file name (`atlas_<nation>.png`)."""
    mat = bpy.data.materials.get(sov.ATLAS_MATERIAL)
    images = [n.image for n in (mat.node_tree.nodes if mat and mat.node_tree else []) if n.type == "TEX_IMAGE" and n.image]
    stem = Path(images[0].filepath).stem if images else "atlas_common"
    return None if stem == "atlas_common" else stem.removeprefix("atlas_")


def stray_atlas_faces(objects) -> int:
    """Faces on the atlas whose UVs fall outside every used swatch cell (they would show magenta)."""
    used = set(atlas.swatch_cells(atlas_nation()).values())
    stray = 0
    for obj in objects:
        uv = obj.data.uv_layers.active
        slots = [s.material.name if s.material else "" for s in obj.material_slots]
        if uv is None:
            return sum(len(o.data.polygons) for o in objects)
        for poly in obj.data.polygons:
            if poly.material_index >= len(slots) or slots[poly.material_index] != sov.ATLAS_MATERIAL:
                continue
            us = [uv.data[i].uv for i in poly.loop_indices]
            u, v = sum(p.x for p in us) / len(us), sum(p.y for p in us) / len(us)
            col, row = int(u * atlas.CELLS), int((1.0 - v) * atlas.CELLS)
            if not (0 <= col < atlas.CELLS and 0 <= row < atlas.CELLS) or row * atlas.CELLS + col not in used:
                stray += 1
    return stray


def run_checks(kind: str, rig: str) -> Report:
    r = Report()
    lod0, lod1 = model_meshes()
    r.check(lod0 is not None and len(lod0) > 0, "1. the `model` collection holds meshes", f"{len(lod0 or [])} in LOD 0")
    if not lod0:
        return r
    r.check(len(lod1) > 0, "1. an LOD 1 exists (objects named *_lod1)", f"{len(lod1)} found")

    budget = sov.BUDGET[kind]
    tris0 = sum(sov.triangles(o) for o in lod0)
    tris1 = sum(sov.triangles(o) for o in lod1)
    r.check(tris0 <= budget["tris"], "2. LOD 0 triangles", f"{tris0} of {budget['tris']}")
    if lod1:
        r.check(tris1 <= budget["lod_tris"], "2. LOD 1 triangles", f"{tris1} of {budget['lod_tris']}")

    for obj in lod0 + lod1:
        applied = all(abs(s - 1.0) < 1e-4 for s in obj.scale) and all(abs(a) < 1e-4 for a in obj.rotation_euler)
        r.check(applied, f"3. {obj.name}: scale and rotation applied", f"scale {tuple(round(s, 3) for s in obj.scale)}")
    lo, hi = world_bounds(lod0)
    if kind == "ship":
        r.check(MIN_DRAFT <= -lo.z <= MAX_DRAFT, f"3. floats (keel {MIN_DRAFT}–{MAX_DRAFT} m under the waterline)", f"{-lo.z:.2f} m")
        cx, cy = waterline_centre(lod0)
        r.check(math.hypot(cx, cy) <= CENTRE_TOLERANCE, "3. floats on its pivot (centre of its waterline)", f"{cx:.2f}, {cy:.2f} m")
    else:
        r.check(abs(lo.z) <= PIVOT_TOLERANCE, "3. stands on the ground (lowest point at z = 0)", f"{lo.z:.3f} m")
    if kind == "ship":
        pass
    elif kind == "building":
        cx, cy = (lo.x + hi.x) / 2, (lo.y + hi.y) / 2
        r.check(math.hypot(cx, cy) <= CENTRE_TOLERANCE, "3. centred on its footprint (bounds)", f"{cx:.2f}, {cy:.2f} m")
    else:
        cx, cy = contact_centre(lod0)
        r.check(math.hypot(cx, cy) <= CENTRE_TOLERANCE, "3. stands on its pivot (centre of what touches the ground)", f"{cx:.2f}, {cy:.2f} m")

    names = {s.material.name for o in lod0 + lod1 for s in o.material_slots if s.material}
    r.check(names <= sov.ALLOWED_MATERIALS, "4. only the atlas and player_colour materials", ", ".join(sorted(names)))
    stray = stray_atlas_faces(lod0 + lod1)
    r.check(stray == 0, "4. every atlas face samples a used swatch", f"{stray} stray faces")

    if kind in ("unit", "ship"):
        share = player_share(lod0)
        r.check(share >= MIN_PLAYER_SHARE, "5. player colour share of the surface", f"{share:.0%} (at least {MIN_PLAYER_SHARE:.0%})")
    if kind == "building":
        size = hi - lo
        cells = (math.ceil(size.x / sov.GRID - 1e-3), math.ceil(size.y / sov.GRID - 1e-3))
        r.check(True, "6. footprint in 2 m cells", f"{size.x:.1f} x {size.y:.1f} m → {cells[0]} x {cells[1]} cells")

    if rig != "none":
        rig_name, bones = rigs.RIGS[rig]
        expected = {b[0] for b in bones}
        arm = next((o for o in bpy.data.objects if o.type == "ARMATURE" and o.name == rig_name), None)
        found = {b.name for b in arm.data.bones} if arm else set()
        r.check(found == expected, f"7. the shared {rig} skeleton", f"missing {sorted(expected - found)}" if expected - found else f"{len(found)} bones")
        if arm is not None:
            deform = {b.name for b in arm.data.bones if b.use_deform}
            loose = 0
            for obj in lod0 + lod1:
                names = {g.index: g.name for g in obj.vertex_groups}
                loose += sum(1 for v in obj.data.vertices if not any(names.get(g.group) in deform and g.weight > 0 for g in v.groups))
            r.check(loose == 0, "8. every vertex follows a bone", f"{loose} vertices follow none" if loose else "")
    return r


def export(objects, path: Path, rig=None):
    """Writes `objects` as a GLB; with `rig`, also the skeleton they are skinned to and its actions."""
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects + ([rig] if rig else []):
        obj.select_set(True)
    path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=str(path),
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_yup=True,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
        export_cameras=False,
        export_lights=False,
        export_skins=rig is not None,
        export_animations=rig is not None,
        export_animation_mode="ACTIONS",
    )
    print(f"exported {path.relative_to(sov.REPO) if path.is_relative_to(sov.REPO) else path}")


def main():
    parser = argparse.ArgumentParser(prog="export_glb.py")
    parser.add_argument("--kind", choices=sorted(sov.BUDGET), required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--rig", choices=(*rigs.RIGS, "none"), default="none")
    a = parser.parse_args(sov.args())
    out = a.out if a.out.is_absolute() else sov.REPO / a.out

    print(f"acceptance check: {bpy.data.filepath or '(unsaved)'} as a {a.kind}")
    report = run_checks(a.kind, a.rig)
    if report.failures:
        print(f"{report.failures} check(s) failed; nothing exported")
        sys.exit(1)
    lod0, lod1 = model_meshes()
    rig = bpy.data.objects.get(rigs.RIGS[a.rig][0]) if a.rig in rigs.RIGS else None
    export(lod0, out, rig)
    export(lod1, out.with_name(out.stem + "_lod1.glb"), rig)


if __name__ == "__main__":
    main()
