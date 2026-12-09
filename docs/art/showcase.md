# The showcase

The roadmap's phase 7 asks for the engine's showcase: a ship going down, a wall brought down, a
locomotive, a great battle; a village at work joined them for the web's launch. They are films of
the game itself, made by `showcase` (`src/bin/showcase/`, 2026-12-09):

```bash
cargo build --release --bin showcase
ALSA_CONFIG_PATH=$PWD/target/null-asound.conf ./target/release/showcase all
```

Each scene is a match set up to be looked at: a scenario puts its armies, walls, rails and
houses on the map (`Scenario::buildings` stand finished, a wagon is put on its owner's rails), and
a director sends the sides their orders through the command queue, as a player's would be. No
window is opened, no replay kept, and the settings this machine's player kept are not read: the
game as it ships. Nobody's sight is drawn (`Viewer::ONLOOKER`: no fog, every
side shown), nor the regions' borders and rings (`view::Clean`); bars only as the game draws them,
over the wounded and over a building going up (none before 2026-12-09: the wounded could not be
told from the whole). The
camera flies a path of keys (a Catmull-Rom curve through focus, height, tilt and turn). The
frames go to `ffmpeg` (H.264, CRF 18) as `target/showcase/<scene>.mp4`, 1920 × 1080 at 30 a
second, and four stills a scene as `<scene>-<n>.png`. `--frame W H`, `--fps N`, `--out DIR`
change that; `--stills-only` writes only the stills. All five films took 18 minutes on the
development machine (2026-12-09, other builds running beside it), most of it x264's slow
preset; the stills alone far less. `ffmpeg` must be on the path.

The films have the game's own sound: the battle where the camera looks, heard from over the
ground it looks at, and the music (the first side's nation's theme, as nobody plays). The game
hears into a mix with no device (the engine's `AudioManager::offline`), and after each frame
that frame's length of it is pulled, so the sound keeps step with the pictures however long the
GPU takes over them; `ffmpeg` lays it under them as AAC, 48 kHz stereo.

| scene | what is seen | length |
|---|---|---|
| `battle` | The steppe in the Empire age. Ottoman pikes, janissaries, horse on the wings and mangonels meet Byzantine swords, crossbows, cataphracts and mangonels, 108 a side. The lines close, the horse goes round the flanks at the shot, and the fight breaks into knots. | 26 s |
| `village` | The steppe in the Kingdom age: a Byzantine town center with its houses, market and blacksmith, a mill among five fields, a lumber camp by a grove, a mining camp by two gold mines. Eighteen villagers at work, one to a field, eight at the wood, five at the gold; two put up a barracks behind the village. Low by the woodcutters, across the town and the fields, up over it all to the barracks. The first 10 s are played before the film starts. | 25 s |
| `ships` | The coast, Byzantium's twelve ships against the Ottomans' ten (galleons, galleys, fire and siege ships). They close in two lines; the beaten list, settle and go under, until the Ottomans are down to three against eight; Byzantium has two galleons more (even, the
Ottomans won or nothing was decided by the end). Each ship keeps two and a half of its body radii from its own fleet's others, so the fleets stay fleets. A ship left with nothing to fight is sent at the nearest enemy within 30 m. Played at twice real time. | 22 s |
| `wall` | A Byzantine stone wall of 24 pieces with its towers and a gate, the castle behind, crossbowmen on the inside. Rams at the gate, two great cannon and twelve cannon on the pieces beside it: two pieces fall in dust and rubble. The first 18 s of the bombardment are played before the film starts. | 28 s |
| `locomotive` | The steppe in the Industrial age: two lines of rails between two stations, houses, two factories, a telegraph tower and a foundry beside them. Two engines leave the stations and cross in front of the foundry, steaming, the camera running alongside and then rising over the line. | 14 s |

![A still of each: the battle, the village, the ships, the wall, the locomotive, and the village as its player sees it](showcase.jpg)

## With the HUD: the store's pictures

`--hud` plays a scene as its first player sees it on a phone: their fog, their HUD at a phone's
scale (`DisplayScale` 2.2: 873 × 491 logical pixels, a 2400 × 1080 phone's 873 × 393 a little
taller), what the scene names selected (its army by default; the villagers in `village`, the
fleet in `ships`, the engines in `locomotive`; of those kinds only the ones within 32 m of the
path, not the starting villagers at the player's base across the map), and the game's strategy camera following the
path's focus, a few metres south of it as the phone's panels cover the lower half, at a height
of its range (the scene's `Hud`: the ships from 45 m, the rest from the starting 30). It writes
`<scene>-hud.mp4` and `<scene>-hud-<n>.png`; `tools/ui/store.py` makes the store's pictures of
them (`docs/store/`), with the main menu from `phone_shot --menu`. The language is the system's,
as on the game's first run: `LANG=en_US.UTF-8` or `LANG=tr_TR.UTF-8` picks one.

## Faults

None known. Closed on 2026-12-09: a fleet that heaped into one pile of hulls (ships now keep two
and a half of their body radii from their fleet's others, in the game as in the films), steam
that trailed 20 m down the line (it lives two thirds of a second now, a cloud some 11 m long), no
bars, the village's selection counting the four villagers at the base, and the barracks half out
of the last frame (the path ends over it).
