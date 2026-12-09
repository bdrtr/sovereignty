# Icons v2 — flat

Every icon the HUD shows — the 4 resources, the orders of the command grid and the work beside the
pointer, 45 units, 41 buildings, 81 technologies and the 4 ages, 201 in all — drawn flat for the
glass look (roadmap phase 7, 2026-12-09; the owner chose the flat style over line, glyph and
half-flat ones): a few flat colours from one palette, no gradient, no shadow, no outline, soft
rounded shapes, a part told from its neighbour by its colour or by the darker tone of it. Each is
kept at 128 px (`assets/ui/icons/<name>.png`) and 64 px (`<name>@64.png`, what the HUD loads), both
rendered from the vector drawing, so the 64 px one is drawn at its size rather than shrunk.

They replace v1 — painted sheets generated on Artlist (phases 1–2), the rest drawn from the grey-box
models in Blender (phase 7), and the technologies as their subject's icon again with a brass badge —
which was three hands on one grid, warm-lit and dark-outlined for the wood and brass panels.

```
python3 tools/ui/flat/icons.py                     # draws all 201 into assets/ui/icons/
python3 tools/ui/flat/icons.py villager farm       # only these
python3 tools/ui/flat/icons.py --check             # every unit, building and technology has a drawing,
                                                   # and every icon file is made by one
python3 tools/ui/flat/icons.py --sheet out.png units riders   # a sheet of groups or names
```

| file | what it holds |
|---|---|
| `tools/ui/flat/kit.py` | the palette, the shapes (rect, circle, polygon with soft corners, stroke, group, mirror, place), rendering through `rsvg-convert`, the sheets |
| `tools/ui/flat/people.py` | a figure from the waist up — its body (tunic, mail, surcoat, plate, leather, robe, coat, kaftan, lamellar, scale), its hat (straw, cap, helm, kettle, morion, great helm, hood, turban, börk, Mongol hat, spangenhelm, shako, cowl) — its weapons and shields, a banner, a horse side on and a rider for it |
| `tools/ui/flat/units.py` | the units on foot and on horseback |
| `tools/ui/flat/things.py` | siege engines, carts and wagons, the locomotive, the ships |
| `tools/ui/flat/buildings.py` | the buildings, seen from the front |
| `tools/ui/flat/orders.py` | the resources, the orders, the pointer's work, the ages |
| `tools/ui/flat/techs.py` | the technologies, and the badges |
| `tools/ui/flat/registry.py` | every icon by its name, and its group on the sheets |

## The palette

Mid and light tones: the icons stand on dark glass, where a dark part would sink. Each colour has a
darker tone for a plane turned away or a part set into it.

| name | base | dark | for |
|---|---|---|---|
| `TEAM` | `#4f8af7` | `#3466d1` | the player's colour: tunics, banners, shields, sails — as on the models |
| `SKIN` | `#f2c6a0` | `#d9a07a` | faces and hands (faceless: the head is a disc) |
| `STEEL` | `#e1e7ef` | `#a9b5c6` | blades, helmets, mail |
| `IRON` | `#97a2b3` | `#717c8e` | tools, barrels, rails |
| `WOOD`, `TIMBER` | `#d39a66`, `#a8744b` | | shafts and planks; beams and posts |
| `GOLD` | `#f8cb4a` | `#d9a31c` | coins, crowns, trims, the badges |
| `RED` | `#ef6058` | `#c4443e` | the alarm, cancel, roofs of brick |
| `STONE`, `PLASTER`, `ROOF`, `THATCH` | `#d9d3c7`, `#f4ebd9`, `#e6845c`, `#f0c46b` | | walls and roofs |
| `GREEN`, `FOREST`, `GRASS`, `SOIL`, `WATER` | | | fields, hoods, the ground under a road, the sea |
| `FIRE`, `SMOKE`, `SOOT` | | | flames; smoke; holes, cannon iron and rails, used small |

## What they show

![Units on foot and riders, at 96 and 48 px on the HUD's buttons](icons-people.png)

**People.** A figure from the waist up, a little left of the middle, its right hand holding what
it fights with; a line's ranks told apart by armour and hat as much as by weapon: militia a cap, a
club and a wooden shield; spearman a helm, spear and blue shield; pikeman a kettle hat, mail, a
leaning pike; halberdier plate, morion, halberd. Swordsman, long swordsman (great helm, two-handed
sword), guard (plume, heater shield). Archer a hood and bow; longbowman a bow taller than he is;
crossbowman and heavy crossbowman (plate and a pavise). The nations' own: the janissary's börk and
musket, the cataphract's gilded spangenhelm and scale on man and horse, the keshik's lamellar and
horsetail lance, the mangudai's bow at a gallop, the royal knight's crowned helm. **Riders** sit a
horse side on: the light cavalry's lance and pennant, the company's banner, armour and caparisons
for the heavier.

![Siege engines, carts and ships](icons-things.png)

**Things that roll or float**, side on and facing right: ram, mangonel, cannon (bronze), field gun
(steel), the şahi cannon (gold), the Greek-fire siphon; the ox cart, horse wagon on its rails, the
Mongols' packed ger, the caravan's camel, the locomotive; nine ships on a band of water.

![Buildings](icons-buildings.png)

**Buildings** from the front, each with what it is for before it: logs and an axe at the lumber
camp, gold and a pickaxe at the mining camp, the mill's sails, the market's striped awning, an
anvil at the blacksmith's, a horse at the stable's door, a target for the archery range. Roads and
rails go away from the viewer; the star fort is seen from above. Of no faith: the temple is a
domed rotunda, the ages' crowns carry no cross or crescent; the külliye's dome and minarets are
the Ottomans' own building.

![Resources, orders, the pointer's work and the ages](icons-orders.png)

**Orders** are things to do, not glyphs: a boot to move, a raised hand to stop, crossed swords,
a hammer and saw, a flag planted, the gate with a gold arrow in or out, a torch to delete; the four
stances (a thrusting sword, a shield, a spear planted, a white flag). **The ages**: an open crown on
a cushion, a closed crown on it, the closed crown in a gold laurel wreath, a small crown on a
cogwheel.

![Technologies, the lines' upgrades and the tiers](icons-techs.png)

**Technologies** show what they are about — the double axe, the two-man saw, the plough, a scroll
of people for the census, a drum for drill, a post horn for the relays, a flask for chemistry, a
compass, a paddle wheel. Where one improves a single thing, that thing's own icon is drawn smaller
with a gold badge: two chevrons for a line's upgrade (and Firearm Reform's riflemen), a numeral for
the blacksmith's second and third tiers, a star for the Devşirme, the Imperial Gunners and the
Fortified Bastions.

## On a phone

![Every icon as a phone shows it: 78 px, then at half that, the squint test](icons-phone.png)

`tools/ui/phone_icons.py` draws every icon as the phone of phase 6 shows it — a 64 px button is 78
frame pixels on a Redmi Note 12 Pro held sideways — on the HUD's button, and again at half that
size for the outline alone:

```
python3 tools/ui/phone_icons.py docs/art/icons-phone.png --columns 15
```

The buttons no longer light the middle behind an icon: that was for the painted icons' dark
outlines on the dark wood (phase 6); the flat ones are light on the glass.

What is weak: at half size the badges' chevrons and numerals become a gold dot, and a line's ranks
(spearman, pikeman) and the two crossbowmen are told apart mostly by their names on the tip; the
aggressive stance's thin sword; the dockyard's ribs read as a cage. The heads have no faces.

## Rules

- **One palette.** A new icon takes its colours from `kit.py`; a colour not there is added there,
  with its darker tone, or not used.
- **Team colour.** `TEAM` is the player's blue, as on the models. Another player's icon would be the
  same drawing with `TEAM` swapped: a drawing, not a recoloured picture.
- **Reading at size.** Every icon is looked at at 64 px on a button (the sheets above) and on the
  phone sheet before it goes in; no part thinner than 3 units of the 128-unit square.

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

## The game's own icon

What a phone's launcher, the store, a browser tab and the desktop window show (2026-12-09,
`tools/ui/flat/app_icon.py`): the Sovereignty age's wreath and crown, the HUD's icon, on the main
menu's deep slate, lit a little above the middle as the menu and the browser's loading page are.
At a launcher's size the wreath's leaves floated apart on their own, so here they grow from two
thin branches inside their ring (the HUD's 64 px icon keeps none: there they read as a wreath
already), meeting at the bottom and tied there with a ribbon in the crown's red.

- `docs/store/icon-512.png`: the store's, a full square (the store rounds the corners).
- `android/res/`: the launcher's adaptive icon (`android/Cargo.toml` names it), the slate
  behind, the wreath in front inside the 66 dp circle every launcher's mask keeps, and a
  monochrome layer for Android 13's themed icons, its crown's red half clear so the arches show.
- `web/favicon.png` (64 px): the crown alone, filling the square. A tab shows it at 16 px, where
  the whole emblem was a red spot in a gold ring.
- `assets/ui/app-icon.png` (256 px, built into the game for the window).

![The icon as the store rounds it, as a round and a squircle launcher cut it, themed, at 48 px, and the tab's crown at 16 px](app-icon.png)

Checked on the emulator's launcher (Android 15, a circle): it reads beside the system's apps.
Fault: the ribbon's ends are small; at 48 px they are a red dot under the wreath.
