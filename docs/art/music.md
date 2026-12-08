# Music

The design document (section 10, "Ses") gives every nation a theme for the start of a match, for
battle, for victory and for defeat, and the Industrial Age their orchestral versions (section 3).
Phase 4 makes the first four: each nation's **start** theme. The others are phase 7's ("Müzik").
The game plays the viewer's nation's start theme, looped on the music channel, from the start of a
match (`src/sound/music.rs`, phase 7, 2026-12-08); the battle sounds are in [sound.md](sound.md).

| nation | file | length | instruments asked for |
|---|---|---|---|
| Ottomans | `assets/audio/music/ottoman/start.ogg` | 1:57 | ney in makam Hicaz, kanun, oud, tanbur drone, kudüm and frame drum, a mehter zurna once |
| Byzantium | `assets/audio/music/byzantine/start.ogg` | 1:33 | a chant-like ison drone, Byzantine lyra, psaltery, oud, a pipe drone, frame drum and bells |
| Mongols | `assets/audio/music/mongol/start.ogg` | 1:56 | morin khuur, tovshuur, yatga, a bowed drone, shaman drum, hoofbeat percussion |
| England | `assets/audio/music/england/start.ogg` | 2:00 | recorder and vielle in Dorian, lute, harp, hurdy-gurdy drone, tabor, a crumhorn |

What every one was asked for: the start of a match, calm and unhurried, building under gameplay;
acoustic period instruments only, no synthesisers, **no voices** (unit voices are their own
channel, in each nation's language — section 10); about two minutes.

## How they are made

Each is one generation on Artlist: Lyria 3 Pro, text-to-music, instrumental, two minutes,
"cinematic", slow-to-medium tempo (mood: uplifting for the Ottomans and England, mysterious for
Byzantium, epic for the Mongols). 300 credits each, 1,200 in all (2026-12-06). The prompts:

- **Ottomans.** Opening theme of an Ottoman town in a historical real-time strategy game, early
  medieval frontier, the start of a match: calm, dignified, hopeful. Ney flute carrying a slow melody
  in makam Hicaz, kanun and oud answering, tanbur drone, soft kudüm and frame drum keeping a gentle
  walking pulse, a distant mehter zurna hinted once near the middle.
- **Byzantium.** … solemn, golden, ceremonial but calm. A low sustained drone like the ison of
  Byzantine chant held by bowed strings, the Byzantine lyra singing a slow modal melody, psaltery and
  oud answering, a soft organ-like pipe drone, frame drum and small bells marking a slow procession
  pulse.
- **Mongols.** … a Mongol camp on the open steppe: wide, windy, proud, unhurried. Morin khuur
  carrying a long pentatonic melody with galloping figures, tovshuur and yatga answering, a deep
  bowed drone, a shaman frame drum and hoofbeat-like percussion keeping a loping horse-gait pulse.
  No throat singing.
- **England.** … a medieval English village: pastoral, warm, quietly determined. Recorder and
  vielle carrying a modal Dorian melody, lute and harp answering, a hurdy-gurdy drone, tabor drum
  keeping a gentle walking pulse, a crumhorn joining for the second phrase.

Each prompt ends: "Acoustic period instruments only, no modern synths, no vocals. Builds gently,
steady enough to play under gameplay, ends where it can loop."

**Delivered** as 192 kb/s MP3, mastered loud (about −11.5 LUFS, peaks over 0 dBFS). **Kept** as
Ogg Vorbis (quality 5, 44.1 kHz; the engine reads Vorbis on every platform), brought down to
**−18 LUFS integrated, true peak under −1.5 dB** by a measured, linear gain (`ffmpeg loudnorm`, two
passes) — the level game music sits at under effects and voices, and every theme the same, so
switching nations does not jump. The dynamics are as delivered (loudness range 9–12 LU).

## Known faults

- **Not one loops.** Each fades out at its end (the Ottoman one over its last second, the others
  over several), and the Mongol theme opens on a near-silent second. A start theme plays once, so
  this is enough for now; looping cuts, or longer takes, come with phase 7's music.
- They were judged by measurement and spectrogram only: their level, length and shape (the Ottoman
  one opens on a solo ~20 s before the ensemble; the Byzantine one is three blocks, each fuller; the
  Mongol one swells at two-thirds; the English one thins out for its last fifth). Whether each
  sounds like its nation — the instruments, the makam, any stray voice — is for the owner's ears.
- The delivered MP3s are cut off above ~16 kHz (the encoder's low-pass), and the Ogg files keep that.
