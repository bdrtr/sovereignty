# Icons v0

36 icons for phase 1: the resources, the four buildings and five units of the core prototype, the
commands of the 3 × 4 grid, and the work a right click would start, shown beside the pointer
(`hud/cursor.rs`). The design document wants 64 × 64 px icons on dark wood and brass
panels (section 10); each icon is kept at 128 px (`assets/ui/icons/<name>.png`) and 64 px
(`<name>@64.png`).

![The 32 icons at 64 px, doubled, on the panel colour](icons-v0.png)

| sheet | icons, row by row |
|---|---|
| 1 — units and buildings | `food` `wood` `gold` `population` · `town_center` `house` `barracks` `lumber_camp` · `villager` `militia` `archer` `light_cavalry` · `scout` `idle_villager` `gather` `build` |
| 2 — commands | `move` `stop` `attack` `repair` · `rally_point` `repeat` `garrison` `ungarrison` · `delete` `stance_aggressive` `stance_defensive` `stance_ground` · `stance_passive` `patrol` `research` `cancel` |
| 3 — work (the pointer's) | `chop` `hunt` · `mine` `carry` |

## How they are made

Each sheet is one generation on Artlist — sixteen icons drawn together keep one hand. GPT Image 2.6
(Flare, high quality, 2K, transparent background), square. Sheet 1 is text-to-image; sheet 2 is the
same model's image-to-image with sheet 1 as its style reference. Two takes of each; the kept ones
are `assets/ui/icons/source/`. Cost: 220 + 320 credits (2026-11-29).

`tools/ui/cut_icons.py` cuts a sheet: it finds the islands of opaque pixels, joins each to the grid
cell its centre falls in (an icon drawn in pieces — a sword and its speed lines — stays one), and
centres every icon on a square canvas. It refuses a sheet with an empty cell.

```
python3 tools/ui/cut_icons.py assets/ui/icons/source/sheet1-units-buildings.png food wood gold population town_center house barracks lumber_camp villager militia archer light_cavalry scout idle_villager gather build
python3 tools/ui/cut_icons.py assets/ui/icons/source/sheet2-commands.png move stop attack repair rally_point repeat garrison ungarrison delete stance_aggressive stance_defensive stance_ground stance_passive patrol research cancel
python3 tools/ui/cut_icons.py assets/ui/icons/source/sheet3-work.png chop hunt mine carry --grid 2
```

**Sheet 1 prompt.** A set of 16 game interface icons for a medieval real-time strategy game, laid
out in a 4 by 4 grid with wide empty transparent gaps between them; every icon stands alone, centred
in its own cell, never touching another. Transparent background. Style for all 16, identical:
stylised low-poly look, flat colour with soft gradients, bold silhouette readable at 64 pixels, a
thin dark brown outline, warm late-afternoon light from the upper left, three-quarter view for
objects. No frame, no border, no plate behind the icons, no text, no letters, no numbers. Palette:
earthy medieval tones (timber brown, straw thatch, cream plaster, grey stone, dark iron, gold), with
royal blue (#0443FF) wherever a team colour belongs (banners, tunics, shields). Then one line per
row naming each icon and what it shows (the table above, left to right): a basket of bread, meat and
berries; three chopped logs; gold nuggets and coins; three figures; a timber-and-stone hall with a
blue banner; a thatched cottage; a palisaded hall with crossed spears; a timber shed with logs and
an axe; a peasant with an axe; a spearman with a round blue shield; a hooded archer drawing; a
horseman with a lance and a blue pennant; a light rider galloping; a villager asleep against an
axe; a sickle over a basket; a hammer over a beam.

**Sheet 3** (2 × 2, image-to-image with sheet 1 as the style reference, 160 credits,
2026-11-30): a woodcutter's axe biting into a log, chips flying; a hunting spear crossed with a short
bow; an iron pickaxe on a grey rock veined with gold; a small handcart with a sack and logs.

**Sheet 2 prompt.** The attached image is a style reference only; a new sheet of 16 icons in
exactly its style, size and grid, same constraints. A boot striding with a motion trail; a raised
gauntleted hand; two crossed swords; a mallet crossed with a saw; a blue flag planted in the ground;
two curved wooden arrows in a circle; a palisade gate with a blue arrow in; the same with the arrow
out; a burning torch; a sword thrust with speed lines; a blue kite shield; a spear planted upright;
a white flag; two footprints with a double-headed arrow; an open book with a quill and ink; a red
brushed X.

## Rules

- **Team colour.** The royal blue in the icons is the player colour, as on the models. Another
  player's icon is the same picture with that blue recoloured; the recolouring arrives with the
  selection panel (HUD v0).
- **Reading at size.** Every icon is checked at 64 px on the panel colour (the picture above). The
  weakest are `stance_ground` and `delete`, both thin upright shapes; they stay for v0.
- **The style is painted, not low-poly.** The models are flat low-poly; the icons came out as a
  painted illustration of them. On the panels (dark wood, parchment) the two sit well together; if
  the finished models read as a different world, the icons are made again from renders of them.
