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
| minimap | bottom left | 260 × 240 px | fog, regions and owners, attack alerts |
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
