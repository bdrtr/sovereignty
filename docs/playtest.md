# Playtest — the prototype gate

The core prototype's gate (`docs/yol-haritasi/02-cekirdek-prototip.md`) asks three outside players
to play one 10-minute match each, notes from every one, and then one decision: **is it fun?** This is
how to run those sessions so the notes can be compared.

## The build

```bash
tools/package.sh
```

gives `dist/sovereignty-<os>-<arch>/` and a `.tar.gz` of it: the game with its data and assets
beside it (the game looks there first, `data::root`). It is built for the machine it is made on —
Linux x86-64 here; a Windows or macOS player needs it built on that system (nothing in the game
stops it; it has not been tried yet). Or play on this machine: `cargo run --release`.

## The session (about 20 minutes)

1. Tell the player only this: *"A strategy game, very early. Grow your village and survive the
   raids. F1 shows the controls. Play one match, about ten minutes; think aloud if you can."*
2. Don't help. If they are stuck for more than a minute, note it, then give the smallest hint that
   unsticks them, and note that too.
3. Watch, and write down (times from the start):
   - when they first train a villager, first build a house, first build a barracks;
   - whether they read the raid countdown, and what they do before the first raid (3:00);
   - each moment they look lost, and what they were trying to do;
   - what they say aloud: surprise, annoyance, laughter;
   - how the match ends: Victory, Defeat, or still standing at 10:00.
4. After the match, ask, and write the answers in their words:
   1. How much did you enjoy it, 1 to 5? Why that number?
   2. What was the most confusing moment?
   3. What was the best moment?
   4. What did you want to do that the game would not let you?
   5. Would you play another match now?

## Notes, one per player

```
Player: (first name or a label)     Date:       Plays strategy games: often / sometimes / never
Build: (commit)                      Machine:

Times:  first villager __   first house __   first barracks __   first raid met at __
End:    Victory / Defeat at __ / standing at 10:00 (villagers __, soldiers __)
Stuck:  (time — what they were trying — hint given?)
Said:   (quotes)
Answers: 1. __/5 because …   2. …   3. …   4. …   5. yes / no
```

## The decision

Read all three notes together.

- **Fun** → the gate passes; on to `03-ekonomi-caglar-lojistik.md`.
- **Not fun** → the three biggest problems go at the end of the core prototype's roadmap file;
  fix them; play again.

What the game itself already shows: the 10-minute loop runs start to end (`--test`'s ninth check,
a scripted player); units are drawn as their animated models; Victory or Defeat when a town center
falls; the next raid's countdown along the top.

## Found so far

The owner's own sessions (2026-11-29 and 30), before the three outside ones:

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
| "The riders don't seem to attack" / "they go too far into each other" | they did attack, from inside their target: melee reached 1.4 m centre to centre for every unit. A blow lands now from both bodies (units.ron `radius`) and an arm's reach, a rider 2 m from a villager. Riders still crowd each other: spacing one's own units apart without pushing off enemies needs the engine (tried; spacing everyone by body lost the spearmen's fight) |
