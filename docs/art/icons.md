# Icons v1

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

**v1** (phase 2, 2026-12-01) adds 53: the phase's buildings and units, every technology, the two
ages to advance into, upgrading a building, the logistics view and a cart's route.

![The 53 icons of v1 at 64 px, doubled, on the panel colour](icons-v1.png)

| sheet | icons, row by row |
|---|---|
| 4 — buildings | `mining_camp` `mill` `farm` `granary` · `track` `stone_road` `wooden_fence` `watch_tower` · `archery_range` `stable` `blacksmith` `market` · `arrow_tower` `wooden_wall` `wooden_gate` `ox_cart` |
| 5 — units and technologies | `standard_bearer` `swordsman` `caravan` `spearman` · `pikeman` `long_swordsman` `crossbowman` `cavalry_company` · `wheelbarrow` `hand_cart` `census` `double_axe` · `bow_saw` `two_man_saw` `plow` `irrigation` |
| 6 — technologies and orders | `three_field_system` `gold_mining` `deep_gallery` `iron_casting` · `fletching` `scale_armor` `horse_armor` `leather_vest` · `trade_routes` `axle_grease` `big_granary` `kingdom_age` · `empire_age` `upgrade` `logistics` `haul` |
| drawn | the five upgrade lines (`spearman_line` … `cavalry_company_line`): the unit they make with a brass badge of two upward chevrons, by `tools/ui/line_icons.py` |

The command grid names a technology's icon by its id, advancing by the age (`kingdom_age`), an
upgrade `upgrade`; the HUD falls back to `research` for a name with no icon. Known fault: the
kingdom age's crown carries a cross, wrong for the Ottomans (the empire age's has a crescent); to
redraw with the nations' own icons (phase 3).

## On a phone (phase 6, 2026-12-08)

![Every icon as a phone shows it: 78 px, then at half that, the squint test](icons-phone.png)

The legibility test (roadmap, phase 6). On the phone `phone_shot` takes (a Redmi Note 12 Pro held
sideways) a 64 px button is 78 frame pixels, about 7 mm under the thumb; `tools/ui/phone_icons.py`
draws every icon at that size on a button as the HUD fills it, and again at half that size for
the outline alone.

```
python3 tools/ui/phone_icons.py docs/art/icons-phone.png --columns 15
python3 tools/ui/phone_icons.py /tmp/bare.png --columns 15 --bare   # the buttons as they were
```

What it found, and what was done:
- **On bare ink the painted outlines were lost.** The icons are drawn with dark outlines, and the
  buttons' ink is nearly as dark: the thin tools (`bow_saw`, `two_man_saw`, `hunt`,
  `stance_ground`, `plow`) all but vanished, and the brown of the wooden buildings and the horses
  (`barracks`, `lumber_camp`, `scout`) sank into it. The icons were not redrawn: a button showing
  one is now lit behind it, a warm light at the centre fading to the ink at the corners
  (`src/hud/mod.rs`, BACKLIGHT). An empty slot stays unlit, which also tells it from a full one.
  A light halo round each icon was tried too: it read better at the squint size but made the
  paintings look like stickers.
- **The rest reads at 78 px**, each by its own shape: the infantry by their weapons, the stances,
  the gate's arrows in and out, the crowns.
- **At half size**, what goes is small detail: the upgrade lines' chevron badge (still a yellow
  disc), the gate against the wall, militia against swordsman. Each pair shows a name on the tip,
  and at the phone's real size they are told apart; kept.
- Not yet looked at on the phone itself, in a match.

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
python3 tools/ui/cut_icons.py assets/ui/icons/source/sheet4-buildings.png mining_camp mill farm granary track stone_road wooden_fence watch_tower archery_range stable blacksmith market arrow_tower wooden_wall wooden_gate ox_cart
python3 tools/ui/cut_icons.py assets/ui/icons/source/sheet5-units-techs.png standard_bearer swordsman caravan spearman pikeman long_swordsman crossbowman cavalry_company wheelbarrow hand_cart census double_axe bow_saw two_man_saw plow irrigation
python3 tools/ui/cut_icons.py assets/ui/icons/source/sheet6-techs.png three_field_system gold_mining deep_gallery iron_casting fletching scale_armor horse_armor leather_vest trade_routes axle_grease big_granary kingdom_age empire_age upgrade logistics haul
python3 tools/ui/line_icons.py
```

**Sheets 4–6** (v1): GPT Image 2.6 (Flare, high, 2K, transparent), image-to-image with sheet 1 as
the style reference, one take each, 160 credits a sheet (480, 2026-12-01). Each prompt opens as
sheet 2's — "a style reference only; a new sheet of 16 icons in exactly its style … every cell
filled" — and names the sixteen row by row: sheet 4 the mining camp (a shed by a gold-veined rock
and a pickaxe), the mill (a stone mill house with a millstone and a flour sack), the farm (a fenced
plot of furrows), the granary (on stone piers), the track (a rutted dirt path), the stone road
(flagstones between kerbs), the fence, the watch tower, an archery target, a stable door with a
horse, an anvil, a striped market stall, a round stone arrow tower, a log palisade, its gate, and
the ox cart; sheet 5 the eight soldiers from the waist up in blue, then a wheelbarrow, a hand cart,
a census scroll, a double axe, a bow saw, a two-man saw, a plough and an irrigation sluice; sheet 6
three fields, a pickaxe and lantern on gold, a mine mouth, iron poured, fletched arrows, scale
armour, a barded horse, a leather vest, pack animals on a road to a domed town, a wheel with a
grease pot, a granary with a blue up arrow, a crown on a cushion, an imperial crown with a
crescent, a building with gold chevrons, a map of joined towns, an ox cart between two arrows.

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

## Banner motifs

The four nations' motifs, drawn as vector shapes by `tools/ui/motifs.py` rather than generated, so
each is a clean one-colour mask — white on clear — that whatever shows it tints: gold on a banner
in the owner's colour, or white on the panel. `assets/ui/motifs/<nation>.svg` is the drawing,
`<nation>.png` 128 px and `<nation>@64.png` 64 px.

![The four motifs in gold on a blue and a red player's banner, and each at 64 px on the panel](motifs.png)

| nation | motif |
|---|---|
| `ottoman` | a crescent opening right, a five-pointed star in its mouth |
| `mongol` | the *tug*: a spear blade over a disc and cross-guard, the horsetail falling in strands to a ragged end |
| `byzantine` | the Palaiologan tetragrammic cross: a cross of equal flared arms between four firesteels, the left two turned about |
| `england` | a lion passant guardant: walking left, face to us, the near forepaw raised, the tail curled to a tuft |

```
python3 tools/ui/motifs.py
```

Known faults: the lion's eyes and mouth are lost below 128 px; the firesteels are drawn as the
Byzantines drew them, B-shaped, so they read as letters. Nothing shows the motifs yet — the banners
on the models and the nation screen are where they belong.

## The blacksmith's later tiers (phase 7, 2026-12-08)

The blacksmith's five technologies each have a second and a third tier (`fletching_2`,
`fletching_3`, …), ten that fell back to `research`. `tools/ui/tier_icons.py` draws them from the
first tier's own icon with the upgrade lines' brass badge, carrying the tier's Roman numeral —
bars with serifs joined as on a coin — instead of the chevrons: one with the rest, and no
generation.

![The first tiers, their second and third, and an upgrade line's chevrons for comparison; at 128 and 64 px](icons-tiers.png)

At 64 px the three bars of III stand close; they still read apart from II.

## The rest, drawn from the models (phase 7, 2026-12-08)

Artlist's sign-in failed on its side, and the owner chose to draw every missing icon in Blender —
the units too, knowing they would be plainer than the painted set. 32 units, 22 buildings and 46
technologies had none.

**Units and buildings** (`tools/blender/icons.py`, then `tools/ui/model_icons.py`): each model as
the game has it (`assets/models/blockout/`, else a nation's), the player colour in the painted
icons' blue `#2B55B5`, seen in orthographic from the front and a little to the left — a soldier on
foot from the waist up, a rider from the side where its horse shows, a building from above —
warmly lit from the top left with a cool rim light, its edges inked (Blender's Freestyle, so a low
model's few faces read as drawn rather than as boxes), on nothing. A wall is a run of three pieces
and a gate stands between two of its wall's, as one piece alone reads as a tower. Four things the
game draws without a model — the Mongols' ger cart, the bridge, the wagon rail and the siege
workshop — are built for their icons alone (`tools/blender/icon_props.py`). The finishing crops each
render to what it shows, gives it the painted set's margin and a soft dark edge, and writes it at
128 and 64 px.

![The 54 units and buildings drawn from their models, at 64 px on the command grid's buttons](icons-models.png)

**Technologies** (`tools/ui/tech_icons.py`): what a technology is about — the unit, the building or
the ship it improves, by that thing's own icon, painted or drawn — with the line icons' brass badge
carrying a four-pointed star: Compass a transport, Magna Carta a villager, Tümen a keshik. Firearm
Reform, which turns three lines' soldiers into riflemen, is the rifleman with the upgrade lines'
chevrons (`line_icons.py`), as are the Empire age's five lines.

![The technologies' icons, and the new upgrade lines', at 64 px](icons-techs.png)

**The ages** (`icon_props.py`, 2026-12-09): the four ages' emblems drawn together, of no nation's
faith — the painted kingdom crown bore a cross and the empire's a crescent, and the Sovereignty and
Industrial ages had none (the grid showed `research`). The Kingdom an open crown of six points with
a crimson cap on a cushion; the Empire a closed crown, four arches over its cap and an orb; the
Sovereignty a closed crown before two crossed sceptres; the Industrial a small crown on a steel
cogwheel's hub.

![The four ages' emblems, at 128 px and on a button at 64](icons-ages.png)

Every unit, building, technology and age now has its icon. What is wrong: the soldiers drawn from the
grey-box models are boxes and sticks beside the painted soldiers — a horse a blue box on four
posts — and the two sets sit side by side on the same grid; a technology about a unit is that unit
again, told apart by its badge alone; the ages' cushion is faceted. The painted
set's style would come back with generation, when Artlist's sign-in works.

