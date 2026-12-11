# Sound effects

The design document (section 10, "Ses") wants the engine's four channels — music, sfx, ui,
voice — with the battle's sounds placed in 3D and an attack off the screen announced. Phase 7
plays them (`src/sound/`, 2026-12-08):

- **sfx**: each burst the view shows is heard where it happens, and each shot loosed in sight is
  heard as what loosed it — a bow, a gun, a cannon, a siege engine's arm. Only where the viewer
  sees: a sound never tells what the fog hides. The ears hang over the point the camera looks
  at, a third of its height apart, so the left of the screen is heard on the left.
- **ui**: a click on the HUD; the war horn when an attack off the screen is said; and the match's
  news as the HUD says it (2026-12-08): a dull "no" with an order refused, a chime with good news,
  a brass call with a new age, a low bell with bad news.
- **music**: the viewer's nation's, turning with the match — calm, in battle, won or lost
  ([music.md](music.md)).
- **voice**: the viewer's own units answering in their nation's language when picked, sent and sent
  to fight; wired up and scripted (2026-12-11), none recorded yet ([voices.md](voices.md)).

Each channel's level, and all of them together, is the player's: the settings menu's sliders
(`src/prefs.rs`). By default the music is at 0.45, sfx 0.9, ui 0.7, voice 1.0, all of it 1.0.

## How they are made

Synthesised, not recorded: `python3 tools/audio/sfx.py` builds every cue from partials, filtered
noise and a plucked string (numpy), from a fixed seed, and writes `assets/audio/sfx/<cue>_<n>.ogg`
(mono, 44.1 kHz, Vorbis q4, 264 KB for the 28 files) and `sfx-sheet.png`: each take's waveform
over its spectrogram (0–8 kHz, 60 dB). They are packed in `assets.pak` for the browser and the
phone, the music in `music.pak`.

They are placeholders made without a microphone and judged from the sheet, not by ear: whoever
listens first should say which are wrong. Catalogue sound effects (Artlist's SFX library) would
replace them; each download is a licence, so that waits for the owner's word.

| cue | takes | when | what it is |
|---|---|---|---|
| clash | 4 | a blow or an arrow lands on a unit | five inharmonic partials over a 1 kHz base, a 12 ms hiss, a 120 Hz body |
| thunk | 3 | a blow lands on a building | low knock: 150–1200 Hz noise, 80 Hz, a 400 Hz wood tone |
| arrow | 3 | a bow or a tower looses | a 90–120 Hz plucked string under a 0.9–3.2 kHz whoosh |
| musket | 2 | a matchlock or a rifle fires | a 4 ms crack, a 40–600 Hz boom, a 0.7 s tail |
| cannon | 2 | a cannon or a field gun fires | a 6 ms crack, a 25–300 Hz boom, a falling 46→30 Hz thump, a 1.8 s roll |
| catapult | 2 | a mangonel or a siege ship looses | a creak, the beam's 65 Hz thump at 0.12 s, a stone's whoosh |
| fall | 2 | a unit falls | a 60–80 Hz thud, earth, a rustle |
| collapse | 2 | a building collapses | a 2.8 s rumble with eighteen timber knocks and grit |
| splash | 1 | a ship goes down | a water rush and fifteen rising bubbles |
| built | 1 | a building is finished | three hammer knocks |
| horn | 1 | an attack off the screen | two blasts at 196 Hz (G3), twelve harmonics, breath |
| click | 1 | a HUD button pressed | a 60 ms wooden tick |
| refuse | 1 | an order refused: not enough to pay, no room, no house, an age's buildings missing | two dull wooden knocks, E4 then B3 |
| chime | 1 | good news for the viewer: a region taken; a step of the tutorial done | two small bells a fifth apart, C6 then G6 (partials ×1, 2.76, 5.40, 8.93) |
| fanfare | 1 | the viewer reaches a new age; the tutorial is finished | the horn's brass in a short call, G3 C4 E4, the last held |
| warn | 1 | bad news for the viewer: a region lost, a rival's wonder standing or near winning on points | a low bell twice, A4 then F♯4 |

The interface's news follows the notice line (`src/hud/notice.rs`): each new notice for the
viewer is heard once, as the table says; news of the others (another's new age, a region someone
else took) only read. A step of the tutorial passed by Next is not chimed: its button's click
says it.

Each play takes one of the cue's takes at a pitch within ±6 %. A cue does not start again within
its gap (70 ms for a clash, 0.5 s for a collapse), nor past its count playing at once, and no more
than 24 battle sounds play together — the nearest first — so a hundred blows a second are a battle
and not a buzz. A volley of twenty arrows is one twang.

## What is wrong with them

- **The cannon and the musket live below 600 Hz.** On a laptop's or a phone's speakers, which
  give little under 200 Hz, a cannon will be a soft crack. A real gunshot's energy reaches far
  higher; a recording would fix it.
- **The clash is a bell.** Pure partials ringing 0.3 s read as a struck glass or a chime more than
  as steel on steel; real blade hits are mostly noise with a short, rough ring.
- **The arrow is mostly whoosh**: the string's twang sits under it and may not be heard at all.
- **The horn is a synthesiser's brass**: twelve clean harmonics, no player's unsteadiness beyond a
  little vibrato. A recorded horn or a voice (the design document's "üssüne saldırı var") would
  carry more.
- **The collapse's knocks are the building-hit's thunk** reused; it may be heard as many blows
  rather than one fall.
- **Volleys are thin**: twenty arrows loosed on one step are one sound (the gap), not a flight.
- **The interface's news is bells and a horn from the same partials**: the chime and the warning
  bell differ in pitch and direction more than in colour, and may blur together at a low volume.
  The refusal is pitched for small speakers, so on headphones it is a little thin.
