# Style guide v1

Low-poly, stylised, flat colour with soft gradients: a medieval world that reads on a phone at a
glance (design document, section 10). Every rule below is either checked by a tool or says why it
is not. The numbers come from the design document; where a rule is measured, the tool is named.

![The 13 common units as blockouts, through the game camera](blockouts-colour.png)

The nations' architecture and the overall look are set by the [moodboards](moodboards.md).

## Camera and scale

| | value | source of truth |
|---|---|---|
| Camera | perspective, 55° tilt, 35° vertical field of view, north up | `src/view/camera.rs` (Blender reads it) |
| Height | 18–45 m; phones open at 26 m, PC at 30 m | `src/view/camera.rs` |
| Grid | 2 m cells: placement, pathfinding and sight share it | `src/grid.rs` |
| Units | made at 1.3× real scale (a villager 2.3 m to the crown), drawn at 0.8 of that (1.04×, 1.84 m) — the owner found people too big beside the buildings (2026-12-09); ships and rolling stock drawn as made, to fit piers and rails | `tools/blender/blockout.py`, `UNIT_SCALE` in `src/view/models.rs` |
| Buildings | ~60% of real scale; footprints house 4×4, town center 10×10, castle 14×14 m | `tools/blender/sov.py` |

![Scale sheet](scale-sheet.png)

## Colour

All colours live in [`data/palette.ron`](../../data/palette.ron); the game refuses to start if they
break the rules below.

**Player colours.** Eight, chosen by search for the widest separation under colour blindness while
each keeps its name and reads in shadow. Every pair stays at least 25 ΔE (CIE76) apart in normal
vision and under simulated protanopia, deuteranopia and tritanopia (Machado et al. 2009); the closest
pair is 26.1 ΔE. Checked on every load by `src/data/palette.rs`.

| player | colour |
|---|---|
| Blue | `#0443FF` |
| Red | `#B20303` |
| Green | `#05995A` |
| Yellow | `#F1D85F` |
| Cyan | `#51D9FF` |
| Purple | `#B33A98` |
| Orange | `#E16902` |
| White | `#FFFFFF` |

**Terrain** stays at or below 0.35 HSV saturation, so the eye finds units and buildings first
(checked on load): grass, dry grass, dirt, rock, sand, shallow water, deep water.

**Materials** (wood, thatch, plaster, stone, tile, brick, lead, felt, iron, steel, gold, skin, two
horse coats, and a few nation accents) are richer than the ground. Each nation adds its own swatches
under `nations:` (the Ottomans: plaster, tile, lead, ochre, painted timber, marble, Iznik turquoise,
cypress; the Mongols: white felt, red felt, deep blue felt, the painted orange of doors and crown
rings, rawhide, weathered stakes, black horsehair, rope; Byzantium: banded brick, limestone,
sandstone, orange tile, imperial purple, porphyry, marble, olive); a nation swatch may not reuse a
shared name (checked on load).

**The atlas.** Every model uses one material, `atlas`, sampling a 1024 px texture of flat swatch
cells (8 × 8 cells of 128 px) built from the material swatches by `tools/blender/atlas.py`
(`assets/textures/atlas_common.png`). A face takes a colour by putting its UVs inside that swatch's
cell. Unused cells are magenta, so a stray UV shows at once in the game. A nation's atlas
(`atlas_<nation>.png`) holds the shared swatches in the same cells and its own from cell 40, so
its buildings draw with one material and a shared-swatch model looks the same in every atlas;
`Builder("ottoman")` builds against it and `export_glb.py` checks UVs against the atlas the model
samples.

![The Ottoman architecture kit](ottoman-kit.png)

![The Ottoman buildings, tribal and kingdom](ottoman-buildings.png)

![The Ottoman Empire and Sovereignty Age buildings: the castle, the Tophane, the külliye, the Great Mosque](ottoman-empire-buildings.png)

**A nation's buildings** are assembled from its kit (`tools/blender/ottoman_buildings.py`): its six
tribal-age kinds in both ages (`<kind>`, `<kind>_kingdom`), its kingdom-age kinds once, the later
ages' own (the castle, the Tophane, the külliye, the Great Mosque as its wonder) once, through the
same pipeline and checks as every model, into `assets/models/<nation>/`. The game draws a
building as its owner's nation's model when there is one, the shared grey box otherwise. The
tribal town center is a plastered walled yard with a well; the tribal barracks an open drill ground
fenced in timber, with straw men and a rack of spears — the first set had both as walled yards, too
alike. The kingdom town center's fountain stands in the yard's corner, three quarters size, clear of
the gateway it first covered. Known fault: stone-banded walls read as steps from behind. A wall made of bays is stretched or narrowed to its length (`Builder.at`'s
`scale`), and a building is centred on its footprint by its bounds.

**The other three nations' buildings** are the same set from their own kits
(`tools/blender/{byzantine,mongol,england}_buildings.py`, the same command line and checks): the
six tribal kinds in both ages, the four kingdom kinds, the castle, the foundry, the temple (theirs
where the Ottomans have the külliye), the wonder, the harbour, the dockyard, the coastal tower, and
the nation's own building — 24 each, every one with its two damaged states (2026-12-06).

![The Byzantine buildings](byzantine-buildings.png)
![The Byzantine buildings of the later ages, the thema fort and the shore](byzantine-empire-buildings.png)

- **Byzantium.** Tribal is plain brick under hip roofs (the kit's `wall_plain` bays: only the
  plinth and the eaves course in stone); kingdom puts the stone bands on, a second storey, lead
  domes and the *labarum*. The castle is the Theodosian land walls in small, octagonal towers round
  a keep; the temple a cross-in-square church under its tiled dome; the wonder Hagia Sophia's great
  dome and half-dome over a narthex, a porphyry column before it; the *thema* fort tile-roofed
  corner towers round a court; the dockyard the vaulted sheds of a *neorion*. Known faults: the
  castle reads as one stone lump from above, its keep filling the court; the temple's tiled dome is
  orange on orange roofs; the kingdom house and mill share a body (the olive crusher and the vines
  tell them apart); the wonder's walls are plain, its gallery windows given up to the budget; the
  dockyard's vaults are smooth.

![The Mongol buildings](mongol-buildings.png)
![The Mongol buildings of the later ages, the ordu and the shore](mongol-empire-buildings.png)

- **The Mongols.** A camp, not a town: tribal is white gers among props (a log stack, a quern and
  sacks, a rock heap, racks and targets), kingdom blue and red gers with appliqué on timber decks,
  gilded crowns and more standards. Where the Yuan built to stay — the castle, the foundry, the
  shore — rammed-earth walls and red-pillared timber halls under grey tile with upturned corners
  (new kit pieces); the temple a white stupa as Kublai's at Dadu, under prayer flags; the wonder the
  khan's great tent on a plinth; the *ordu* the khan's ger on its great wagon between four
  standards. Known faults: the economy camps are a white ger each and tell apart by small props
  only; on the tribal house the player colour is a thin band; the *ordu* is close to the kingdom
  town center from above; grey tile dominates the later buildings; the coastal tower is a plain
  block; the wonder's deck is empty, its budget spent.

![The English buildings](england-buildings.png)
![The English buildings of the later ages, the motte and the shore](england-empire-buildings.png)

- **England.** Tribal is a Saxon village — a thatched hall in a palisade, cottages gable-on, a post
  mill; kingdom a Norman and later town — ashlar and flint under jettied timber storeys and slate,
  a tower mill, a manor with its tower. The castle is four drum towers with slate cones round a
  keep; the temple a parish church with its spire and lychgate; the wonder a cathedral, west front
  and rose window, its crossing spire 30 m tall; the motte a timber keep on its mound. Known faults:
  slate fronts read as flat boards from the camera; the kingdom town center and barracks are the
  same hall (the tower and the turrets tell them apart); the mill's sails read as planks; the
  motte's palisade ring and the wonder's flying buttresses are too fine to see; the cathedral reads
  slate-blue from above.

Across all three, the shared damage (`damage.py`): which faces fall is luck, so a first state can
show little but soot, and a tower losing its walls leaves its merlons and banner in the air.

**The Industrial Age** (2026-12-08). Each nation's six tribal kinds have a third model,
`<kind>_industrial`, drawn from that age on (design document, section 3: the nation's architecture
turns 18th–19th century; Byzantium and the Mongols as they might have been had they lived on). They
are the nation's kit with the pieces every nation's Industrial town shares
(`tools/blender/industrial.py`: a smokestack, a clock, an iron railing, a gas lamp, a pit's headframe
and its wheel, rails and an ore cart, a sash window, a pediment, a field gun), through the same
pipeline, each with its two damaged states — 72 models. The camps turn to steam alike in every
nation — a sawmill, a steam mill, a pit with its headframe — and tell apart by their nation's walls
and roofs. The Factory, the Telegraph Tower and the Star Fort, the age's own kinds, are each
nation's own too (below, after the four towns).

![The Ottoman Industrial buildings and two damaged states](ottoman-industrial-buildings.png)

- **The Ottomans: the Tanzimat town.** The town center is the *hükümet konağı*, a stone-trimmed
  plastered block with a pedimented centre bay and a balcony on two columns, its clock tower in the
  square and an iron railing with gas lamps along the front; the house a three-storey *konak* with
  its *cumba*; the barracks the Selimiye in small, corner pavilions under lead pyramids.

![The Byzantine Industrial buildings](byzantine-industrial-buildings.png)

- **Byzantium lived on.** The banded wall goes up three storeys with round-arched windows in rows
  and iron balconies, a leaded dome kept on the town center and a campanile with its clock where the
  kingdom had a crenellated tower; the barracks' corner towers are a storey higher under tile. Its
  many windows are drawn on the wall (`window_row`, a third of a kit bay's triangles), and the town
  center still stands at 999 of its 1,000 LOD 1 triangles: anything added to it must take something
  away.

![The Mongol Industrial buildings](mongol-industrial-buildings.png)

- **The Mongols lived on as their own**, after Urga about 1900: the house is a *khashaa*, a yard
  fenced in planks round a ger whose iron stove's pipe stands from the crown, its gate in the owner's
  colour; the town center a two-storey whitewashed brick hall under grey tile with red pillars along
  its front, the khan's ger in its yard, the two standards at the gate, a telegraph pole; the
  barracks a long brick barrack beside a soldiers' ger.

![The English Industrial buildings](england-industrial-buildings.png)

- **England: the Georgian and Victorian town.** Red brick with ashlar quoins, white sashes laid flat
  on the walls, slate hips and chimney stacks with pots; the town hall's portico of four columns
  under its pediment and the clock in a cupola on its ridge; a terrace house with its bay window and
  a front door in the owner's colour; the barracks' crenellated gate tower; at the pit, the Cornish
  engine house of grey stone with its stack in the back corner.

The camps' stacks smoke once they are finished (2026-12-10): a steam camp's engine runs whether
or not anyone brings it wood, grain or ore, and only the Industrial model has a stack, so a camp
breathes from its owner's Industrial Age on (`src/view/stacks.rs`, its stacks measured on each
nation's model). Known faults: the Ottoman sawmill's saw stands under its roof, unseen from the camera; a
brick block losing its front in a damaged state shows its pale inside.

![Each nation's Factory, Telegraph Tower and Star Fort: the Ottomans, Byzantium, England, the Mongols](industrial-own-buildings.png)

**The age's own kinds, by nation** (2026-12-09). Each nation builds its Factory, Telegraph Tower
and Star Fort in its own way (`<nation>/factory`, `telegraph_tower`, `star_fort`, each with its two
damaged states — 36 models), from three more shared pieces in `tools/blender/industrial.py`: a
sawtooth roof whose glass faces the camera, a telegraph mast with its crossarms and insulators, and
a bastioned trace (four curtains, a diamond bastion with its gun at each corner, an optional band).

- **The Ottomans:** a weaving shed under a tile sawtooth behind a plastered office with a pointed
  gate, the tughra, an ochre pediment and a clock; a brick stack with ochre bands. The telegraph
  tower a plastered shaft under a marble gallery and a lead dome with its finial, the mast on the
  gallery. The star fort in stone with an ochre band, a domed gatehouse with the tughra, a barracks,
  a domed powder magazine and a cypress.
- **Byzantium:** a banded factory under tile with an arched hall door, a two-storey office with a
  hanging over its door, a stack banded in stone, amphorae, the labarum. The telegraph tower an
  octagonal brick tower banded in stone under a tile cone. The star fort in brick with a stone band,
  its gate between two towers of the land walls (brick coursed in stone, a window each, a
  crenellated parapet), a domed chapel and a barracks inside.
- **England:** a cotton mill of three brick floors of sashes with a stair tower and its weathervane,
  an engine house and a square chimney, cotton bales in the yard. The telegraph tower a brick tower
  carrying a shutter telegraph (six shutters, two open). The star fort in grey stone grassed on top,
  a crenellated gatehouse, a Martello tower with a field gun on its roof, a barracks.
- **The Mongols:** a whitewashed shed under a grey tile sawtooth, a brick office under its pavilion
  roof, an iron stack, bales of wool, a plank fence. The telegraph tower four red posts leaning in,
  braced, a little blue-roofed ger on the deck with the mast through its crown. The star fort of
  rammed earth under plank palisades, a gate under a lookout on red posts, the black and the white
  standard, gers with their stovepipes, a powder store.

Each nation's factory and foundry smoke from their own stacks: `src/view/stacks.rs` looks a
stack's top up by the model drawn (`TOPS`, measured on the exported models; a test fails when a
breathing model has no entry). Before this the four nations' foundries smoked where the shared
foundry's chimneys stand. The Byzantine fort's gate towers were first bare marble blocks and the
Mongol powder store stood right behind the gate's lookout, its roof crowding the lookout's from the
camera; the towers were redrawn after the land walls and the store moved aside (2026-12-10). Known
fault: the English telegraph tower is the plainest of the four.

![Damaged states: whole, below 66%, below 33%](ottoman-damage.png)

**Damaged states** (design document, section 10): below 66% of its hit points a building is drawn as
`<model>_damaged1`, below 33% as `_damaged2`, and whole while it is going up. Every Ottoman
building has them, and every blockout but the farm and the fence (`blockout.DAMAGED`;
`build_models.py -- castle_damaged2` builds one). They are made from the whole model by
`damage.ruin()`: a share of the upper faces removed (above the ground storey for a kit building,
above 45% of its height for a blockout; the same ones every build), soot laid on the larger upper
faces, heaps of rubble and charred timber inside its bounds — on a piece under 3 m across (a gate,
a tower) smaller, and soot only on what faces up. A damaged blockout is recentred on its bounds as
a kit building is, so one that lost an off-centre chimney shifts a few decimetres as it changes
state. A roof of a few large faces loses little at the first state, so the soot is what reads from
afar; the large tribal town center's first state still looks nearly whole, and on a castle the
heaps are too small to see — what shows is the missing roofs and crenellations.

When a building is destroyed it does not show a damaged state: its model gives way to Voronoi
rubble (`src/view/ruin.rs`) — a block of its footprint broken by the engine's fracture, in stone
grey for an armoured building or one of the Empire Age or later, timber brown for the rest, settling on the ground and gone in
4 s.

**Effects** are the engine's particles, drawn only where the viewer sees and never fed back into
the simulation. They give off their own light and blend over one another, so they are kept few
and small: many large ones wash out to one pale glow. A building below a third of its hit points
(its `_damaged2` state) burns (`src/view/fire.rs`): small orange-red tongues of flame low on it and
a dark smoke column rising and swelling above, in one place on a small building and up to three
over a large one, out once it is repaired above a third. Riders, siege engines, carts and caravans
raise the dry ground's tan dust behind them while they move (`src/view/trails.rs`), and every arrow
has its short pale trail. Bursts (`src/view/effects.rs`): sparks where a blow lands on a unit,
timber-and-plaster chips on a building, a puff of dust where a unit falls, a ring of dust when a
building is finished, a large cloud where one collapses, sea spray where a ship goes down. Known
faults: the flames are round sprites, a glow more than tongues; the dust of a fall is faint on
green grass.

![A town center below a third of its hit points burning, in the game](fire.png)

![The resource nodes: oak, pine, plane tree, gold mine, berry bush, deer](resource-nodes.png)

**Resource nodes** (`tools/blender/nodes.py`) are every nation's: the shared atlas, the shared
folder. A kind with several models (`tree_1` … `tree_3`: oak, pine, plane tree) is drawn as one of
them chosen by the node's id, so a forest is mixed and each tree keeps its look. A prop's pivot is
the middle of what touches the ground, as the acceptance checks measure it.

![The maps' decoration: three rock clusters, three bushes, three ruins](decor.png)

**Decoration** (`tools/blender/decor.py`; `--sheet <out.png>` renders the set) is only looked at:
three rock clusters (huddled boulders, a low outcrop, the steppe's standing stone and cairn with a
sky-blue scarf on its stick), three bushes (a green shrub, a dry steppe tussock, tall shore grass)
and three ruins (a colonnade's stumps, a fallen wall's corner, a broken arch). Every nation's, so
they sample the shared atlas and go in the shared folder; 44 to 152 triangles each. Each map
template names its set and how thick in `data/maps.ron` (`decor`): the plateau boulders, scrub and
ruins (three in thirteen), the steppe tussocks most of all with boulders and cairns, tried every 7 m
rather than 10, the coast grass, rocks and a fallen wall. `src/view/decor.rs` scatters them over open
ground by the map alone, the same map dressed the same: off water and its edge, the bases (the main
stock's radius and 6 m), the resource nodes, the flag points' rings and the rim; each turned and
sized a little differently. A test map has none. Known faults: the simulation knows nothing of
them, so units walk through a rock; the wall corner's broken top still reads a little like steps;
the ruins are one grey, the ground's own stone; a tussock is small at the camera's widest.

![The water's edge: a reed bed, a fallen tree, a mill's wheel; sea stacks, a wreck, a lost cargo of jars](decor-waterside.png)

**The water's edge** (phase 7, 2026-12-08: the River and Archipelago sets) has six more from the
same script (`--sheet <out.png> reeds_1 log_1 wheel_1 seastack_1 wreck_1 amphora_1` renders them):
for a river a reed bed with bulrush heads, a fallen tree with its stump and moss, and what a flood
left of a mill — its wheel standing by the stump of the wall that carried its axle; for the
islands sea stacks undercut where the waves reach, a boat's keel and ribs with its mast broken
across it, and three jars of a lost cargo beside a column's drum; 128 to 344 triangles each (the
wheel the most). A template's `decor` names them
under `shore` with a spacing and a share of their own: they stand where the rest keeps off, on the
land within 3 m of water, and nearer a flag point than the rest (2 m clear of the point's own
radius), since an islet is all beach. The river also has the fallen tree on its open ground.
Whatever a building is raised over is hidden while the building stands: a harbour goes on the very
shore the reeds do.

![In the game: reeds and a fallen tree on a river's bank, the mill wheel; sea stacks and tall grass on an islet, a wreck on a beach](decor-waterside-maps.png)

Known faults: two pieces of the shore's set can stand within a couple of metres of each other
(tall grass through a sea stack); the wreck's ribs read as a fence from some sides; the jars read
as red bottles at the camera's widest; the sea stacks are the ashlar's grey and the plaster's
white, the atlas having no pale rock; the sand under the wreck and the jars is the felt's colour,
a little lighter than the beach's.

**Past the map's edge** (owner, 2026-12-13: the world stopping at the edge over an empty grey did
not feel natural) the land goes on for 80 m, as far as the camera sees from anywhere it may stand
(`src/view/beyond.rs`): at the edge it is the map's own ground, sample for sample, painted the
same, so there is no seam; a few metres out it rises into hills (the template's `beyond.hills`)
and a wood of the forests' trees thickens on them in clumps with glades (`beyond.models`,
`every`, `share`; the steppe has tussocks, boulders and a lone tree instead). The sea and a river
run on past the edge as they ran up to it, and the land keeps low beside them. The fog of war
leaves it in daylight, easing out of the edge's darkness over 16 m, and hazes it pale blue-grey
with distance (`src/view/fog.rs`). A test map has flat grass past its edge.

![The plateau's south edge from the camera: the map's ground running on into a wood](beyond-forest.png)
![A river map's north edge: the river and its sand banks running on past it](beyond-river.png)

Known faults: the camera sees no more than about 27 m past the north edge and the hills only begin
to rise there, so they are seen mostly past the south edge; nothing marks where play stops, beyond
the camera halting there; the haze over the sea past a coast's edge reads as mist on the water.

![A track with a bend, and a stone road, in the game](roads.png)

**Roads** are not models: the game draws each road kind's finished pieces as ribbons on the
ground (`src/view/roads.rs`), one strip per straight run so the texture runs on unbroken, sampling
a strip texture made by `tools/blender/roads.py` from the palette's swatches — 256 px across, 512
along, tiling along. The track is dirt with two wheel ruts, dry grass between them and ragged grass
edges cut out by alpha; the stone road flagstones in running bond between dark kerbs. Known
faults: a bend is two strips crossing, square, not a curve; the bridge has no look yet (it comes
with water, phase 4).

**The ground** is not a model: `src/view/ground.rs` draws the simulation's height field as one
smooth-shaded mesh on the engine's layered ground, sampling five textures `tools/blender/ground.py`
makes from the terrain swatches (512 px, tiling both ways, laid every 6 m): grass, dry grass, dirt,
rock and sand. Flat colour, wide soft patches and small tufts or pebbles; each stays near its swatch,
within the 0.35 saturation (the script's output is checked by eye and by its largest saturation:
grass 0.345). The view paints them by rule: dry grass in wide patches and on a hill's sides (so a hill
reads from above), rock only on the steepest ground, dirt under and 1.5 m around what is built, sand
within 2.5 m of water. Known faults: the rock's flat stones read a little like paving; the dirt round a
building barely shows outside its walls; with a single grass the open ground reads hazy from high up.

**The fog of war** (`src/view/fog.rs`): ground never seen is dark (the colour × 0.12, the
shape still there), ground seen before is grey (× 0.59), what is in sight is daylight (2026-12-09,
the owner found it too dark: × 0.04 and × 0.41 before); a unit a forest hides (`sim::cover`) is not
drawn for the other side even where its ground is in sight; the edge is
blurred over a few metres. Another player's building remembered out of sight is a **ghost**: frozen
as last seen, its colours multiplied by a cool pale cast (0.6, 0.68, 0.9) so it reads as a memory.
Known fault: a multiply cannot take the colour out, so the cast is faint under the fog; a true
desaturation needs a shader (polish).

**The flag point** (`tools/blender/nodes.py` `flag_point`, every nation's) stands at a region's
centre in its 16 m ring: a stepped octagonal stone plinth, an iron-banded timber pole 8 m tall, a
swallow-tailed banner in the holder's colour (pale while no one holds it), a gold finial. Over a held
point the view raises a column of light in the holder's colour from the finial, 24 m, fading upward
(`src/view/flag_points.rs`: additive, unlit, eight bands, as the unlit material takes no vertex
colour). Where a town center stands on the point (a home region) neither is drawn. Known faults:
added to light ground, the column reads pale rather than in its colour; seen near, it climbs out of
the top of the screen; the fog darkens it like the rest, though who holds a region is no secret.

**The buoy tower** (`nodes.py` `buoy_tower`) is a sea region's flag point: a moored octagonal timber
float banded in the holder's colour, a braced four-post tower, a platform with a fire basket (the
strait's watch fire, a gold flame cone), and a pennant in the holder's colour turned to the camera.
It rides the swell as the ships do, its column of light rising from 7.5 m. Known fault: at the
camera's widest it is small for what it means; the band reads only from near.

**Water** is not a model either: `src/view/water.rs` lays it as sheets along the shore and the
river's banks, and `src/view/water.wgsl` (a surface of the game's own, lit by the engine as its own
materials are) moves it. Its colours are the palette's: the shallows its shallow water, lighter at
the shore; where the deep water begins it steps darker, so a player sees where a deep-draught
ship can go, and darkens on to the deep water swatch. Four crossing swells ripple it so the sun
glints and moves on it; the sea breaks a line of foam on its shore with bands running in after, a
river only a thin line along its banks; a ford is the river run shallow over sand, fading in from
either end. The sand darkens toward the water, wet. The same few sines a pixel on every device: no
reflection, no refraction, no depth read, so nothing to turn down on a phone or in a browser.
Known faults: the shore follows the map's even bays, and the shallows' edge runs parallel to it,
because both are the simulation's ground (`sim::map::Sea`) — real coastlines come with the maps
(phase 7); nothing yet stands in the water (rocks, reeds, a wake behind a ship).

**Architecture kits.** A nation's buildings are assembled from its kit, pieces on the 2 m module
built at their own origin and placed with `Builder.at` (`tools/blender/kit_ottoman.py`: 42 pieces —
walls, the projecting timber upper floor, hipped roofs, drums and domes, the minaret in four parts,
porticoes, defences, fountain, tomb, cypress and the player-colour awnings, stalls and pennants).
`blender --background --factory-startup --python tools/blender/kit_ottoman.py` checks every piece
against the prop budget, saves `assets/source/kits/ottoman.blend` and renders the sheet above.

![The Mongol architecture kit](mongol-kit.png)

The Mongol kit (`tools/blender/kit_mongol.py`: 50 pieces) never turns to stone: gers of four sizes
(white, red, blue with white appliqué, the chief's in blue with red) and the khan's great tent in
two tiers under a gilded crown — the wonder, held to the building budget, the rest to the prop
one; a ger going up (lattice, roof poles, crown ring) for foundations; the ger carried whole on a
wagon and the ger packed on a cart, for the buildings that move; black and white *tug* standards
and the ring of nine; corrals, a palisade of sharpened stakes with its gate, corner post and watch
platform; carts, hearth, drying rack, targets, racks, trade goods, a timber platform and a steppe
elm. Roof appliqué is diamonds lying on the cone near the eave: the first squares halfway up read
as windows. Bands round a wall are open tubes (`Builder.cylinder(caps=False)`): their ends are
inside the felt. Known fault: the ger door's gold bars read as a ladder up close.

![The Byzantine architecture kit](byzantine-kit.png)

The Byzantine kit (`tools/blender/kit_byzantine.py`: 46 pieces) is brick banded with pale stone at
the same heights on every storey (plinth, two courses, the course under the eaves), so walls laid
side by side carry their stripes on unbroken; the capital's ashlar has the stripes the other way
round, and the land walls and their towers are pale stone with brick courses. Openings are round
arches in stone frames (a door in marble; the church's three lights under a relieving arch; a blind
arch); low gable roofs with brick gable ends, barrel vaults with arched ends, a pyramidal tower
roof; shallow domes on twelve-sided drums with a window in every other face, tiled for small
churches and leaded for great ones; the wonder's great dome ringed by sixteen windows, a half-dome,
the apse and the narthex; square and eight-sided towers, the gate with its gilded doors, an early
watchtower; marble columns with impost capitals and an arcade on them, a porphyry column, a
*phiale*, a well-head; striped awnings and stalls and the *labarum* in the player colour; olive,
cypress, vines, amphorae, a cart. Known faults: from the game's camera a gable roof shows mostly its
front slope; on the sheet the half-dome stands behind the eight-sided tower.

![The English architecture kit](england-kit.png)

The English kit (`tools/blender/kit_england.py`: 46 pieces, `atlas_england.png`) has two faces,
early and late. Early: half-timbered bays — near-black oak sills, posts, rails and raking braces over
ochre daub — with a leaded window, a plank door and a jettied upper storey; steep thick thatch with a
ridge roll, a dormer, a lean-to on posts; flint walling with ashlar quoins; the motte (a turfed mound
10 m across) under a plank keep with a hoarding and a shingle roof, a palisade, a watchtower on four
legs. Late: pale grey ashlar on a darker plinth — curtain wall behind square crenels, round drum
towers with battered feet and slate cones (the silhouette), a square keep, the gatehouse between two
drums with its portcullis; the Gothic cathedral's pointed lancets of blue glass, stepped buttresses,
pinnacles, a nave bay, the west front with its receding portal and rose window, the square tower and
the tall slate spire (the other half of the silhouette); slate roofs with ashlar gables, a chimney;
a market cross, a well, a heraldic banner in the player colour, oak, elm, hedge, haystack, barrels,
a hay cart. Known faults: as the Byzantine gables, a thatch shows mostly its front slope from the
game's camera; the lean-to alone reads as a table until it stands against a wall.

**A nation's dress** (`blockout.Dress`) puts its headgear, shields, cloth and banner on the common
units' bodies, skeletons and clips: the common unit recipes take a dress, and `COMMON` is the grey
boxes' own. Each nation's is in `tools/blender/units_<nation>.py`, which hands it to
`tools/blender/dressed.py`: the twenty-one units of `blockout.DRESSED` built into
`assets/models/<nation>/` (where the game finds them for an owner of that nation) and a sheet of
every unit beside its common self, `docs/art/<nation>-units.png`.

| nation | worker, archer | soldier's helmet | bare head | shield | cloth | plume | banner |
|---|---|---|---|---|---|---|---|
| Ottomans | the felt *külah* wound with a white *sarık* | the *çiçak*: pointed, a turban round its brim, a nasal, mail at the nape | a turban, a red crown | the round domed *kalkan*, gilded rim and boss | a kaftan's skirt in the owner's colour, an ochre sash | the *sorguç*: a jewel and a white feather | the *sancak*: long, swallow-tailed, under a gilded *alem* |
| Byzantium | the round *pilos*: the owner's colour; felt banded in porphyry | the conical *spangenhelm*: gilded band and knob, mail at the nape and the cheeks | dark hair, a purple fillet | the almond *skoutarion*: a gilded cross, rim and boss | a tunic's skirt hemmed in gold, a porphyry belt | a dark-red crest arched front to back | the *labarum*: a square banner from a crossbar, a gilded cross |
| England | a straw hat banded in the owner's colour; the green hood with its cape | on foot the *kettle hat*; mounted the flat-topped *great helm* with its eye slit | a bowl of brown hair | the *heater*: a white cross, a steel rim | a linen skirt, a leather belt | a fan crest in the owner's colour | a square heraldic banner, a white cross, a lance head |
| Mongols | the *malgai*: a peaked crown (the owner's colour; red) in an upturned fur brim | a steel bowl under a spike and a red tuft, hide flaps at the nape and ears | shaven, two black braids | small and round: wicker bound in hide, an iron boss | the *deel* to the shin, trimmed down the front, an orange sash | a black horsehair tassel | the *tuğ*: black horsehair under a gilded point, a pennant |

![The common units and their Ottoman dress, in pairs](ottoman-units.png)
![The common units and their Byzantine dress, in pairs](byzantine-units.png)
![The common units and their English dress, in pairs](england-units.png)
![The common units and their Mongol dress, in pairs](mongol-units.png)

Each was looked at through the game camera, a few units at a time, before it was built: the
Byzantine helmet's gilded band first stood out round it like a halo, the archer's felt cap had a
brim that read as a straw hat, and the Mongol braids were two balls that read as ear muffs; all
three were redrawn. Known faults: the worker's *külah* is small enough to read as a knob from
afar; seen from in front, the shields on the left arm are edge-on, as the common plate is, so a
nation's shield reads only from the side; England's great helm goes on every rider, the light
cavalry's too (a rider's helmet is one hook, whatever the unit); the Byzantine crest and the
Mongol tassel are thin from in front.

![The rifleman and the dragoon beside their common selves: the Ottomans, Byzantium, England, the Mongols](industrial-uniforms.png)

**The Industrial uniforms** (2026-12-09) are two more hooks of the dress: `uniform(b, z, mounted)`,
the rifleman's and the dragoon's headgear (the common one a shako on foot, a brass helmet under a
black crest mounted), and `tails(b, z)`, what hangs below the rifleman's coat (the common coat's
tails). The coat stays the owner's colour under the white cross belts in every nation, so a line
of riflemen is told by its player first and its nation second.

| nation | rifleman | dragoon | below the coat |
|---|---|---|---|
| Ottomans | the crimson *fes* with its black tassel | the *fes* | the coat's tails |
| Byzantium | a purple kepi, a gilded band, a gilded cross at the front | a round steel helmet with a gilded brim under the porphyry crest | the coat's tails |
| England | the white cork foreign-service helmet, its peaks before and behind, a brass spike | a brass helmet, a white plume falling back from its spike | the coat's tails |
| Mongols | the red *malgai*, a brass badge on its fur brim | the *malgai* | the *deel* and its orange sash |

Known faults: the *fes*'s tassel and the English plume fall behind and barely show from in front;
the Byzantine crest is thin from in front, as on the medieval helmet.

![The priest, the heavy cavalry and the armoured cavalry beside their common selves: the Ottomans, Byzantium, England, the Mongols](dressed-priest-cavalry.png)

**The priest and the heavy horse** (2026-12-09). The heavy and the armoured cavalry take the
nation's helmet, shield and plume as the other riders do (their shield was a plate in the owner's
colour whatever the nation); the caparison stays the owner's colour. The priest has a hook of his
own, `cleric(b)`: his headgear, what he wears over his robe and the head of his staff; his robe to
the ankle stays the owner's colour, and the dress's robe is not put under it.

| nation | priest |
|---|---|
| Ottomans | the imam: a great white *sarık* round a white cap, a short beard, a dark *cübbe* open over the robe, an ochre sash, a plain staff with a turned knob |
| Byzantium | the Orthodox priest: the black *kalimavkion*, a long beard, the gilded *epitrachelion* with two porphyry crosses, a gilded cross on his staff |
| England | a bishop: the white mitre banded in gold, the gilded stole, the crozier's gilded crook |
| Mongols | a lama: the yellow crested hat, a red shawl over the left shoulder, a gilded point on his staff |

Known faults: from the camera's height the beards hide under the headgear; England's heavy cavalry
wears the great helm as every English rider does. The lama's hat first read as a golden helmet; its
crest was made taller and curved forward and the lappets added, but in the thatch swatch it still
reads as dull gold: a brighter yellow would come near the yellow player's colour (`#F1D85F`), so
none was added.

![The nations' ships, a nation to a row: Ottomans, Byzantium, England, Mongols](nation-ships.png)

**The ships** are the common hulls (`blockout.SHIPS`: they float, z = 0 their waterline) under each
nation's rigging (`tools/blender/ships_nations.py`, `blockout.Rigging`, seven ships into each
nation's folder): a pattern over every sail in the player's colour, a little proud of both faces,
and the nation's flag at the masthead.

| nation | sails | flag |
|---|---|---|
| Ottomans | white stripes down the square sails, a white band along the lateens | a long swallow-tailed flag under a gilded *alem* |
| Byzantium | a gold cross on the square sails, a purple hem along the lateens | a *labarum*: a square banner from a crossbar, a gilded ball |
| England | a white cross the breadth of the square sails, a white band across the lateens | a long tapering pennant, white at the hoist |
| Mongols | dark battens across every sail, as their junks' | a *tuğ*: a black horsetail under a gilded point |

![The nations' own soldiers and super units](special-units.png)

**The nations' own soldiers and super units** (`tools/blender/units_special.py`, eight units, each
into its nation's folder) are built on the common bodies, skeletons and clips:

| nation | own soldier | super unit |
|---|---|---|
| Ottomans | janissary: the white *börk* with its flap and gilded spoon sheath, a kaftan, a musket | *şahi* cannon: the cannon's carriage under a long ringed bronze barrel, stone shot on the trail |
| Mongols | mangudai: a horse archer in a fur-brimmed hat with a short recurved bow; it shoots from the saddle (`MOUNTED_SHOOT`) | keshik: red lamellar on rider and horse, a horsetail plume and a *tug* on the lance |
| Byzantium | cataphract: steel scale over horse and rider, a mail aventail, the long *kontos* with a pennon | Greek fire siphon: a bronze tank and pump on a wheeled bed behind a mantlet; the nozzle kicks on the cannon's clips |
| England | longbowman: a kettle hat and a bow as tall as himself | royal knight: a crowned great helm, a shield and a caparison barred with gold |

A file holds one `atlas` material, so the sheet gives each unit a copy pinned to its own nation's
atlas. Known faults:

- The janissary's musket is aimed with the archer's draw: the clip pulls an arm back for a string
  it does not have.
- The siphon throws nothing yet: there is no flame effect.
- From the game camera, the cataphract and the royal knight are told apart mostly by their helmets.
- The longbowman's bow stops short of the ground, so it reads a little shorter than a man.

**The Industrial Age's** (phase 7, 2026-12-08) are shared grey boxes in `blockout.py`, everyone's
until a nation has its own, built by `build_models.py` like the rest:

![The Industrial units through the game camera, with the cannon and the horse wagon for scale](industrial-units.png)

| unit | look | skeleton and clips |
|---|---|---|
| rifleman | a shako with a brass plate, a coat with tails crossed by white belts, a rifle with its bayonet fixed | human; the archer's clips, as the janissary |
| dragoon | a brass helmet with a black crest, a carbine, a sabre and a rolled cloak at the saddle | mounted; `MOUNTED_SHOOT`, as the mangudai |
| field gun | a slim steel barrel with a breech block, a single-pole trail, a gun shield in the owner's colour | cannon; the cannon's clips |
| steam locomotive | a black boiler, a flared stack, a brass dome, a cab in the owner's colour, a cowcatcher; its wheels 1.24 m apart on the rails | the ram's: its two axles turn the driving wheels; `walk` rolls them with the frame level, `death` as an engine's |
| steam frigate | a long dark hull with gunports, a funnel amidships between two masts under sail, paddle boxes in the owner's colour | her own (`rigs.SHIP`); the ships' clips |

The rifleman's shako and the dragoon's brass helmet are the common uniform; each nation's is in its
dress (above, "The Industrial uniforms").

![The factory, the telegraph tower and the star fort through the game camera](industrial-buildings.png)

The factory is a brick works under a sawtooth roof with a tall stack; the telegraph tower a braced
timber tower with a cabin in the owner's colour and signal arms; the star fort a low bastioned
earthwork, a gun on each diamond bastion, a barracks and a powder house inside. Known faults:

- The factory's glazed roof faces look south, to the camera; a real mill's look north. Turned away,
  they left the roof a flat grey slab from above.
- The locomotive's wheels turn once in two seconds whatever its speed, as every engine's.
- The rifleman aims with the archer's draw, as the janissary does.

Smoke and steam are the view's (`src/view/stacks.rs`), at the stack tops these models have: coal smoke
from a finished factory's stack, from a finished Industrial camp's and from a foundry's two chimneys
while it casts or researches, white
steam from the locomotive's stack and smoke from the frigate's funnel while they move. The particles
rise on their own (`ParticleEmitter::gravity_scale` below zero); a burning building's smoke does too
now (it used to fall back into the roof).

![A factory's smoke, the game camera close in](industrial-smoke.png)

- Smoke rising in front of unexplored ground is drawn as dark as that ground: the fog of war is
  read from what is behind it, not where it is.
- The stack tops are written in the view by hand from `blockout.py`; a nation's own model with its
  stack elsewhere needs its own entry.
- Their damaged states are `damage.py`'s as every building's; the star fort's barely show (its
  walls are low and lose little).

**Player colour on models.** The second and only other material, `player_colour`, is white in the
file and tinted with the owner's colour by the game: banners, shields, cloaks, tunics, horse
blankets, painted siege timbers. At least 20% of a unit's surface carries it (measured by
`export_glb.py`). The game tints it per owner (`src/view/models.rs`, by the material's name).

## Light

One warm late-afternoon sun, colour `(1.0, 0.93, 0.82)`, in both the template and the game
(`src/view/scene.rs`). The browser and phones draw a single shadow cascade, so the design document
adds a soft dark blob under every unit and a ring in the owner's colour when selected (phase 5).

## Models: the acceptance checklist

Start from [`assets/source/template.blend`](../../assets/source/template.blend). Put the model in
its `model` collection; leave `reference` alone. Then:

```bash
blender --background my_model.blend --python tools/blender/export_glb.py -- \
    --kind unit --out assets/models/my_model.glb [--rig human|horse]
cargo run --release --bin preview -- assets/models/my_model.glb
```

`export_glb.py` writes nothing and exits 1 unless every check passes:

| # | check | measured as |
|---|---|---|
| 1 | meshes in `model`, and an LOD 1 (objects named `*_lod1`) | count |
| 2 | triangles: unit or ship ≤ 800 (LOD 1 ≤ 300), building ≤ 3000 (≤ 1000), prop ≤ 1500 (≤ 500) | after modifiers |
| 3 | scale and rotation applied; lowest point at z = 0; pivot on the origin — a unit's or prop's is the centre of what touches the ground (feet, hooves, wheels), a building's the centre of its footprint. A ship (`--kind ship`) floats instead: z = 0 is its waterline, its keel 0.15–0.8 m under it, its pivot the centre of where its hull meets the water | ± 2 cm, ± 15 cm |
| 4 | only `atlas` and `player_colour`; every atlas face inside a used swatch | material names, UV cells |
| 5 | units and ships: ≥ 20% of the surface in the player colour (a ship's sails, pennant and the painted wale down her sides) | face area |
| 6 | buildings: footprint reported in 2 m cells | bounds |
| 7 | rigged units: the shared skeleton's bones, by name | `tools/blender/rigs.py` |

The **silhouette test** stays a human judgement: look through the template's game cameras with
flat black shading. `tools/blender/silhouettes.py` renders the reference sheets:

![Silhouettes at 26 m](silhouettes-26m.png)

At 45 m (fully zoomed out) every common unit is still told apart by spear, banner, bow, lance,
shield, robe or siege frame: [silhouettes-45m.png](silhouettes-45m.png). Six to a row and three rows
to a page, as many as the 26 m camera holds; the rest on further pages
([silhouettes-26m-2.png](silhouettes-26m-2.png), …). Rules learned while making
them: give each unit one long or wide feature the others lack; put shields as broad plates, not
edge-on discs; cavalry is read side-on, so judge it turned.

## Skeletons

All common units bind to one of the shared skeletons in `assets/source/rigs.blend`, so one set of
animations serves them all. The figure faces −Y; its left is +X (`.L`). Bone names are a contract
with the game's animation code.

- `rig_human` (2.3 m): `root`, `hips`, `spine`, `chest`, `neck`, `head`, and per side
  `upper_arm`, `forearm`, `hand`, `thigh`, `shin`, `foot`; attachment bones `prop.R` (weapon hand)
  and `prop.L` (shield or bow hand), which do not deform.
- `rig_horse` (1.95 m at the withers): `root`, `pelvis`, `spine`, `chest`, `neck`, `head`, `tail`,
  `saddle` (a rider's `root` goes here), and per side `front_upper`, `front_lower`, `front_hoof`,
  `hind_upper`, `hind_lower`, `hind_hoof`.
- `rig_mounted`: the horse's bones and a seated rider's — the human skeleton without legs, each bone
  named `rider.<bone>`, `rider.root` under `saddle`. One skeleton, so horse and rider are one glTF
  skin and their clips move both.
- `rig_ram`, `rig_mangonel`, `rig_cannon`: each siege engine its own skeleton with the same bones —
  `root`, `frame`, `axle.front` and `axle.back` (the cannon has the front one only) along the
  axles, so a wheel rolls about its bone, and `arm` from where it turns: the ram's ropes (with
  `arm.tip`, the log, turned back by what the ropes turn so it stays level), the mangonel's
  throwing arm, the cannon's barrel. Where each joint is lies beside the parts in
  `blockout.SIEGE_JOINTS`; one set of clips drives all three.
- `rig_deer` (the deer, a resource node that lives — `src/sim/animal.rs`): `root`, `spine`,
  `neck`, `head`, `tail`, and per side `front_upper` and `hind_upper`, each a whole rigid leg
  turning at the shoulder or hip (named as the horse's). Only the deer wears it.

Weapons are held in the right hand (−X), shields and bows in the left (+X).

## Animations

Clips are written once, on the shared skeletons, by `tools/blender/animations.py`: a clip is data —
for each bone, keyed rotations in its own space, and offsets of the whole body (the `root`) — so
every unit on a skeleton can play it. A blockout says which bone each of its parts follows
(`with b.bone("thigh.L"):` in `blockout.py`; a weapon follows the arm or the hand that holds it);
`build_models.py` skins the units `animations.UNITS` lists and writes their clips into their GLB,
and `export_glb.py` refuses one with a vertex no bone moves. 24 frames a second; every clip loops
but `death`, which plays once and holds its last pose. `preview <file.glb> --clip <name>` plays one
in the engine.

v0 (the grey boxes are rigid parts, so they swing and bend at the hip and the shoulder only; the
real models keep the clips and gain their elbows and knees):

| unit | clips |
|---|---|
| villager | `idle`, `walk` (one stride a second), `death`, `chop`, `gather`, `build`, `attack` — a blow struck down, the arm up over the shoulder (at a deer it has run down, or a foe) |
| militia | `idle`, `walk` (the spear arm held steady), `death`, `attack` — a spear thrust |
| archer | `idle`, `walk`, `death`, `attack` — the bow raised (upright: the bow follows the hand, which turns against the arm), drawn, loosed |
| light cavalry | `idle`, `walk` — a trot, legs in diagonal pairs — `attack` — the rider's spear driven down and forward — `death` — the horse goes over on its side |
| scout | the light cavalry's, but `attack` is a blow of the fist (it carries no spear) |
| swordsman | `idle`, `walk`, `death`, `attack` — a cut: the sword raised back over the shoulder, brought down and across, the body turning into it |
| standard bearer | `idle` — the banner swayed slowly from side to side over the ranks, the body leaning against its weight — `walk` (the banner arm held steady), `death` |
| priest | `idle`, `walk` (the staff arm held steady), `death`, `heal` — the left hand held out over the hurt, rising and falling in a slow blessing, the back and head bowed toward them, the staff upright |
| caravan | the horse's `idle`, `walk`, `death`, without a rider; the load rides on its back |
| ox cart, horse wagon | the horse's clips, the ox or the horse before a cart rigid with its back, and `unload` |
| the ships | each on her own skeleton (`rigs.SHIP`: `hull`, a `mast.<i>` per mast with its sails and flag, an `oar.<L\|R>.<i>` per oar turning at its oarlock): `idle` — the masts swaying with the swell, the oars held level out of the water; `walk` — the sails full, the masts leaning forward, both banks rowing together, a stroke in two seconds (blades in forward, pulled aft, lifted, carried forward); `death` — the masts going over the side, the oars trailing. Riding the swell and going down by the head are the view's (`src/view/fleet.rs`) |
| rifleman, dragoon, field gun, steam locomotive, steam frigate | see the Industrial Age's, above |
| deer (a node that lives) | `idle` — grazing: the neck down to the grass, three bites, a flick of the tail, the head up to look about; `walk` — each leg in turn, the head nodding; `run` — a bound, the forelegs reaching together and the hind legs driving together, the body thrown up off them; `death` — the legs give and it goes over on its side, and lies there while it is cut up (the view shrinks it as its meat is carried off) |
| ram, mangonel, cannon | `idle` — the frame settling; `walk` — the wheels a turn every two seconds (a 0.4 m wheel at a siege engine's pace), the frame pitching; `death` — it lurches and goes over on its side; `attack`, one a strike, as long as its attack's interval: the ram's log drawn back and swung (3 s), the mangonel's arm flung against the padded beam and wound back (6 s), the cannon kicking back, muzzle up, and run forward again (6 s) |

A spear is rigid with the arm and reaches above the shoulder, so the arm swings *back* for the point
to come forward: on the grey box the striking arm points behind the body. The real models hold the
weapon in the hand (`prop.R`) and bend the elbow instead.

**Played in step with the match** (`src/view/motion.rs`, 2026-12-09). A clip is drawn at one pace;
the game plays it at the match's:

- A walk (a carry, a wheel's turn) plays as fast as the unit goes over the ground, so feet and wheels
  do not slide: the ground a clip covers comes from the clip — a leg of length *l* swung ±*a* covers
  2·*l*·sin *a* a step, a wheel 2π*r* a turn — and `animations.py --motion` writes it, with the frame
  of each attack's blow, to `assets/models/motion.ron` (written, never edited: run it again after
  changing a walk or an attack, and add a new attack clip's blow frame to `animations.STRIKES`).
- An attack is wound to the simulation's strike: its blow frame on the step the blow is struck or
  the shot loosed, the wind-up before it, the recovery after, the clip's first pose (the ready
  stance) between two strikes. A clip longer than the strikes are apart plays faster to fit.
- A looping clip starts at a point of each unit's own, so an army does not breathe or walk in step.
- A hit knocks the body back for 0.3 s whatever it plays; a ship (no attack clip) heels back a
  few degrees as it fires. A body sinks into the ground in its last 1.5 s before it is taken away.

![The villager's clips, six poses each, seen from the left (it faces left)](villager-animations.png)
![The militia's clips](militia-animations.png)
![The archer's clips](archer-animations.png)
![The light cavalry's clips](light-cavalry-animations.png)
![The scout's clips](scout-animations.png)
![The swordsman's clips — seen from its shield side, the shield hides most of the cut](swordsman-animations.png)
![The standard bearer's clips — the sheet cuts the banner at its top](standard-bearer-animations.png)
![The priest's clips](priest-animations.png)
![The caravan's clips](caravan-animations.png)
![The ram's clips](ram-animations.png)
![The mangonel's clips](mangonel-animations.png)
![The cannon's clips](cannon-animations.png)
![The deer's clips — grazing, walking, running from a blow, going down](deer-animations.png)

## Interface

The HUD's layout and sizes: [ui.md](ui.md). The icons and how they are made: [icons.md](icons.md).
The HUD's look — frosted glass, light text, a gold accent, Noto Sans — and its faults:
[ui.md, the glass look](ui.md#the-glass-look-phase-7-2026-12-09), which replaced the wood, brass
fittings and parchment of [HUD v1](ui.md#hud-v1--the-final-look-phase-5-2026-12-06) at the owner's
wish (2026-12-09).

## Grey boxes

Phase 1 plays with grey-box models: the blockouts taken through the whole pipeline
(`tools/blender/build_models.py`, into `assets/models/blockout/`). A building's blockout must also
fit the footprint `data/buildings.ron` gives it, so the art and the rules cannot disagree. The pivot
of a unit or prop is the centre of what touches the ground; a building's is the centre of its
footprint.

![Phase 1 grey boxes through the game camera](phase1-blockouts.png)

## Rebuilding everything

```bash
for s in atlas template rigs silhouettes scale_sheet build_models; do
  blender --background --factory-startup --python tools/blender/$s.py
done
# any set of blockouts side by side, through the game camera:
blender --background --factory-startup --python tools/blender/sheet.py -- out.png house barracks
```

A glTF export preset with the same settings is in `tools/blender/presets/` for exporting by hand; the
checks run only through `export_glb.py`.
