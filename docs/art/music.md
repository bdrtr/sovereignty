# Music

The design document (section 10, "Ses") gives every nation a theme for the start of a match, for
battle, for victory and for defeat, and the Industrial Age their orchestral versions (section 3).
Phase 4 makes the first four: each nation's **start** theme. The others are phase 7's ("Müzik").
The battle sounds are in [sound.md](sound.md).

| nation | file | length | instruments asked for |
|---|---|---|---|
| Ottomans | `assets/audio/music/ottoman/start.ogg` | 1:57 | ney in makam Hicaz, kanun, oud, tanbur drone, kudüm and frame drum, a mehter zurna once |
| Byzantium | `assets/audio/music/byzantine/start.ogg` | 1:33 | a chant-like ison drone, Byzantine lyra, psaltery, oud, a pipe drone, frame drum and bells |
| Mongols | `assets/audio/music/mongol/start.ogg` | 1:56 | morin khuur, tovshuur, yatga, a bowed drone, shaman drum, hoofbeat percussion |
| England | `assets/audio/music/england/start.ogg` | 2:00 | recorder and vielle in Dorian, lute, harp, hurdy-gurdy drone, tabor, a crumhorn |

What every one was asked for: the start of a match, calm and unhurried, building under gameplay;
acoustic period instruments only, no synthesisers, **no voices** (unit voices are their own
channel, in each nation's language — section 10); about two minutes.

## When each plays

The viewer's nation's music follows how the match goes for them (`src/sound/music.rs`,
2026-12-11). A file laid in `assets/audio/music/<nation>/` under its name is played; nothing else
has to change.

| file | when |
|---|---|
| `start.ogg` | from the start of the match, over and over, while nothing is fought over |
| `battle.ogg` | while blows land thick where the viewer sees: from about two and a half a second, kept up for five; at least 20 s, and until the fighting has died down; over and over |
| `victory.ogg`, `defeat.ogg` | the match is decided for them; once through, from the first note |
| `industrial_<any of these>.ogg` | in its place once the viewer is in the Industrial Age |

A theme not made yet is stood in for: an orchestral one by the acoustic one, and where there is
neither, what plays goes on. Today that is the start theme all match long. Under a battle the start
theme is silenced and not stopped, so it goes on afterwards and does not open again after every
skirmish. The turn to a battle takes 1.5 s, back from it 6 s, to the match's end 0.8 s.

The browser and the phone carry the music in a pack of its own, `music.pak` (7.7 MB of the four
start themes): the browser downloads it last, and plays it once it is there.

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

## Free themes

The owner chose free music over generating the other twenty themes (2026-12-13). Sixteen are
filled with music others give away — **CC BY 4.0, CC0 or in the public domain only**: the game's
own assets are not free, so nothing under share-alike or non-commercial terms. Each one's credit
is in [`CREDITS.md`](../../CREDITS.md), which travels with the desktop packages, under the main
menu's Credits on every platform, and in
`tools/audio/music.py`, which fetches each, cuts the part kept, and makes it as the start themes
are (Vorbis q5, 44.1 kHz stereo, −18 LUFS by one measured gain, true peak under −1.5 dB — four
dynamic orchestral ones stop at their peak, at −19 to −21 LUFS).

| | battle | victory | defeat | industrial_start | industrial_battle |
|---|---|---|---|---|---|
| Ottomans | "Old Road", Kevin MacLeod: double reed, tribal drums | — | "Desert City", Kevin MacLeod: dulcimer, drums (40 s) | "Hamidiye Marşı", Odeon Saz Heyeti, 78 rpm 1908–12 | "Plevne Marşı", 78 rpm |
| Byzantium | "Greek boss battle", Spring Spring: Greek instrument samples | "Heavy Interlude", Kevin MacLeod: bouzouki, hammered dulcimer | "Virtutes Instrumenti", Kevin MacLeod: viol and drone after 11th-century sacred music (45 s) | Rimsky-Korsakov, Russian Easter Festival Overture: its chant-like opening (2:35), Musopen | the same: its Allegro (2:20) |
| Mongols | — | — | — | Borodin, In the Steppes of Central Asia (3:51), Musopen | Elgar, March of the Mogul Emperors, US Marine Band |
| England | "Minstrel Guild", Kevin MacLeod: shawm, recorder, fiddle | "Medieval: Victory Theme", RandomMind | "Suonatore di Liuto", Kevin MacLeod: solo lute (40 s) | "Thaxted (Holst)", Kevin MacLeod: orchestra | Holst, First Suite in E-flat: March, US Marine Band |

**Not filled** (what plays goes on in their place): the Mongols' battle, victory and defeat — no
music under an allowed licence has a morin khuur, throat singing or a steppe drum (what Commons
has of it is share-alike) — and the Ottomans' victory, which found nothing Turkish and triumphant.

How the parts were cut: by their loudness over time, not by ear — the overture's quiet opening up
to its first silence, its longest loud passage for the battle, the Steppes up to just past their
climax; the short ones from their start, faded out at a phrase's length.

`music.pak` holds 20 themes now, 41 MB (it was 7.7 MB with the four start themes); the browser
still downloads it last.

## Known faults

- **No one has listened to the free themes.** They were chosen by their pages' words (the
  instruments, the mood) and cut by measurement. Whether each fits its nation, and the 78 rpm
  Ottoman marches' hiss in an Industrial match, is for the owner's ears.
- **The score is not one score any more.** Each nation's start theme is the game's own; the rest
  are by other hands, and the Industrial themes are concert works and marches, not the start
  themes' melodies orchestrated.

- **The Mongol start theme has no throat singing**, which the design document asks for: its prompt
  ruled it out with every other voice. The battle theme is to carry it.
- **No mehter at an Ottoman age's turn** (section 6): a new age is the same brass call for every
  nation ([sound.md](sound.md), `fanfare`).
- **Not one loops.** Each fades out at its end (the Ottoman one over its last second, the others
  over several), and the Mongol theme opens on a near-silent second, so a match hears it end and
  open again every two minutes; looping cuts, or longer takes, come with the music to be made.
- They were judged by measurement and spectrogram only: their level, length and shape (the Ottoman
  one opens on a solo ~20 s before the ensemble; the Byzantine one is three blocks, each fuller; the
  Mongol one swells at two-thirds; the English one thins out for its last fifth). Whether each
  sounds like its nation — the instruments, the makam, any stray voice — is for the owner's ears.
- The delivered MP3s are cut off above ~16 kHz (the encoder's low-pass), and the Ogg files keep that.
