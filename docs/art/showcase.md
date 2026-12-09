# The showcase

The roadmap's phase 7 asks for the engine's showcase: a ship going down, a wall brought down, a
locomotive, a great battle. They are films of the game itself, made by `showcase`
(`src/bin/showcase/`, 2026-12-09):

```bash
cargo build --release --bin showcase
ALSA_CONFIG_PATH=$PWD/target/null-asound.conf ./target/release/showcase all
```

Each scene is a match set up to be looked at: a scenario puts its armies, walls, rails and
houses on the map (`Scenario::buildings` stand finished, a wagon is put on its owner's rails), and
a director sends the sides their orders through the command queue, as a player's would be. No
window is opened, no replay kept, and the settings this machine's player kept are not read: the
game as it ships. Nobody's sight is drawn (`Viewer::ONLOOKER`: no fog, every
side shown), nor the regions' borders and rings (`view::Clean`), nor a bar over anything. The
camera flies a path of keys (a Catmull-Rom curve through focus, height, tilt and turn). The
frames go to `ffmpeg` (H.264, CRF 18) as `target/showcase/<scene>.mp4`, 1920 × 1080 at 30 a
second, and four stills a scene as `<scene>-<n>.png`. `--frame W H`, `--fps N`, `--out DIR`
change that; `--stills-only` writes only the stills. All four take about two and a half minutes on
the development machine. `ffmpeg` must be on the path.

| scene | what is seen | length |
|---|---|---|
| `battle` | The steppe in the Empire age. Ottoman pikes, janissaries, horse on the wings and mangonels meet Byzantine swords, crossbows, cataphracts and mangonels, 108 a side. The lines close, the horse goes round the flanks at the shot, and the fight breaks into knots. | 26 s |
| `ships` | The coast, two fleets of ten (galleons, galleys, fire and siege ships). They close in two lines; the beaten list, settle and go under. Played at twice real time. | 30 s |
| `wall` | A Byzantine stone wall of 24 pieces with its towers and a gate, the castle behind, crossbowmen on the inside. Rams at the gate, two great cannon and twelve cannon on the pieces beside it: two pieces fall in dust and rubble. The first 18 s of the bombardment are played before the film starts. | 28 s |
| `locomotive` | The steppe in the Industrial age: two lines of rails between two stations, houses, two factories, a telegraph tower and a foundry beside them. Two engines leave the stations and cross in front of the foundry, steaming, the camera running alongside and then rising over the line. | 14 s |

![A still of each: the battle, the ships, the wall, the locomotive](showcase.jpg)

## With the HUD: the store's pictures

`--hud` plays a scene as its first player sees it on a phone: their fog, their HUD at a phone's
scale (`DisplayScale` 2.2: 873 × 491 logical pixels, a 2400 × 1080 phone's 873 × 393 a little
taller), what the scene names selected (its army by default; the engines in `locomotive`), and
the game's strategy camera following the path's focus from its own height, a few metres south
of it (the scene's `hud_south`), as the phone's panels cover the lower half. It writes
`<scene>-hud.mp4` and `<scene>-hud-<n>.png`; `tools/ui/store.py` makes the store's pictures of
them (`docs/store/`). The language is the system's, as on the game's first
run: `LANG=en_US.UTF-8` or `LANG=tr_TR.UTF-8` picks one.

## Faults

- The ships' fight is decided by who targets whom: the blue fleet always loses. The film does
  not care, but the HUD's ships end with an empty sea.
- The steam is round white puffs that do not stretch or thin with the wind.
- Bars are left out of the films entirely: an army's wounded cannot be told from its whole.
- Nothing is heard: the films are silent, though the game's sound plays where the camera looks.
  The music and the battle's sounds would have to be mixed in afterwards.
