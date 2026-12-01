# Playtest

The core prototype's gate (`docs/yol-haritasi/02-cekirdek-prototip.md`) is the owner's own play
and one decision: **is it fun?** No outside players (the owner's decision, 2026-11-30). What the
owner's sessions found, and what was done about it:

## Found so far

The owner's sessions, 2026-11-29 and 30:

| what the player met | done |
|---|---|
| Couldn't train soldiers and nothing said why | the simulation tells the player why an order was refused (`sim::notice`, shown over the selection panel); the grid dims what the stock cannot pay for and shows each button's cost on hover |
| Couldn't tell what villagers would do at a tree or a building | the cursor shows what a right click would do: chop, gather, hunt, build, attack (`hud/cursor.rs`, `gizmo::rts::under_pointer`) |
| "Can't attack the enemy" | a left click on an enemy selects it; the following right click was an order for that enemy, refused. Orders now go to one's own units only, and the cursor shows swords where a right click attacks |
| Units go where clicked, but nothing shows where | a ring marks the last order's target for 0.6 s (`gizmo::rts` overlays) |
| The houses and trees look poor | grey boxes until the art of phase 2 (`03-ekonomi-caglar-lojistik.md`: the Ottoman kit, the age I–II buildings, the resource nodes' final look) |
| Now and then a few units found no route after an order ("some agents could not be routed", in three sessions' logs) | a right click on a building, a tree or the ground they cover gave the engine a target in a blocked cell, which has no route: the units steered straight at it, into the wall. The engine now routes such a target to the open cell beside it, on the units' side (Gizmo `TARGET_SNAP_CELLS`); trees whose open cells no path reaches were looked for on the starting map, and there are none |
| "It only says House and 30 wood, not what it is for" | the grid's tooltip describes a building or unit: a line from the data, and what the data says it does — population, training, what it takes in, hit points, times; attack, armour, bonuses (`hud/describe.rs`) |
| Villagers picked berries far from the bush | they stopped as soon as they came within 1.9 m of the open cell beside it, 3.5–4.5 m from the bush; they now walk on, working, to just past its edge (1.3–2.1 m in a crowd) and face it |
| "The riders don't seem to attack" / "they go too far into each other" | they did attack, from inside their target: melee reached 1.4 m centre to centre for every unit. A blow lands now from both bodies (units.ron `radius`) and an arm's reach, a rider 2 m from a villager. Units now push off only their own side (Gizmo's separation groups, 2026-12-01), never the enemy they fight. Riders still crowd each other: spaced by their bodies (2.3 m) they ride apart, but a spread squadron then beats the spearmen — **the owner's call, by play**: a line in `src/sim/unit.rs` |
