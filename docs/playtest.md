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
