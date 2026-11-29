"""Draws the HUD wireframe (design document, section 10) as SVG, and PNG through rsvg-convert.

    python3 tools/ui/wireframe.py            # writes docs/art/ui-wireframe-{pc,mobile}.{svg,png}

Two layouts: PC at 1920 × 1080 px, and a phone held sideways at 844 × 390 dp (drawn at 2×). Every
size is a constant below, so the HUD's code (phase 1, weeks 5–6) takes its numbers from here. Both
show a selected town center: its queue in the selection panel and its commands in the grid, with
the icons of `assets/ui/icons/`.
"""

import base64
import subprocess
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
ICONS = REPO / "assets/ui/icons"
OUT = REPO / "docs/art"

# Colours: the panels' dark wood and brass, the parchment of info boxes (design document, section
# 10), and a neutral world behind.
WOOD, BRASS, PARCHMENT, INK = "#3a2a1c", "#b08d57", "#e8dcc0", "#2b2118"
WORLD, NOTE = "#7d8a5e", "#c0392b"
FONT = "Noto Sans, sans-serif"

# The town center's command grid: 3 rows (Q W E R / A S D F / Z X C V) of 4; `None` is an empty slot.
TOWN_CENTER_GRID = [
    [("villager", "Q"), ("research", "W"), None, None],
    [("rally_point", "A"), ("repeat", "S"), ("garrison", "D"), ("ungarrison", "F")],
    [None, None, None, ("delete", "V")],
]


def icon(name):
    data = base64.b64encode((ICONS / f"{name}@64.png").read_bytes()).decode()
    return f"data:image/png;base64,{data}"


class Svg:
    def __init__(self, w, h, scale=1.0):
        self.w, self.h, self.s, self.parts = w, h, scale, []

    def rect(self, x, y, w, h, fill, stroke=None, sw=2, rx=4, dash=None):
        s = self.s
        extra = f' stroke="{stroke}" stroke-width="{sw * s}"' if stroke else ""
        extra += f' stroke-dasharray="{dash}"' if dash else ""
        self.parts.append(f'<rect x="{x*s}" y="{y*s}" width="{w*s}" height="{h*s}" rx="{rx*s}" fill="{fill}"{extra}/>')

    def text(self, x, y, txt, size=14, fill=PARCHMENT, anchor="start", weight="normal"):
        s = self.s
        self.parts.append(
            f'<text x="{x*s}" y="{y*s}" font-family="{FONT}" font-size="{size*s}" fill="{fill}" '
            f'text-anchor="{anchor}" font-weight="{weight}">{txt}</text>'
        )

    def image(self, x, y, size, href):
        s = self.s
        self.parts.append(f'<image x="{x*s}" y="{y*s}" width="{size*s}" height="{size*s}" href="{href}"/>')

    def panel(self, x, y, w, h, label=None):
        self.rect(x, y, w, h, WOOD, BRASS, 3, 6)
        if label:
            self.text(x + 8, y + 16, label, 11, BRASS)

    def svg(self):
        body = "\n".join(self.parts)
        return (
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.w*self.s}" height="{self.h*self.s}" '
            f'viewBox="0 0 {self.w*self.s} {self.h*self.s}">\n{body}\n</svg>\n'
        )


def command_grid(svg, x, y, button, gap, keys=True):
    for r, row in enumerate(TOWN_CENTER_GRID):
        for c, slot in enumerate(row):
            bx, by = x + c * (button + gap), y + r * (button + gap)
            if slot is None:
                svg.rect(bx, by, button, button, "none", BRASS, 1, 4, dash="4 4")
                continue
            name, key = slot
            svg.rect(bx, by, button, button, INK, BRASS, 1.5, 4)
            svg.image(bx + 2, by + 2, button - 4, icon(name))
            if keys:
                svg.text(bx + button - 5, by + button - 5, key, max(10, button * 0.2), PARCHMENT, "end", "bold")


def pc():
    W, H = 1920, 1080
    svg = Svg(W, H)
    svg.rect(0, 0, W, H, WORLD, rx=0)
    svg.text(W / 2, H / 2, "game view", 28, "#5c6646", "middle")
    # Top strip: resources, population, idle villagers; age and menu at the right.
    svg.panel(0, 0, W, 44)
    x = 16
    for name, value in [("food", "200"), ("wood", "200"), ("gold", "100"), ("population", "5/10"), ("idle_villager", "4")]:
        svg.image(x, 6, 32, icon(name))
        svg.text(x + 38, 29, value, 18)
        x += 150
    svg.text(W - 150, 29, "Tribal Age", 18, anchor="end")
    svg.rect(W - 120, 8, 104, 28, INK, BRASS, 1.5)
    svg.text(W - 68, 28, "Menu", 16, anchor="middle")
    # Top centre: the sovereignty bar — every player's points toward the target.
    svg.panel(W / 2 - 260, 52, 520, 34)
    for i, (colour, share) in enumerate([("#0443FF", 0.42), ("#B20303", 0.31)]):
        svg.rect(W / 2 - 240, 61 + i * 10, 480 * share, 7, colour, rx=2)
    svg.text(W / 2, 104, "sovereignty: each player's points toward the target", 12, PARCHMENT, "middle")
    # Bottom: minimap, selection panel, command grid.
    bottom = 240
    top = H - bottom
    svg.panel(0, top, 260, bottom, "MINIMAP")
    svg.rect(14, top + 24, 232, 202, "#55603f", BRASS, 1, 2)
    grid_button, grid_gap = 64, 6
    grid_w = 4 * grid_button + 3 * grid_gap + 24
    svg.panel(W - grid_w, top, grid_w, bottom, "COMMANDS")
    command_grid(svg, W - grid_w + 12, top + 24, grid_button, grid_gap)
    sel_x, sel_w = 270, W - grid_w - 280
    svg.panel(sel_x, top, sel_w, bottom, "SELECTION")
    # One building selected: portrait, name, health, its queue (five slots), rally and repeat.
    svg.rect(sel_x + 16, top + 28, 128, 128, PARCHMENT, BRASS, 2)
    svg.image(sel_x + 16, top + 28, 128, icon("town_center"))
    svg.text(sel_x + 160, top + 50, "Town Center", 22, weight="bold")
    svg.rect(sel_x + 160, top + 62, 300, 12, INK, rx=3)
    svg.rect(sel_x + 160, top + 62, 270, 12, "#3fae49", rx=3)
    svg.text(sel_x + 470, top + 73, "2160 / 2400", 13)
    svg.text(sel_x + 160, top + 100, "Queue", 14, BRASS)
    for i in range(5):
        svg.rect(sel_x + 160 + i * 60, top + 108, 52, 52, INK, BRASS, 1.5)
        if i < 3:
            svg.image(sel_x + 162 + i * 60, top + 110, 48, icon("villager"))
    svg.rect(sel_x + 160, top + 164, 52, 5, "#3fae49", rx=2)
    svg.image(sel_x + 480, top + 108, 52, icon("repeat"))
    svg.image(sel_x + 540, top + 108, 52, icon("rally_point"))
    svg.text(sel_x + 160, top + 200, "Many selected: one icon per kind with its count, as in the queue row.", 13, BRASS)
    svg.text(W / 2, top - 12, "Grid keys Q W E R / A S D F / Z X C V clash with WASD camera panning — open question", 16, NOTE, "middle", "bold")
    return svg


def mobile():
    # A phone held sideways, in dp, drawn at 2×. Touch targets at least 48 dp.
    W, H = 844, 390
    svg = Svg(W, H, 2.0)
    svg.rect(0, 0, W, H, WORLD, rx=0)
    svg.text(W / 2, H / 2 - 20, "game view", 16, "#5c6646", "middle")
    safe = 44  # the notch's side
    svg.panel(safe, 0, W - 2 * safe, 30)
    x = safe + 10
    for name, value in [("food", "200"), ("wood", "200"), ("gold", "100"), ("population", "5/10")]:
        svg.image(x, 4, 22, icon(name))
        svg.text(x + 26, 21, value, 13)
        x += 92
    svg.rect(W - safe - 70, 4, 62, 22, INK, BRASS, 1.2)
    svg.text(W - safe - 39, 20, "Menu", 12, anchor="middle")
    svg.panel(W / 2 - 110, 34, 220, 22)
    svg.rect(W / 2 - 100, 42, 90, 5, "#0443FF", rx=2)
    svg.rect(W / 2 - 100, 49, 66, 5, "#B20303", rx=2)
    # Bottom: minimap, a compact selection panel, the grid at 48 dp.
    bottom = 168
    top = H - bottom
    svg.panel(safe, top, 150, bottom, "MAP")
    svg.rect(safe + 8, top + 22, 134, 138, "#55603f", BRASS, 1, 2)
    b, g = 48, 4
    grid_w = 4 * b + 3 * g + 16
    svg.panel(W - safe - grid_w, top, grid_w, bottom)  # no room for a title over 48 dp buttons
    command_grid(svg, W - safe - grid_w + 8, top + 14, b, g, keys=False)
    sel_x = safe + 156
    svg.panel(sel_x, top + 60, W - safe - grid_w - sel_x - 6, bottom - 60, "SELECTION")
    svg.image(sel_x + 8, top + 80, 56, icon("town_center"))
    svg.text(sel_x + 72, top + 96, "Town Center", 14, weight="bold")
    for i in range(5):
        svg.rect(sel_x + 72 + i * 40, top + 104, 36, 36, INK, BRASS, 1)
    # Quick buttons at the right edge, in a row over the grid: all army, idle villager, home base,
    # last alert. A column of four 48 dp buttons does not fit between the top strip and the grid.
    for i, name in enumerate(["attack", "idle_villager", "town_center", "stance_aggressive"]):
        bx = W - safe - grid_w + 8 + i * (b + g)
        svg.rect(bx, top - 56, b, b, INK, BRASS, 1.5, 24)
        svg.image(bx + 4, top - 52, b - 8, icon(name))
    svg.text(W - safe - 4, top - 62, "all army · idle · home · last alert", 9, PARCHMENT, "end")
    return svg


def main():
    for name, svg in [("pc", pc()), ("mobile", mobile())]:
        path = OUT / f"ui-wireframe-{name}.svg"
        path.write_text(svg.svg())
        subprocess.run(["rsvg-convert", "-o", str(path.with_suffix(".png")), str(path)], check=True)
        print(f"wrote {path} and .png")


if __name__ == "__main__":
    main()
