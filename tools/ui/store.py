"""The store's and the repository page's pictures, from the showcase's own frames
(`docs/art/showcase.md`): the screenshots as a player sees the game on a phone, in English and in
Turkish, and the wide pictures that carry the game's name.

    cargo build --release --bin showcase
    python3 tools/ui/store.py                 # films the stills it needs, then writes docs/store/
    python3 tools/ui/store.py --frames DIR    # with stills already filmed into DIR/{film,en,tr}

Writes into `docs/store/`:
- `en/<n>.jpg`, `tr/<n>.jpg`: the screenshots, 1920 x 1080 (Google Play: 16:9, at least 1080 px
  for a game's to be shown large; the web page's alike), the HUD at a phone's scale, in each
  language.
- `feature-graphic.jpg`: Google Play's 1024 x 500 banner — a still of the battle, the icon's
  wreath and the name on the menu's slate at its left.
- `social-preview.jpg`: GitHub's 1280 x 640 card, the same composed wider.

Needs Pillow, rsvg-convert (the icon's wreath) and the release `showcase`.
"""

import argparse
import os
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parent / "flat"))
import app_icon  # noqa: E402
import kit  # noqa: E402

REPO = kit.REPO
STORE = REPO / "docs/store"
SHOWCASE = REPO / "target/release/showcase"
PHONE_SHOT = REPO / "target/release/phone_shot"
BOLD = REPO / "assets/fonts/NotoSans-Bold.ttf"

# The screenshots, in the order the store shows them: `<scene>-hud-<still>` of the showcase, or one
# of the `SCREENS`. Not the match settings: at a phone's scale their panel fills half the screen.
SHOTS = ["battle-hud-2", "village-hud-2", "ships-hud-2", "wall-hud-3", "locomotive-hud-3", "battle-hud-3", "menu"]
# The game's screens before a match, as `phone_shot --<screen>` draws them at the showcase's phone
# scale.
SCREENS = ["settings", "menu"]
# The wide pictures' still (`--hud` not given: no one's sight, no HUD).
BANNER = "battle-2"
LANGUAGES = {"en": "en_US.UTF-8", "tr": "tr_TR.UTF-8"}
# The name's colour and the slate's, as the browser's loading page has them.
NAME, SLATE = (238, 241, 245), (7, 9, 13)


def film(frames):
    """Films the stills: every scene without the HUD, then with it in each language, and the match
    settings and the main menu at the same phone's scale."""
    if not SHOWCASE.exists() or not PHONE_SHOT.exists():
        sys.exit("build them first: cargo build --release --bin showcase --bin phone_shot")
    env = dict(os.environ, ALSA_CONFIG_PATH=str(REPO / "target/null-asound.conf"))
    takes = [("film", [], None)] + [(lang, ["--hud"], locale) for lang, locale in LANGUAGES.items()]
    for folder, flags, locale in takes:
        if locale:
            env.update(LANG=locale, LC_ALL=locale)
        subprocess.run([str(SHOWCASE), "all", "--stills-only", "--out", str(frames / folder), *flags],
                       check=True, env=env, cwd=REPO, stdout=subprocess.DEVNULL)
        if locale:
            for screen in SCREENS:
                subprocess.run([str(PHONE_SHOT), str(frames / folder / f"{screen}.png"), "--frame", "1920", "1080",
                                "--density", "2.2", "--safe", "0", "0", "0", "0", f"--{screen}"],
                               check=True, env=env, cwd=REPO, stdout=subprocess.DEVNULL)


def screenshots(frames):
    written = []
    for lang in LANGUAGES:
        out = STORE / lang
        out.mkdir(parents=True, exist_ok=True)
        for old in out.glob("*.jpg"):
            old.unlink()
        for n, shot in enumerate(SHOTS, 1):
            path = out / f"{n}.jpg"
            Image.open(frames / lang / f"{shot}.png").convert("RGB").save(path, quality=90, optimize=True)
            written.append(path)
    return written


def banner(frames, size):
    """The battle filling `size`, the slate over its left fifth fading out by its middle, the
    wreath and the game's name there."""
    w, h = size
    still = Image.open(frames / "film" / f"{BANNER}.png").convert("RGB")
    # Cut to the banner's shape about the still's middle, then scaled.
    sw, sh = still.size
    cut_h = min(sh, round(sw * h / w))
    top = (sh - cut_h) // 2
    picture = still.crop((0, top, sw, top + cut_h)).resize((w, h), Image.LANCZOS).convert("RGBA")
    # The slate over the left fifth, fading out by the middle.
    shade = Image.new("L", (w, 1))
    for x in range(w):
        f = max(0.0, x / w - 0.18) / 0.34
        shade.putpixel((x, 0), round(248 * max(0.0, 1.0 - f) ** 1.6))
    slate = Image.new("RGBA", (w, h), SLATE + (255,))
    slate.putalpha(shade.resize((w, h)))
    picture.alpha_composite(slate)
    # The wreath and the name, together a block about the left fifth's middle.
    mark = round(h * 0.40)
    wreath = kit.render([app_icon.emblem(0.96)], mark)
    font = ImageFont.truetype(str(BOLD), round(h * 0.068))
    name = "SOVEREIGNTY"
    spacing = font.size * 0.2
    widths = [font.getlength(c) for c in name]
    text_w = sum(widths) + spacing * (len(name) - 1)
    gap = round(h * 0.05)
    block_h = mark + gap + font.size
    cx, top = round(w * 0.19), (h - block_h) // 2
    picture.alpha_composite(wreath, (cx - mark // 2, top))
    draw = ImageDraw.Draw(picture)
    x = cx - text_w / 2
    for c, cw in zip(name, widths):
        draw.text((x, top + mark + gap), c, font=font, fill=NAME + (255,))
        x += cw + spacing
    return picture.convert("RGB")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--frames", type=Path, help="stills already filmed: DIR/film, DIR/en, DIR/tr")
    args = ap.parse_args()
    frames = args.frames or REPO / "target/store"
    if not args.frames:
        film(frames)
    written = screenshots(frames)
    for name, size in [("feature-graphic.jpg", (1024, 500)), ("social-preview.jpg", (1280, 640))]:
        banner(frames, size).save(STORE / name, quality=92, optimize=True)
        written.append(STORE / name)
    for path in written:
        print(path.relative_to(REPO))


if __name__ == "__main__":
    main()
