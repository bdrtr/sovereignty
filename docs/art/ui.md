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

## The glass look (phase 7, 2026-12-09)

![The glass HUD in a 948 px wide window, the tutorial's first step](glass-hud.png)

The owner asked for the old style to give way to frosted glass and a modern look (2026-12-09), over
the design document's section 10 and HUD v1 below, whose layout still holds. Every box is built in
`src/hud/mod.rs`:

- **Panels** are frosted glass: what is behind them blurred (the engine's `BackdropBlur`, a 14 px
  deviation), tinted `#283040` at 62 % at the top to `#141922` at 74 % at the bottom, a 1 px white
  hairline at 14 % round them, 10 px corners and a soft shadow (black at 35 %, 6 px down, 24 px
  wide). No fittings on the corners.
- **Thick glass**, `#1f2632` at 90 % to `#11151c` at 95 %, for what opens over the HUD (the
  settings, the technology page, the statistics) and what explains something (a tooltip, a notice,
  the tutorial's card, the carriers' line): the HUD under it would read through the usual.
- **Buttons** are `#2a3242` at 80 %, the hairline, 6 px corners; under the pointer `#3b4659`;
  pressed, or a setting in force (the stance, repeat, the replay's speed, the logistics view),
  `#6b5426`, the accent darkened. The quick buttons stand on the scene and are frosted themselves.
  An empty command slot is a faint recess, black at 20 %, its hairline at 5 %.
- **Text** is `#eef1f5`; headings are Noto Sans Bold (the serif is gone,
  `assets/fonts/NotoSans-Bold.ttf`). The **accent**, gold `#e2b85c`, marks what is chosen or under
  way: the nations' motifs, the technology page's tab, a research's bar; a slider fills with it
  darkened.
- **A block of words on a panel** — a nation's sheet in the match settings — is a clear recess,
  black at 30 %: a frosted box on its panel's layer would show the scene through the panel (the
  engine blurs a layer once, right before its first frosted box).
- **The main menu** is a deep slate lit a little above the middle (`#1d2635` to `#07090d`), the
  title white, the motifs gold; the browser's loading page matches it (`web/index.html`). The cog
  is redrawn flat and light (`tools/ui/gear.py`).
- **Layers** as before, the fittings' place now the badges' only: the panels 0, the badges 1, what
  opens over the HUD 2, its badges 3.

Found on the way, in the engine: the UI painted its trees in `Entity` order, which puts a recycled
id (a higher generation) after every fresh one, so a screen spawned after another was taken off had
its first nodes over its later ones — the match settings' panel over its own Start and Back. Gizmo
paints them in spawn order now (the allocator's birth numbers).

The icons followed, the same day: all 201 drawn flat from one palette ([icons.md](icons.md),
"Icons v2 — flat"), and the attack's dart and the tutorial's arrow flat, rimmed in the glass's dark.
A button no longer lights its middle behind an icon.

Faults: every layer with a frosted box
costs a blur of the frame (in a match the HUD's, and a tooltip's or a page's over it), not yet
measured on a phone; the glass takes nothing of the player's colour.

## HUD v1 — the final look (phase 5, 2026-12-06)

*Its look was replaced by [the glass look](#the-glass-look-phase-7-2026-12-09) on 2026-12-09: the
wood, the brass and its fittings, the parchment and the serif below are gone; the layout holds.*

![The HUD v1 in a 948 px wide window, a town center selected](hud-v1.png)

The design document's section 10 ("Arayüz görünümü"): dark wood panels edged in brass, information
on parchment, 64 px icons, Noto Sans to read and a serif with Turkish letters for headings. How the
HUD draws it (`src/hud/mod.rs`):

- **Panels** are wood lit from above, `#4a3524` at the top to `#2a1d12` at the bottom, with a 2 px
  brass `#b08d57` edge, a dark line just inside it, 3 px rounded corners and a soft shadow under
  them. Each large panel — the sovereignty bar, the selection panel, the command grid, the
  minimap's frame, the controls, the match's end, the match settings — has a **brass fitting** on
  each corner, 36 px (smaller on a panel too low for two), reaching 4 px past it. The fitting is
  drawn by `tools/ui/frame.py` (`assets/ui/frame/corner.svg`, one corner, mirrored for the
  others; both removed with the glass look).

- **Parchment** `#e8dcc0` shading to `#d6c6a0`, its text in ink `#2b2118`, is for what explains
  something: the command grid's tooltip, why an order did not happen, what a nation does.
- **The strip** is wood with a brass line along its foot. The age, in the heading face, and the
  controls' hint stand at its right. In a narrow window the items close up to 112 px each, the
  raid's time goes under the strip on a small plaque at the left, and below about 860 px the age
  goes under it on a plaque at the right.
- **The sovereignty bar** holds its caption (points, rate, a wonder's time) on the same panel, so
  it reads on any ground.
- **An attack off the screen** (2026-12-08) is said for four seconds under the sovereignty bar on
  a panel edged in the alarm's red `#c8352a` instead of brass, its words in a light red in the
  heading face: "Your base is under attack!" or "You are under attack!". While the fight goes on,
  a red dart edged in brass stands at the screen's edge toward it, 56 px (72 on a touch screen),
  kept below the warning's place so it never covers the top panels; a click or a tap takes the
  camera there. The minimap rings the fight in red, the ring beating. The dart is drawn by
  `tools/ui/alert_arrow.py` (`assets/ui/frame/alert_arrow.svg`, pointing right, turned by the HUD):

  ![The edge arrow turned eight ways](alert-arrow.png)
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
- The phone's layout: below.

## HUD v1 on a phone (phase 6, 2026-12-08)

![The HUD on a phone held sideways, a town center selected](phone-hud.png)

![The match settings on the same phone](phone-match-settings.png)

A Redmi Note 12 Pro held sideways (1428 × 642 frame pixels, 1.64 per dp, a camera hole of 80 px at
the left), drawn without the phone by `cargo run --release --bin phone_shot -- out.png` (its
`--frame`, `--density`, `--safe` give another phone; `--settings` the match settings; `--mouse` a
computer's screen, its roomy layouts). How the HUD
fits a phone (`src/hud/mod.rs`, `room`):
- **The safe area.** Every panel is laid out in what the system leaves uncovered — clear of the
  camera hole, the rounded corners, a navigation bar. The world is still drawn under them.
- **48 dp.** The interface shrinks to the screen, but on a touch screen not below 0.75: a 64 px
  button is then 48 dp, the design document's smallest touch target. Every button a finger presses
  is 64 px there: the command grid, the quick buttons (54 px with a mouse), Build here / Lay it /
  Cancel, the haul line's Cancel, the match settings.
- **Folding.** The command grid folds away while it has nothing in it, and the quick buttons come
  down to the corner; its keys' letters are not shown, nor F1's hint on the strip.
- **The match settings** take the compact layout: buttons three to a row, four on a screen wide
  enough to keep each 236 px (a phone held sideways, 1164 × 524), each saying its own name; the
  map's preview, the nation's sheet and Start along the bottom (the preview as tall as the strip,
  none where the strip is under 72 px). The sheet shows as many of the nation's things as fit
  whole, a page at a time: its last line says how many more ("› 4 more"), a tap on it turns to
  them, and on the last page ("› From the start") back. Three to a row on a phone left the sheet
  four lines, a nation's name and two of its things (2026-12-09); four leave it nine, six
  things to a page: the Ottomans' sixteen are three pages.
- A touch screen is one of two things: a phone (`hud::TouchScreen`, put in on Android and in a
  browser whose primary pointer is coarse) or a screen last used with a finger. On a phone all of
  the above holds from the first frame (until 2026-12-08 the quick buttons' size, the folding and
  the letters waited for a finger on the map); a tapped button is lit only while it is pressed.

What is wrong with it:
- The bottom panels take 45% of the height on the right (the grid and the quick row), 35% in the
  middle. The world above them is still a third of the screen; a smaller grid would need smaller
  buttons than a finger takes.
- The minimap's 200 px are more than a phone needs and the selection panel's portrait is large;
  both could shrink on a phone, which would give the view back some room.
- The phone has no way to the controls' sheet (F1) or to surrender (F10): both are keys. A menu
  button (or Android's Back) belongs to the pause menu of phase 7.
- Only looked at in pictures and in a short play on the phone, not in a match played with a finger.

## In the browser (phase 6, 2026-12-08)

![The match in Chrome on a laptop, with a mouse](web-desktop.png)

![The match in Chrome on a phone held sideways (873 × 393 CSS pixels at 2.75)](web-phone.png)

The same HUD: the page tells the game whether the screen is first of all a touch screen
(`(pointer: coarse)`), and it is laid out as on the desktop or as on the phone above. Drawn by a
headless Chrome, `node tools/web-shot.mjs` (`--size 873 393 --scale 2.75 --touch` for the phone,
`--click`/`--tap` on Start). The frame is drawn with at most 1920 × 1080 pixels; the phone's
2400 × 1080 is drawn at 2146 × 966 and stretched, which softens its text a little. The page does
not cover a phone's camera hole (no `viewport-fit=cover`): the engine does not know the browser's
insets, so the browser keeps the page clear of it.

![A villager selected in the browser: its ring, its bar, and every unit's shadow](web-selection.png)

The browser's reduced path (one cascade of the sun's shadow, as Android's) grounds the units with
their own shadows, so they need no blob under them; the selection ring is a mesh and is drawn on
every path.

## The match settings (phase 5, 2026-12-06)

![The match settings, a plateau for two](match-settings.png)

The window's first screen (`src/hud/match_setup.rs`; design document, section 8, "Maç ayarları"):
the map — a template at a size from a seed, or a test map —, the Industrial Age (on or off), the
sovereignty target (3,000, 6,000, 9,000 or off, and 8,000 with the Industrial Age), wonder victory,
the starting age, the population cap, and each player's nation, one row each. Every value is a
button; a click moves it on to the next, round again after the last. Turning the Industrial Age on
or off brings the target to that one's default (8,000 or 6,000), and a start in it back an age. A
test map's size and seed are its own and shown dimmed. The sheet at the right is what the
player's nation does, or the nation of the player button under the pointer. Start makes the map;
one that cannot be made is said above Start, and the screen stays.

**The map's preview** (2026-12-09, the owner's wish: "oyun girişinde haritaların ön gösterimi
olmalı"; `src/hud/map_preview.rs`) stands over the sheet: the map picked, made as the match would
make it, drawn 200 px square the way the minimap draws a match — the same ground (the terrain
swatches, the water's two depths, lighter up a hill) — with a thin light line where two regions
meet, each player's start region washed in their colour, the forests as dark clusters, gold mines
gold (a rich region's larger), berry bushes, game and fish as small dots, and each base a square of
its player's colour in a white rim. It is made again whenever the map, its size or its seed
changes, so a seed can be chosen by looking; a map that cannot be made leaves it dark. 240 px
across in the roomy layout, at the top of the right column; the sheet under it pages as the
compact one does.

Faults: a click only moves forward (a long list, the maps, goes round to come back); the seed is
a number to click through, not to type; 2 v 2 is played every one for themselves until teams come
(phase 8); with two players the panel is half empty under them; the preview shows what the map
lays, not what each base is given (its own wood, gold and food round it are the rules', laid when
the match starts among its buildings), so a start region looks bare, and a test map, which lays
nothing of its own, shows only its ground.

## The settings menu (phase 7, 2026-12-08)

The player's own settings (`src/hud/settings.rs`, kept by `src/prefs.rs`): a cog at the
window's top right — the strip's right end in a match, alone on the match settings screen; 40 px,
56 on a touch screen, hanging below the strip — or F9 opens a panel over everything, the screen
behind it dimmed. Two columns: the sound's five sliders (all sound, music, effects, interface,
voices), and the graphics quality (Low, Medium, High), the language (the system's, English,
Türkçe), the camera's speed (a slider, ×0.5 to ×2) and edge panning (on, off); then "Controls
(F1)", which opens the controls panel (in a match, with a keyboard), and Close. A slider is the
button filled with the darkened accent to its value, its value written over it; every other value
is a button that a click moves on. Its panel is thick glass over the veil, as what is behind it
read through the usual. The cog is drawn by `tools/ui/gear.py` (`assets/ui/frame/settings.svg`):

![The cog at the strip's 40 px, a phone's 56 px, and large](settings-button.png)

![The menu over the match settings, in Turkish](settings-menu.png)

In a match played, the match stops while the menu is open (since 2026-12-09; "Pausing", below).

Faults: a slider has no handle, only its fill; a phone's notch strip is left out of the veil.

In a match, beside Close, the way out (the owner's wish, 2026-12-09): "Leave the match" (asks
again, then surrenders and goes to the main menu), or "Main menu" where nothing is at stake; and
on the desktop "Quit", asking again while a match is played.

## Pausing (phase 7, 2026-12-09)

A match played stops at Space, or at a button at the strip's right end, left of the technology
page's (`src/hud/pause.rs`), and goes on at either again; the settings menu stops it while it is
open. Stopped, no step is taken and the engine's clock stands with the match's (`app`,
`match_rate`): the computer players think nothing, every unit holds its pose mid-stride, smoke and
dust hang where they were. The camera, the selection and the HUD go on, and orders can be given:
they wait, queued, and are carried out the moment the match goes on. A plaque under the
sovereignty bar says "Paused" and how to go on (Space; on a touch screen, the button). A replay
keeps its own pause and pace (its ×2 and ×4 now quicken the clips and the smoke with the units,
which until then walked a replay at ×4 on legs going at ×1), and a match given up goes on until
the surrender is carried out. Only a match played on this machine stops: a networked one (phase 8)
will need everyone in it to agree.

The button's two faces — two bars while the match goes, a triangle while it is stopped, on the
accent's fill — are drawn in the cog's manner by `tools/ui/pause.py`
(`assets/ui/frame/pause.svg`, `play.svg`):

![The pause's two faces at the strip's 40 px, a phone's 56 px, and large](pause-button.png)

Faults: a phone's strip, with a third button at its end, puts the raid's time under it on a plaque
sooner; the pause is not saved with anything — leaving the match leaves it.

## The technology page (phase 7, 2026-12-09)

The owner asked for the improvements by category, as a tree (`src/hud/techs.rs`): F2, or the
research button left of the cog, opens a page of thick glass over the match below the strip (the
minimap, on its own layer, put away meanwhile). Tabs for the villagers' four build
menus; on each, a row per building that researches something the viewer's nation may have, a
column per age, each technology's icon in its building's row and its age's column, the cheaper
first, a faint line along the row joining them. Researched: a green fill, its edge gold;
being researched: lit, a bar of how far along its foot; open now: as the command grid's; waiting
for one it requires: half dimmed; for a later age: dimmed, its edge faint. The pointer on one
shows the command grid's tooltip and a line on where it stands. The buttons shrink to fit the
rows in the window's height.

![The page's economy tab at the start of a match, in Turkish](technology-page.png)

Faults: a technology cannot be queued from the page (only looked at); the line along a row is
straight through the ages and does not draw what a technology requires (the tooltip says it).

## The main menu and the match's end (phase 7, 2026-12-08)

The window opens on the main menu (`src/hud/main_menu.rs`): the design document's title,
"Sovereignty" alone, in the heading face in white, the four nations' banner motifs under it in
the accent's gold (`assets/ui/motifs/`, `tools/ui/motifs.py`), and a column of buttons on a deep
slate: Play (the match settings, which now have a Back), Tutorial, Replays (on
the desktop, where they are kept), Settings, and Quit (on the desktop). The game's version sits small
at the bottom right; the settings' cog stays at the top right.

![The main menu](main-menu.png)

Replays lists the matches kept on this computer, newest first, eight at most: when the match
ended (UTC, as the file is named), the map, the nations, how long. A click watches it; one this
data cannot set up is said under the list, which stays. (The picture's three entries were drawn
for it.)

![The replays list](replays-list.png)

The match's end now has two buttons under its words: Statistics and Main menu. The statistics
(`src/hud/statistics.rs`, counted by `src/sim/stats.rs`) are a column a player — their motif in
their colour, "You" or their colour's name, their nation, how their match went — and a row a
count, every other row a little lighter: sovereignty points, the time each age was reached, units trained,
enemy units killed, units lost, buildings built, enemy buildings destroyed, buildings lost, food,
wood and gold gathered, gold from trade and taxes. Close (or Escape) goes back to the end's
banner. Main menu — there, on the statistics, or in the settings menu while a replay is watched —
takes the match off the world and opens the main menu again.

![The statistics after a match given up at 0:13, in Turkish](match-statistics.png)

Faults: the menu's slate is plain, with no picture behind it (one since: the nations' artworks, below); a match still played is left only by surrendering (F10); the
replays' times are UTC.

## The tutorial's tips and arrow (phase 7, 2026-12-08)

While the tutorial is played (`src/tutorial.rs` follows it, `data/tutorial.ron` is its six
chapters, `src/hud/tutorial.rs` shows it), a tip stands at the top left on thick glass, as
everything that explains — the chapter's number small, its title in the
heading face, the step's words wrapped under it, how far along the step is ("4 / 6") in the heading
face, and Next on a step that is only read. It is 360 px wide (400 on a touch screen) and as tall
as its words; where the window is too narrow to hold it beside the sovereignty bar it stands under
the bar and the attack's words.

What the step is about is pointed at by a gold arrow, 48 px (64 on a touch screen), bobbing 8 px
at 1.25 Hz. Over a place on the map it points down with its tip half a metre over the top of what
stands there, so the thing is still seen and clicked (the arrow is in a click's way). Over a
button of the command grid it points down at it and a gold ring, beating with the arrow, marks the
button; a step points at the button it is about, and failing that — nothing selected that has it —
at the page that leads to it, or at what to select. A place off the screen is pointed to from the
screen's edge, as an attack is, and a click or a tap there takes the camera to it.

![A villager to select; the town center selected, its Train villager button ringed; a villager selected, the economic buildings' page ringed](tutorial-tips.png)

![In Turkish: the raiders, then the region's flag, off the screen to the right](tutorial-edge.png)

The arrow is drawn by `tools/ui/guide_arrow.py` (`assets/ui/frame/guide_arrow.svg`, pointing right,
turned by the HUD): broad, with a shaft, in bright gold `#f8cb4a` (its upper half lighter), rimmed
in the glass's dark, so it does not read as the attack's red dart.

![The arrow down at 48 and 64 px and turned four ways, on the ground, the glass and a button](guide-arrow.png)

Faults: over a button of the grid's top row the arrow covers part of a quick button above it; the
minimap does not mark what the arrow
points at; the tip's words say "right-click … (on a touch screen, tap)" in one sentence rather than
the one that fits the screen.

## The nations' artworks behind the menus (phase 7, 2026-12-12)

The menu's slate has a picture now: a work of each nation's own time, from The Metropolitan Museum
of Art's public-domain collection (CC0; the works and their sources in
[`artworks.md`](artworks.md)), cut out and made by `tools/ui/artworks.py` into `assets/ui/art/`.
The main menu shows them in turn, twelve seconds each — the Byzantine medallion of Saint George,
the English psalter's soldiers, the Great Mongol Shahnama's archers, the Ottoman army at a city's
gate — each covering the window, at a third of its brightness, the slate's vignette over it
(`src/hud/artwork.rs`). A change fades down to the slate and up again.

![The main menu over each nation's work](menu-artworks.jpg)

On the match settings the nation whose sheet is open — the player's, or the one under the pointer
— has its work under its words, behind a veil dark at the left where the words are and thin at the
right, and behind the panel; a change of nation fades there too. The words on the sheet are on the
badges' layer, over the veil.

![The match settings, the Ottomans' sheet over their army](match-settings-artwork.jpg)

How it is layered: a picture on a node is drawn over its own layer's backgrounds and under its
words, so the backdrop's slate and work are under the panels' layer (-3), its veil over them (-2).
Faults: the window-covering cut keeps a work's middle, so a tall page (the Ottoman folio) shows a
band of it on a wide window; the menu's buttons show the work faintly through their glass.

## Credits (phase 7, 2026-12-13)

The main menu has a Credits button between Settings and Quit: a panel, as the replays' is, with
the music, pictures, voices and type of others the game uses and their licences — what CC BY asks
for, shown on the browser and the phone too, where no `CREDITS.md` travels with the game. Its
words are one entry of each language (`menu.credits_text`), kept in step with `CREDITS.md`; Back
or Escape closes it.


## What is short, in red (2026-12-13)

The strip writes a resource the player lacks in a full red (`strip::SHORT`), the rest in the text's
white: for the command grid's button under the pointer, for the building being placed, and for
three seconds after an order was refused for want of it. The eye goes to the number, not to the
notice above the selection panel.
