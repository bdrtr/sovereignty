"""The nations' artworks: one work of its own time for each nation, shown behind the main menu and
on the match settings' nation sheet (`docs/art/artworks.md`). Each is a public-domain work The
Metropolitan Museum of Art gives away under CC0 (Open Access): fetched from the Met's collection
API by its object number, its painting cut out of the page or the frame, made smaller, and written
as `assets/ui/art/<nation>.jpg`.

    python3 tools/ui/artworks.py             # fetches all four, writes assets/ui/art/
    python3 tools/ui/artworks.py ottoman     # only these
    python3 tools/ui/artworks.py --from DIR  # with the Met's full images already in DIR/<id>.jpg

Refuses a work the Met does not mark public domain. Needs Pillow and the network (or `--from`).
"""

import argparse
import io
import json
import sys
import time
import urllib.request
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/ui/art"
API = "https://collectionapi.metmuseum.org/public/collection/v1/objects/"

#: Each nation's work: the Met's object number, and the part of its image kept, as fractions of
#: the whole (left, top, right, bottom) — the painting, without the page's text or the margin.
WORKS = {
    # "Ottoman Army Entering a City", a folio from a Divan of Mahmud 'Abd al-Baqi, Istanbul,
    # last quarter of the 16th century: the whole painting, the gate tower's flags to the riders.
    "ottoman": (450587, (0.08, 0.12, 0.86, 0.79)),
    # Medallion with Saint George, from an icon frame, Byzantine, about 1100: gold and cloisonné
    # enamel, the whole of it — cut out of the museum's white ground and laid on the menu's dark
    # one, in the middle of a wide picture (`GROUND`).
    "byzantine": (464547, (0.0, 0.0, 1.0, 1.0)),
    # "The Combat of Rustam and Ashkabus", a folio of the Great Mongol Shahnama, made at the
    # Mongol Ilkhans' court in Tabriz in the 1330s: the band of the painting between the text.
    "mongol": (452637, (0.10, 0.527, 0.81, 0.70)),
    # A leaf of an English psalter, about 1270: its lower picture, the armed men of the Betrayal.
    "england": (466371, (0.18, 0.495, 0.86, 0.83)),
}

#: The works photographed on a white ground (a medallion, not a painting): cut out round, laid in
#: the middle of a dark picture this wide for its height, so a wide window shows all of it.
GROUND = {"byzantine": 16 / 9}
#: That dark ground: the menu's slate at its middle (`src/hud/mod.rs`, `BACKDROP_MIDDLE`, as sRGB).
SLATE = (28, 37, 54)

#: The longest side kept, pixels: enough to fill a large window behind the menu.
LONGEST = 1920
QUALITY = 85


def fetch(url: str, raw: bool = False):
    request = urllib.request.Request(url, headers={"User-Agent": "sovereignty-artworks/1.0"})
    for attempt in range(4):
        try:
            with urllib.request.urlopen(request, timeout=90) as r:
                data = r.read()
                return data if raw else json.loads(data)
        except OSError:
            if attempt == 3:
                raise
            time.sleep(3)


def on_ground(image: Image.Image, aspect: float) -> Image.Image:
    """A work photographed on a white ground, cut out of it and laid in the middle of a slate
    picture `aspect` times as wide as high, a tenth of the height round it. What is kept, row by
    row, is everything from the first to the last pixel that is not the pale, grey ground — so a
    pale part inside the work stays — its edge softened by a pixel."""
    rgb = image.convert("RGB")
    w, h = rgb.size
    hsv = rgb.convert("HSV")
    px, pv = rgb.load(), hsv.load()
    mask = Image.new("L", (w, h), 0)
    draw = ImageDraw.Draw(mask)
    top, bottom = h, 0
    for y in range(h):
        row = [x for x in range(w) if not (min(px[x, y]) > 175 and pv[x, y][1] < 40)]
        if len(row) > w // 50:
            draw.line(((row[0], y), (row[-1], y)), fill=255)
            top, bottom = min(top, y), max(bottom, y)
    mask = mask.filter(ImageFilter.MinFilter(5)).filter(ImageFilter.GaussianBlur(1.2))
    left, _, right, _ = mask.getbbox()
    work, mask = rgb.crop((left, top, right, bottom + 1)), mask.crop((left, top, right, bottom + 1))
    height = round(work.height * 1.2)
    ground = Image.new("RGB", (round(height * aspect), height), SLATE)
    ground.paste(work, ((ground.width - work.width) // 2, (height - work.height) // 2), mask)
    return ground


def make(nation: str, source: Path | None) -> None:
    number, (left, top, right, bottom) = WORKS[nation]
    record = fetch(f"{API}{number}")
    if not record.get("isPublicDomain"):
        sys.exit(f"{nation}: the Met's object {number} is not marked public domain")
    if source:
        image = Image.open(source / f"{number}.jpg")
    else:
        image = Image.open(io.BytesIO(fetch(record["primaryImage"], raw=True)))
    image = image.convert("RGB")
    w, h = image.size
    image = image.crop((round(left * w), round(top * h), round(right * w), round(bottom * h)))
    if nation in GROUND:
        image = on_ground(image, GROUND[nation])
    scale = min(1.0, LONGEST / max(image.size))
    if scale < 1.0:
        image = image.resize((round(image.width * scale), round(image.height * scale)), Image.LANCZOS)
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / f"{nation}.jpg"
    image.save(path, quality=QUALITY, optimize=True, progressive=False)
    print(f"{path.relative_to(ROOT)}: {image.width} x {image.height}, {path.stat().st_size // 1024} KB — "
          f"{record['title']} ({record['objectDate']}), {record['objectURL']}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("nations", nargs="*", help="nations to make (all without)")
    parser.add_argument("--from", dest="source", type=Path, help="a folder of the Met's full images, <id>.jpg")
    args = parser.parse_args()
    unknown = [n for n in args.nations if n not in WORKS]
    if unknown:
        sys.exit(f"no work for: {', '.join(unknown)}")
    for nation in args.nations or WORKS:
        make(nation, args.source)


if __name__ == "__main__":
    main()
