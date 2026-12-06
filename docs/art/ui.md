# HUD wireframe v0

Where everything on the screen goes, for HUD v0 (phase 1, weeks 5–6), from the design document's
section 10. Drawn by `tools/ui/wireframe.py` (`python3 tools/ui/wireframe.py`), which holds every
size as a constant; the HUD's code takes its numbers from there. Both layouts show a selected town
center training villagers. Icons: [icons.md](icons.md).

## PC, 1920 × 1080

![PC wireframe](ui-wireframe-pc.png)

| area | where | size | holds |
|---|---|---|---|
| top strip | full width, top | 44 px | food, wood, gold, population (used / cap), idle villagers; age and menu at the right |
| sovereignty bar | top centre | 520 × 34 px | each player's points as a line in their colour, against the target |
| minimap | bottom left | 200 × 200 px in an 8 px frame (v1; the wireframe's 260 × 240 was a placeholder) | fog, regions and owners, attack alerts |
| selection | bottom centre | the width between | one thing: portrait, name, health, its queue (five slots), repeat and rally; many: one icon per kind with a count |
| commands | bottom right | 3 × 4 buttons of 64 px, 6 px apart | the selection's commands; keys R T Y U / F G H J / V B N M |

## Phone held sideways, 844 × 390 dp

![Phone wireframe](ui-wireframe-mobile.png)

The same areas, smaller, inside the safe area (44 dp off each side for the notch). Command buttons
are 48 dp, the design document's smallest touch target, with no key letters. The four quick buttons
— all army, idle villager, home base, last alert — sit at the right edge in a row over the grid: a
column of four 48 dp buttons does not fit between the top strip and the grid.

## Decisions

- **Keys (2026-11-29).** W A S D pan the camera, so the grid takes the block to their right:
  R T Y U / F G H J / V B N M, the grid's shape on the keyboard. Until the grid is drawn the game
  already uses those places: with villagers selected R house, T barracks, Y lumber camp; with a
  town center R trains a villager (Shift ×5) and G turns repeat on or off; `.` is the next idle
  villager.
- **The phone's bottom panels take 43% of the height** (168 of 390 dp), because three rows of 48 dp
  buttons need 152 dp: the grid folds away while nothing is selected (HUD v0).

## HUD v1 — the final look (phase 5, 2026-12-06)

![The HUD v1 in a 948 px wide window, a town center selected](hud-v1.png)

The design document's section 10 ("Arayüz görünümü"): dark wood panels edged in brass, information
on parchment, 64 px icons, Noto Sans to read and a serif with Turkish letters for headings. How the
HUD draws it (`src/hud/mod.rs`):

- **Panels** are wood lit from above, `#4a3524` at the top to `#2a1d12` at the bottom, with a 2 px
  brass `#b08d57` edge, a dark line just inside it, 3 px rounded corners and a soft shadow under
  them. Each large panel — the sovereignty bar, the selection panel, the command grid, the
  minimap's frame, the controls, the match's end, the match settings — has a **brass fitting** on
  each corner, 36 px (smaller on a panel too low for two), reaching 4 px past it. The fitting is
  drawn by `tools/ui/frame.py` (`assets/ui/frame/corner.svg`, one corner, mirrored for the others):

  ![One panel with its fittings](hud-frame.png)

- **Parchment** `#e8dcc0` shading to `#d6c6a0`, its text in ink `#2b2118`, is for what explains
  something: the command grid's tooltip, why an order did not happen, what a nation does.
- **The strip** is wood with a brass line along its foot. The age, in the heading face, and the
  controls' hint stand at its right. In a narrow window the items close up to 112 px each, the
  raid's time goes under the strip on a small plaque at the left, and below about 860 px the age
  goes under it on a plaque at the right.
- **The sovereignty bar** holds its caption (points, rate, a wonder's time) on the same panel, so
  it reads on any ground.
- **The selection panel** takes the room between the minimap and the grid, 560 px at most and
  380 px at least: narrower, its health bar shortens and the slots that do not fit are left out.
  With several things selected it drops the portrait and starts the kinds at its left edge.
- **The command grid** stands 8 px in from the window's corner so its fittings show whole. A slot
  with nothing in it is a faint recess, its brass worn, so the buttons stand out. A key letter and
  a selection's count sit on a small dark badge on the icon's corner, so they read on any picture.
- **Layers** (`ZIndex`): the panels 0, their fittings and badges 1, what opens over the HUD
  (a tooltip, the controls, the match's end, surrendering, a notice) 2, with its fittings 3.
- **Faces**: `assets/fonts/NotoSans-Regular.ttf` for everything read, `NotoSerif-Bold.ttf` for the
  age, the selected thing's name, the match's end and the match settings' titles (SIL Open Font
  License 1.1, `assets/fonts/OFL.txt`). A face that does not load falls back to the system's.

Faults, looked at in the game:

- The wood is a gradient, not wood: no grain. A grain texture needs a panel image the UI can
  stretch without smearing it (nine-slice), which the engine's UI has not got; noted for polish.
- Only seen in a 948 × 1028 window (the desktop tiles the game's window); the 1920 layout is held
  by the strip's and the selection panel's tests, not yet by a screenshot.
- The fittings are small against the large panels (the match settings); they are sized for the
  bottom panels.
- The phone's layout is not drawn in v1 yet (phase 6).

## The match settings (phase 5, 2026-12-06)

![The match settings, a plateau for two](match-settings.png)

The window's first screen (`src/hud/match_setup.rs`; design document, section 8, "Maç ayarları"):
the map — a template at a size from a seed, or a test map —, the sovereignty target (3,000, 6,000,
9,000 or off), wonder victory, the starting age, the population cap, and each player's nation, one
row each. Every value is a button; a click moves it on to the next, round again after the last. A
test map's size and seed are its own and shown dimmed. The parchment at the right is what the
player's nation does, or the nation of the player button under the pointer. Start makes the map;
one that cannot be made is said above Start, and the screen stays.

Faults: a click only moves forward (a long list, the maps, goes round to come back); the seed is
a number to click through, not to type; 2 v 2 is played every one for themselves until teams come
(phase 8); with two players the panel is half empty under them, and the parchment
runs well past its text.
