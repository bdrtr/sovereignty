"""The HUD's icons, drawn flat (roadmap phase 7, 2026-12-09: the glass look): every resource,
order, unit, building, technology and age, painted from one palette as vector shapes, and written
to `assets/ui/icons/<name>.png` (128 px) and `<name>@64.png` (64 px, what the HUD loads).

    python3 tools/ui/flat/icons.py                     # draws every icon
    python3 tools/ui/flat/icons.py villager farm       # draws these
    python3 tools/ui/flat/icons.py --sheet out.png units buildings   # a sheet of these groups or names
                                                       # (groups: units riders siege vehicles ships
                                                       #  buildings resources orders ages techs lines tiers)
    python3 tools/ui/flat/icons.py --check             # every name the game needs has a drawing

Needs rsvg-convert (librsvg) and Pillow. The kit and the palette are in `kit.py`; the figures and
horses in `people.py`; what draws each icon in `units.py`, `buildings.py`, `things.py`,
`orders.py` and `techs.py`.
"""

import argparse
import sys

import buildings  # noqa: F401  (each module registers its icons)
import kit
import orders  # noqa: F401
import techs  # noqa: F401
import things  # noqa: F401
import units  # noqa: F401
from registry import GROUPS, ICONS


def chosen(names):
    out = []
    for n in names:
        if n in GROUPS:
            out.extend(GROUPS[n])
        elif n in ICONS:
            out.append(n)
        else:
            sys.exit(f"no icon or group named {n}; groups: {', '.join(GROUPS)}")
    return out


def check():
    """Every unit, building and technology in the data has a drawing; every icon file has one."""
    import re
    ids = set()
    for f in ("units", "buildings", "techs"):
        ids |= set(re.findall(r'\bid:\s*"([a-z_0-9]+)"', (kit.REPO / f"data/{f}.ron").read_text()))
    files = {p.name[:-len("@64.png")] for p in kit.ICONS.glob("*@64.png")}
    undrawn = sorted(ids - set(ICONS))
    stale = sorted(files - set(ICONS))
    if undrawn:
        print("no drawing for:", " ".join(undrawn))
    if stale:
        print("icon files no drawing makes:", " ".join(stale))
    print(f"{len(ICONS)} drawings; {len(ids)} things in the data")
    return 1 if undrawn or stale else 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("names", nargs="*")
    ap.add_argument("--sheet")
    ap.add_argument("--columns", type=int, default=6)
    ap.add_argument("--big", type=int, default=128, help="the sheet's larger size")
    ap.add_argument("--small", type=int, default=64, help="the sheet's smaller size")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if args.check:
        sys.exit(check())
    names = chosen(args.names) if args.names else list(ICONS)
    if args.sheet:
        kit.sheet([(n, ICONS[n]()) for n in names], args.sheet, columns=args.columns, big=args.big, small=args.small)
        return
    for n in names:
        parts = ICONS[n]()
        kit.render(parts, 128).save(kit.ICONS / f"{n}.png")
        kit.render(parts, 64).save(kit.ICONS / f"{n}@64.png")
    print(f"{len(names)} icons written to {kit.ICONS.relative_to(kit.REPO)}")


if __name__ == "__main__":
    main()
