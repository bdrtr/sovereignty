# Unit voices

The design document gives every nation's units lines in its own language — picked, ordered, sent to
attack, three or four to a unit (section 10): Turkish for the Ottomans, Mongolian, medieval Greek
for Byzantium, Middle English for England (section 6). This is the script, where each file goes,
and how the voices were made (below, "How they are made").

## Who says them

The data has fifty-odd kinds of unit. Written kind by kind that is some 600 recordings, most of
them one soldier's lines said again by another, so the lines are by **what a unit is**, read off its
tags (`src/sound/voice.rs`): eight roles, four lines each, 32 a nation, 128 in all. A kind that
should sound like no other (a janissary, a longbowman) can have its own later: its file is looked
for first.

| role | who |
|---|---|
| `villager` | villagers |
| `soldier` | every foot soldier that is no archer |
| `archer` | archers and crossbowmen on foot |
| `rider` | everyone on a horse, horse archers and scouts too |
| `gunner` | the crews of rams, mangonels, siphons, cannon |
| `priest` | priests |
| `sailor` | every ship |
| `driver` | caravans, carts, wagons, locomotives |

## When

- **picked**: the player selects units, and some were not selected before. The role most of them
  are speaks.
- **sent**: an order that takes them somewhere or puts them to work.
- **fight**: an order to attack.

One speaks at a time, and the same line of the same role not again within three seconds. Only the
viewer's own units, at the same loudness wherever the camera is: it is the player they answer. Their
channel is `voice`, with its own slider.

## The files

`assets/audio/voice/<nation>/<role>_<line>_<n>.ogg`, `n` from 1, `line` one of `picked`, `sent`,
`fight`; a kind's own, `<kind>_<line>_<n>.ogg`. Mono, 44.1 kHz, Vorbis q4, one speaker to a role, dry,
close, under two seconds, at −18 LUFS as the music. They go into `assets.pak` with the sound effects
(some 2 MB for all). A line with no file is silence.

## The script

Each role's lines in order: `picked_1`, `picked_2`, then `sent_1` and `fight_1`; those who do not
fight (villager, priest, driver) have `sent_1` and `sent_2`.

**Not checked by a speaker.** The Turkish is safe. The Middle English follows Chaucer's London
English of the 1380s. The Greek is the learned written language of the time, in the medieval
(near modern) pronunciation, and soldiers spoke plainer. The Mongolian is today's Khalkha: the
thirteenth century's is known from writing and would be understood by no one. Someone who knows
each should read it before it is recorded.

### Ottomans — Turkish

| role | picked | picked | sent | sent / fight |
|---|---|---|---|---|
| villager | Buyur ağam. | Elim işte. | Hemen gideyim. | Haydi iş başına. |
| soldier | Emret beyim! | Nöbetteyiz. | Baş üstüne! | Haydi yiğitler, vurun! |
| archer | Yayım gergin. | Gözüm onlarda. | Yerime geçiyorum. | Salın okları! |
| rider | Atım eyerli. | Rüzgâr gibiyiz. | Dörtnala! | Kılıç çek, hücum! |
| gunner | Top hazır. | Barut kuru. | Çekin arabayı! | Ateş! |
| priest | Hayrola evlat? | Şifa Hak'tandır. | Yolumuz açık olsun. | Geliyorum evlat. |
| sailor | Gemi hazır reis. | Rüzgâr bizden yana. | Dümen kır! | Düşman gemisine! |
| driver | Yükümüz tamam. | Nereye ağam? | Deh, yola! | Ağır ağır gideriz. |

### Byzantium — medieval Greek

| role | picked | picked | sent | sent / fight |
|---|---|---|---|---|
| villager | Τί ὁρίζεις, κύρη; | Ἕτοιμος. | Ὑπάγω. | Εἰς τὸ ἔργον. |
| soldier | Πρόσταξον. | Φυλάττομεν. | Κινοῦμεν! | Σταυρὸς νικᾷ! |
| archer | Τὸ τόξον ἕτοιμον. | Βλέπω αὐτούς. | Εἰς τὴν θέσιν μου. | Βάλλε! |
| rider | Ὁ ἵππος ἕτοιμος. | Διὰ τὸν βασιλέα. | Ἔλαυνε! | Ἐπὶ τοὺς ἐχθρούς! |
| gunner | Ἡ μηχανὴ ἑτοίμη. | Τὸ πῦρ καίει. | Σύρετε! | Πῦρ! |
| priest | Εἰρήνη πᾶσι. | Τί πάσχεις, τέκνον; | Ὁ Θεὸς μεθ' ἡμῶν. | Ἔρχομαι, τέκνον. |
| sailor | Ἕτοιμος ὁ δρόμων. | Καλὸς ὁ ἄνεμος. | Κωπηλατεῖτε! | Ἐμβάλετε! |
| driver | Ἡ ἅμαξα γέμει. | Ποῦ, κύρη; | Ἄγωμεν! | Ἠρέμα, ἠρέμα. |

### Mongols — Mongolian

| role | picked | picked | sent | sent / fight |
|---|---|---|---|---|
| villager | Юу тушаана, ноён? | Бэлэн. | Одоо очлоо. | Ажилдаа оръё. |
| soldier | Тушаа! | Сонсож байна. | Явлаа! | Урагшаа! |
| archer | Нум бэлэн. | Харж байна. | Байрандаа очлоо. | Харва! |
| rider | Морь бэлэн. | Салхи шиг хурдан. | Мордъё! | Довтол! |
| gunner | Чулуу бэлэн. | Бид бэлэн. | Татаад яв! | Ханыг нураа! |
| priest | Тэнгэр ивээг. | Юу зовоож байна? | Тэнгэр замыг заана. | Очлоо, хүү минь. |
| sailor | Онгоц бэлэн. | Салхи сайн. | Дарвуулаа өргө! | Дайсны онгоц руу! |
| driver | Ачаа бүрэн. | Хаашаа вэ, ноён? | Хөдөллөө! | Аажуухан явъя. |

### England — Middle English

| role | picked | picked | sent | sent / fight |
|---|---|---|---|---|
| villager | What wole ye, sire? | I am al redy. | I go anon. | To werke, than. |
| soldier | At youre heste. | My swerd is sharp. | Forth we goon. | Upon hem! |
| archer | My bowe is bent. | I see hem wel. | To my place. | Looseth youre arwes! |
| rider | My hors is redy. | By Seint George. | Ryde we! | Seint George, and at hem! |
| gunner | The engyn is redy. | Stoon and fyr. | Drawe it forth! | Smyteth doun the walles! |
| priest | Pees be with yow. | What eyleth thee? | God lede us. | I come, my sone. |
| sailor | The wynd is good. | Al redy, maister. | Hale up the seyl! | Ley us to hire syde! |
| driver | The cart is lade. | Wher to, maister? | Hoy, forth! | We goon softely. |

## How they are made

`tools/voices/make_voices.py` makes them on this computer with **Chatterbox Multilingual**
(Resemble AI, 2025, MIT licence: free for a commercial game, no credit owed) — no recording, no
service, no actor. It reads the tables above. The model speaks Turkish, Greek and English; it has
no Mongolian, so **the Mongols stay silent** until a voice for them is found.

- **Who speaks.** Eight speakers, one to a role, and none of them a real person's voice: the
  model's own voice reads a neutral sentence in the nation's language, and that reading is made
  eight other men with Rubber Band — its pitch moved (92 Hz the gunner, 132 Hz the young archer)
  and the size of its throat (the formants lowered, down to 0.86 for the big men). The model then
  speaks each role's lines in that role's voice.
- **How a line is said.** Picked calmly, sent a little livelier, sent to fight shouted (the
  model's exaggeration 0.5, 0.6, 0.9).
- **The Greek** is read in today's single accent (the breathings dropped, every accent the
  acute): the medieval pronunciation was close to today's. **The Middle English** is read by an
  English voice with its spelling smoothed where it would be read as no one would understand it
  ("Ryde we!" said "Ride we!", "goon" said "gawn"): the words are Chaucer's, the sound nearer
  today's. The script keeps the spelling.
- **Which take.** Each line is said five times; each take is cut to its sound and heard back by
  Whisper (large-v3-turbo), and the one heard nearest to what it should say, under two seconds,
  is kept. What was heard, line by line, is in the work folder's `report.tsv`. No one has listened
  to them yet: the owner's ear is the check.
- **The files** are as the game wants them: mono, 44.1 kHz, −18 LUFS, peaks under −1 dBFS, Vorbis
  q4.
- Chatterbox marks what it makes with Resemble's inaudible PerTh watermark, so that speech it
  made can be told from a recording. It is kept.

