"""The nations' themes that are free music, not made for the game (`docs/art/music.md`, "Free
themes"): each fetched from where its licence says it may be had, cut to the part the game plays,
faded where it is cut, and made as every theme is — Ogg Vorbis q5, 44.1 kHz stereo, −18 LUFS
integrated, true peak under −1.5 dB (ffmpeg's loudnorm, measured, then a linear gain).

    python3 tools/audio/music.py                # every theme in TRACKS
    python3 tools/audio/music.py mongol/battle  # only these
    python3 tools/audio/music.py --from DIR     # with the files already in DIR/<nation>_<theme>.*

Only CC0 / public-domain and CC BY music is used (the game's own assets are not free); each
theme's credit is in `docs/art/music.md` and in TRACKS. Needs ffmpeg and the network (or --from).
"""

import argparse
import json
import re
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/audio/music"

#: Each theme: where it comes from (`url`, the file; `page`, where its licence is said), its
#: licence and credit, and the part kept — from `start` for `length` seconds (none: to its end),
#: faded in over `fade_in` and out over `fade_out` seconds.
KM = "Kevin MacLeod (incompetech.com), licensed under Creative Commons: By Attribution 4.0"
KM_PAGE = "https://incompetech.com/music/royalty-free/index.html?isrc="
TRACKS: dict[str, dict] = {
    "ottoman/battle": {
        "title": "Old Road", "credit": KM, "licence": "CC BY 4.0",
        "url": "https://incompetech.com/music/royalty-free/mp3-royaltyfree/Old%20Road.mp3", "page": KM_PAGE + "USUAN1100725",
    },
    "ottoman/defeat": {
        "title": "Desert City", "credit": KM, "licence": "CC BY 4.0",
        "url": "https://incompetech.com/music/royalty-free/mp3-royaltyfree/Desert%20City.mp3", "page": KM_PAGE + "USUAN1100564",
        "length": 40, "fade_out": 6,
    },
    "ottoman/industrial_start": {
        "title": "Hamidiye Marşı (Necip Paşa, 1876), Odeon Saz Heyeti, 78 rpm, 1908–12",
        "credit": "public domain", "licence": "public domain",
        "url": "https://upload.wikimedia.org/wikipedia/commons/d/df/Hamidiye_March_by_Nedjib_Pasha.ogg",
        "page": "https://commons.wikimedia.org/wiki/File:Hamidiye_March_by_Nedjib_Pasha.ogg",
    },
    "ottoman/industrial_battle": {
        "title": "Plevne Marşı, Gaisberg's recording, 78 rpm",
        "credit": "public domain", "licence": "public domain",
        "url": "https://upload.wikimedia.org/wikipedia/commons/9/9f/Plevna_March.ogg",
        "page": "https://commons.wikimedia.org/wiki/File:Plevna_March.ogg",
    },
    "byzantine/battle": {
        "title": "Greek boss battle", "credit": "Spring Spring (opengameart.org), CC0",
        "licence": "CC0", "url": "https://opengameart.org/sites/default/files/greek%20boss%20battle_0.ogg",
        "page": "https://opengameart.org/content/experimenting-with-greek-instrument-samples",
    },
    "byzantine/victory": {
        "title": "Heavy Interlude", "credit": KM, "licence": "CC BY 4.0",
        "url": "https://incompetech.com/music/royalty-free/mp3-royaltyfree/Heavy%20Interlude.mp3", "page": KM_PAGE + "USUAN1100515",
    },
    "byzantine/defeat": {
        "title": "Virtutes Instrumenti", "credit": KM, "licence": "CC BY 4.0",
        "url": "https://incompetech.com/music/royalty-free/mp3-royaltyfree/Virtutes%20Instrumenti.mp3", "page": KM_PAGE + "USUAN1100801",
        "length": 45, "fade_out": 6,
    },
    "byzantine/industrial_start": {
        "title": "Rimsky-Korsakov, Russian Easter Festival Overture (1888), its chant-like opening",
        "credit": "Musopen Symphony, public domain", "licence": "public domain",
        "url": "https://upload.wikimedia.org/wikipedia/commons/2/21/Rimsky_Korsakov_-_Russian_Easter_Festival_Overture%2C_Op._36_%28Musopen_Symphony%29.flac",
        "page": "https://commons.wikimedia.org/wiki/File:Rimsky_Korsakov_-_Russian_Easter_Festival_Overture,_Op._36_(Musopen_Symphony).flac",
        "length": 155, "fade_out": 6,
    },
    "byzantine/industrial_battle": {
        "title": "Rimsky-Korsakov, Russian Easter Festival Overture (1888), its Allegro",
        "credit": "Musopen Symphony, public domain", "licence": "public domain",
        "url": "https://upload.wikimedia.org/wikipedia/commons/2/21/Rimsky_Korsakov_-_Russian_Easter_Festival_Overture%2C_Op._36_%28Musopen_Symphony%29.flac",
        "page": "https://commons.wikimedia.org/wiki/File:Rimsky_Korsakov_-_Russian_Easter_Festival_Overture,_Op._36_(Musopen_Symphony).flac",
        "start": 560, "length": 140, "fade_in": 1.5, "fade_out": 5,
    },
    "mongol/industrial_start": {
        "title": "Borodin, In the Steppes of Central Asia (1880)",
        "credit": "Musopen Symphony Orchestra, CC0", "licence": "CC0",
        "url": "https://upload.wikimedia.org/wikipedia/commons/b/be/Alexander_Borodin_-_In_The_Steppes_Of_Central_Asia.ogg",
        "page": "https://commons.wikimedia.org/wiki/File:Alexander_Borodin_-_In_The_Steppes_Of_Central_Asia.ogg",
        "start": 2, "length": 231, "fade_out": 7,
    },
    "mongol/industrial_battle": {
        "title": "Elgar, The Crown of India, March of the Mogul Emperors (1912)",
        "credit": "\"The President's Own\" United States Marine Band, public domain (a US government work)",
        "licence": "public domain",
        "url": "https://upload.wikimedia.org/wikipedia/commons/e/e7/The_Crown_of_India_Suite%2C_5._March_of_the_Mogul_Emperors_-_U.S._Marine_Band.ogg",
        "page": "https://commons.wikimedia.org/wiki/File:The_Crown_of_India_Suite,_5._March_of_the_Mogul_Emperors_-_U.S._Marine_Band.ogg",
        "length": 219, "fade_out": 3,
    },
    "england/battle": {
        "title": "Minstrel Guild", "credit": KM, "licence": "CC BY 4.0",
        "url": "https://incompetech.com/music/royalty-free/mp3-royaltyfree/Minstrel%20Guild.mp3", "page": KM_PAGE + "USUAN1200098",
    },
    "england/victory": {
        "title": "Medieval: Victory Theme", "credit": "RandomMind (opengameart.org), CC0",
        "licence": "CC0", "url": "https://opengameart.org/sites/default/files/victory.wav",
        "page": "https://opengameart.org/content/medieval-victory-theme",
    },
    "england/defeat": {
        "title": "Suonatore di Liuto", "credit": KM, "licence": "CC BY 4.0",
        "url": "https://incompetech.com/music/royalty-free/mp3-royaltyfree/Suonatore%20di%20Liuto.mp3", "page": KM_PAGE + "USUAN1400023",
        "length": 40, "fade_out": 6,
    },
    "england/industrial_start": {
        "title": "Thaxted (Holst)", "credit": KM, "licence": "CC BY 4.0",
        "url": "https://incompetech.com/music/royalty-free/mp3-royaltyfree/Thaxted.mp3", "page": KM_PAGE + "USUAN1100051",
    },
    "england/industrial_battle": {
        "title": "Holst, First Suite in E-flat for military band (1909), III. March",
        "credit": "\"The President's Own\" United States Marine Band, public domain (a US government work)",
        "licence": "public domain",
        "url": "https://upload.wikimedia.org/wikipedia/commons/2/29/Holst_First_Suite_March.ogg",
        "page": "https://commons.wikimedia.org/wiki/File:Holst_First_Suite_March.ogg",
    },
}

LUFS = -18.0
PEAK = -1.5


def fetch(url: str, to: Path) -> None:
    request = urllib.request.Request(url, headers={"User-Agent": "game-audio-research/1.0"})
    for attempt in range(4):
        try:
            with urllib.request.urlopen(request, timeout=120) as r:
                to.write_bytes(r.read())
            return
        except OSError:
            if attempt == 3:
                raise
            time.sleep(5)


def make(name: str, source: Path) -> None:
    track = TRACKS[name]
    nation, theme = name.split("/")
    out = OUT / nation / f"{theme}.ogg"
    out.parent.mkdir(parents=True, exist_ok=True)
    cut = ["-ss", str(track.get("start", 0))]
    if track.get("length"):
        cut += ["-t", str(track["length"])]
    fades = []
    if track.get("fade_in"):
        fades.append(f"afade=t=in:d={track['fade_in']}")
    if track.get("fade_out") and track.get("length"):
        start = track["length"] - track["fade_out"]
        fades.append(f"afade=t=out:st={start}:d={track['fade_out']}")
    shape = ",".join(fades + ["aresample=44100", "aformat=channel_layouts=stereo"])
    with tempfile.TemporaryDirectory() as tmp:
        wav = Path(tmp) / "cut.wav"
        subprocess.run(["ffmpeg", "-v", "error", "-y", *cut, "-i", str(source), "-af", shape,
                        str(wav)], check=True)
        # Measured first, then one linear gain: the dynamics as they were.
        probe = subprocess.run(
            ["ffmpeg", "-hide_banner", "-i", str(wav), "-af",
             f"loudnorm=I={LUFS}:TP={PEAK}:LRA=20:print_format=json", "-f", "null", "-"],
            capture_output=True, text=True, check=True)
        m = json.loads(re.search(r"\{[^{}]*\"input_i\"[^{}]*\}", probe.stderr).group(0))
        gain = LUFS - float(m["input_i"])
        gain = min(gain, PEAK - float(m["input_tp"]))
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(wav), "-af",
                        f"volume={gain:.2f}dB", "-c:a", "libvorbis", "-q:a", "5",
                        "-map_metadata", "-1", str(out)], check=True)
    print(f"{out.relative_to(ROOT)}: {track['title']} — {track['credit']} ({gain:+.1f} dB)")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("themes", nargs="*", help="nation/theme to make (all without)")
    parser.add_argument("--from", dest="source", type=Path,
                        help="a folder of the sources, <nation>_<theme>.<ext>")
    args = parser.parse_args()
    unknown = [t for t in args.themes if t not in TRACKS]
    if unknown:
        sys.exit(f"no such theme: {', '.join(unknown)}")
    with tempfile.TemporaryDirectory() as tmp:
        for name in args.themes or TRACKS:
            stem = name.replace("/", "_")
            if args.source:
                found = sorted(args.source.glob(f"{stem}.*"))
                if not found:
                    sys.exit(f"{name}: no {stem}.* in {args.source}")
                source = found[0]
            else:
                source = Path(tmp) / f"{stem}{Path(TRACKS[name]['url']).suffix}"
                fetch(TRACKS[name]["url"], source)
            make(name, source)


if __name__ == "__main__":
    main()
