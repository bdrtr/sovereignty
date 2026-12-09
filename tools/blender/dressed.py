"""Builds a nation's dress of the common units — a `blockout.Dress`, defined in `units_<nation>.py`
— through the whole pipeline (build_models.build_one: skinned, animated, checked, exported) into
assets/models/<nation>/, where the game finds each for an owner of that nation, and renders every
dressed unit beside its common self (docs/art/<nation>-units.png).

A `units_<nation>.py` ends with `dressed.run(DRESS)`; run it as

    blender --background --factory-startup --python tools/blender/units_<nation>.py -- [name ...]

to build the units named (all of `blockout.DRESSED` without names). The sheet always shows them
all, whichever were built. Exits 1 if any fails.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import blockout  # noqa: E402
import build_models  # noqa: E402
import sov  # noqa: E402
from blockout import Dress  # noqa: E402


def render(dress: Dress, out: Path):
    """The common and the dressed of every unit a nation clothes, in pairs, through the game
    camera."""
    import sheet

    scene = sov.reset_scene()
    objs = []
    for name in blockout.DRESSED:
        for d in (blockout.COMMON, dress):
            obj = blockout.build_unit(name, d)
            obj.name = f"{name}_{d.nation or 'common'}"
            objs.append(obj)
    sheet.render_sheet(scene, objs, out, per_row=8)


def run(dress: Dress):
    names = sov.args() or list(blockout.DRESSED)
    unknown = [n for n in names if n not in blockout.DRESSED]
    if unknown:
        print(f"not a dressed unit: {', '.join(unknown)}")
        sys.exit(1)
    prints = build_models.footprints()
    failed = [n for n in names if not build_models.build_one(n, prints, make=lambda n: blockout.build_unit(n, dress), folder=dress.nation, kind="unit")]
    render(dress, sov.REPO / f"docs/art/{dress.nation}-units.png")
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)
