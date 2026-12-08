#!/usr/bin/env python3
"""The game's sound effects, made from numbers: `python3 tools/audio/sfx.py [out_dir]`.

Writes `assets/audio/sfx/<cue>_<n>.ogg` (mono, 44.1 kHz, Vorbis) for every cue the game plays
(`src/sound/`), and `docs/art/sfx-sheet.png`: each sound's waveform and spectrogram, to look at.
Every sound is synthesised — partials, filtered noise, plucked strings — from a fixed seed, so a
run makes the same files. Needs numpy, Pillow and ffmpeg (with libvorbis).

These are the first sounds, made without a recording; docs/art/sound.md says what each is and
what is wrong with it.
"""

import subprocess
import sys
import tempfile
import wave
from pathlib import Path

import numpy as np

RATE = 44_100
ROOT = Path(__file__).resolve().parents[2]


# ---------------------------------------------------------------- building blocks


def time(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def decay(t, seconds):
    """An exponential fall to about -60 dB after `seconds`."""
    return np.exp(-6.9 * t / seconds)


def attack(t, seconds):
    """A rise from silence over `seconds`."""
    return np.clip(t / max(seconds, 1e-4), 0.0, 1.0)


def band(x, lo, hi, soft=0.15):
    """`x` with only its frequencies between `lo` and `hi` Hz (soft edges, through the FFT)."""
    spectrum = np.fft.rfft(x)
    f = np.fft.rfftfreq(len(x), 1.0 / RATE)
    # (the logistic step as a tanh, which does not overflow far from the edge)
    step = lambda z: 0.5 * (1.0 + np.tanh(z / 2.0))  # noqa: E731
    lo_edge = step((f - lo) / max(lo * soft, 1.0)) if lo > 0 else 1.0
    hi_edge = step((hi - f) / max(hi * soft, 1.0)) if hi else 1.0
    return np.fft.irfft(spectrum * lo_edge * hi_edge, len(x))


def noise(rng, seconds):
    return rng.standard_normal(int(seconds * RATE))


def hiss(rng, seconds, lo, hi):
    """Noise between `lo` and `hi` Hz at an RMS of 1, whatever the band's width — so the gains
    the cues mix their parts at mean the same in every band (a narrow band of white noise is
    otherwise many times quieter than a wide one)."""
    x = band(noise(rng, seconds), lo, hi)
    return x / max(float(np.sqrt(np.mean(x**2))), 1e-9)


def sweep(t, f0, f1):
    """A sine gliding from `f0` to `f1` Hz over `t`."""
    f = np.linspace(f0, f1, len(t))
    return np.sin(2 * np.pi * np.cumsum(f) / RATE)


def pluck(rng, hz, seconds, damping=0.996):
    """A plucked string (Karplus–Strong): a bowstring's twang."""
    n = int(seconds * RATE)
    period = max(2, int(RATE / hz))
    line = rng.uniform(-1, 1, period)
    out = np.empty(n)
    for i in range(n):
        out[i] = line[i % period]
        line[i % period] = damping * 0.5 * (line[i % period] + line[(i + 1) % period])
    return out


def place(out, sound, at):
    """Adds `sound` into `out` starting `at` seconds in."""
    i = int(at * RATE)
    j = min(len(out), i + len(sound))
    out[i:j] += sound[: j - i]
    return out


def finish(x, peak=0.85):
    """Peak-normalised, without DC, faded in over 1 ms and out over 15 ms (no click at either end)."""
    x = x - np.mean(x)
    x = x / max(np.max(np.abs(x)), 1e-9) * peak
    fade_in, fade_out = int(0.001 * RATE), int(0.015 * RATE)
    x[:fade_in] *= np.linspace(0, 1, fade_in)
    x[-fade_out:] *= np.linspace(1, 0, fade_out)
    return x


# ---------------------------------------------------------------- the cues


def clash(rng):
    """Steel on steel, or on mail: a blow that lands on a unit."""
    t = time(0.45)
    f0 = rng.uniform(900, 1400)
    ring = sum(a * np.sin(2 * np.pi * f0 * r * t + rng.uniform(0, 6.3)) * decay(t, d)
               for r, a, d in [(1.0, 1.0, 0.32), (2.32, 0.6, 0.24), (3.86, 0.45, 0.17), (5.1, 0.3, 0.12), (6.7, 0.2, 0.08)])
    hit = hiss(rng, 0.45, 2000, 9000) * decay(t, 0.012) * 1.2
    body = np.sin(2 * np.pi * 120 * t) * decay(t, 0.06) * 0.8
    return ring * 0.5 + hit + body


def thunk(rng):
    """A blow on timber and plaster: a hit on a building."""
    t = time(0.35)
    knock = hiss(rng, 0.35, 150, 1200) * decay(t, 0.08)
    low = np.sin(2 * np.pi * rng.uniform(70, 90) * t) * decay(t, 0.12) * 1.2
    wood = np.sin(2 * np.pi * rng.uniform(380, 440) * t) * decay(t, 0.06) * 0.6
    return knock + low + wood


def arrow(rng):
    """A bow loosed: the string's twang, the shaft's whoosh."""
    t = time(0.4)
    twang = pluck(rng, rng.uniform(90, 120), 0.4, 0.993) * decay(t, 0.2) * 0.5
    whoosh = hiss(rng, 0.4, 900, 3200) * attack(t, 0.06) * decay(t, 0.3) * 0.45
    return twang + whoosh


def musket(rng):
    """A matchlock or a rifle: the crack, the boom, the smoke's tail."""
    t = time(0.9)
    crack = noise(rng, 0.9) * decay(t, 0.004) * 0.9
    boom = hiss(rng, 0.9, 40, 600) * decay(t, 0.25) * 1.5
    thump = np.sin(2 * np.pi * 60 * t) * decay(t, 0.3)
    tail = hiss(rng, 0.9, 80, 900) * decay(t, 0.7) * 0.4
    return crack + boom + thump + tail


def cannon(rng):
    """A cannon or a field gun: a deep boom that rolls away."""
    t = time(2.2)
    crack = hiss(rng, 2.2, 200, 6000) * decay(t, 0.006) * 0.8
    boom = hiss(rng, 2.2, 25, 300) * decay(t, 0.8) * 1.6
    thump = sweep(t, 46, 30) * decay(t, 0.9) * 1.5
    roll = hiss(rng, 2.2, 30, 180) * attack(t, 0.15) * decay(t, 1.8) * 0.9
    return crack + boom + thump + roll


def catapult(rng):
    """A mangonel's arm: a creak, the thump of the beam, the stone's whoosh."""
    t = time(0.7)
    creak_f = 170 + 25 * np.sin(2 * np.pi * 7 * t) + rng.uniform(-10, 10)
    creak = np.sign(np.sin(2 * np.pi * np.cumsum(creak_f) / RATE)) * attack(t, 0.03) * decay(t, 0.15) * 0.15
    creak = band(creak, 150, 2500)
    # (the beam strikes its stop: a 2 ms rise, or the knock is a click across every frequency)
    hit = t[: int(0.4 * RATE)]
    beam = place(np.zeros_like(t), np.sin(2 * np.pi * 65 * hit) * attack(hit, 0.002) * decay(hit, 0.15) * 1.4, 0.12)
    knock = place(np.zeros_like(t), hiss(rng, 0.4, 100, 700) * attack(hit, 0.002) * decay(hit, 0.07), 0.12)
    whoosh = place(np.zeros_like(t), hiss(rng, 0.5, 400, 1800) * attack(t[: int(0.5 * RATE)], 0.08) * decay(t[: int(0.5 * RATE)], 0.35) * 0.5, 0.15)
    return creak + beam + knock + whoosh


def fall(rng):
    """A body falling to the ground."""
    t = time(0.5)
    thud = np.sin(2 * np.pi * rng.uniform(60, 80) * t) * decay(t, 0.15)
    earth = hiss(rng, 0.5, 40, 400) * decay(t, 0.12) * 1.2
    rustle = hiss(rng, 0.5, 1000, 4000) * decay(t, 0.2) * 0.25
    return thud + earth + rustle


def collapse(rng):
    """A building falling apart: a rumble, timbers cracking, debris."""
    t = time(2.8)
    rumble = hiss(rng, 2.8, 25, 250) * attack(t, 0.1) * decay(t, 1.8) * 2.0
    out = rumble
    for _ in range(18):
        at = rng.uniform(0.0, 1.5)
        crack = thunk(rng) * rng.uniform(0.3, 0.9) * np.exp(-at)
        out = place(out, crack, at)
    grains = hiss(rng, 2.8, 2000, 6000) * (rng.random(len(t)) < 0.002) * 6.0
    out += band(grains, 1500, 7000) * decay(t, 1.2)
    return out


def splash(rng):
    """A ship going down: the water's rush and its bubbles."""
    t = time(1.2)
    rush = hiss(rng, 1.2, 500, 9000) * attack(t, 0.02) * decay(t, 0.5)
    out = rush
    for _ in range(15):
        at = rng.uniform(0.1, 0.9)
        b = time(0.03)
        bubble = sweep(b, rng.uniform(400, 700), rng.uniform(900, 1400)) * decay(b, 0.03) * rng.uniform(0.1, 0.3)
        out = place(out, bubble, at)
    return out


def built(rng):
    """A building finished: three hammer knocks."""
    t = time(0.9)
    out = np.zeros_like(t)
    for i, at in enumerate([0.0, 0.18, 0.36]):
        k = time(0.25)
        knock = hiss(rng, 0.25, 300, 2500) * decay(k, 0.03) + np.sin(2 * np.pi * (520 - 30 * i) * k) * decay(k, 0.08) * 0.5
        out = place(out, knock, at)
    return out


def horn(rng):
    """The war horn: an attack where the player is not looking."""
    out = np.zeros(int(1.6 * RATE))
    for at, seconds, hz in [(0.0, 0.5, 196.0), (0.6, 0.95, 196.0)]:
        t = time(seconds)
        f = hz * (1 + 0.005 * np.sin(2 * np.pi * 5 * t)) * (1 - 0.04 * decay(t, 0.12))
        phase = 2 * np.pi * np.cumsum(f) / RATE
        tone = sum(np.sin(n * phase) / n**1.2 for n in range(1, 13))
        envelope = attack(t, 0.12) * np.clip((seconds - t) / 0.25, 0.0, 1.0)
        breath = hiss(rng, seconds, 300, 3000) * 0.04
        out = place(out, band(tone * envelope, 0, 2600) + breath * envelope, at)
    return out


def click(rng):
    """A button pressed: a short wooden tick."""
    t = time(0.06)
    return hiss(rng, 0.06, 2000, 5000) * decay(t, 0.008) + np.sin(2 * np.pi * 1200 * t) * decay(t, 0.015) * 0.6


def bell(t, hz, seconds):
    """A small bell struck: its inharmonic partials (1, 2.76, 5.40, 8.93 times the note), the high
    ones dying first."""
    partials = [(1.0, 1.0, 1.0), (2.76, 0.45, 0.55), (5.40, 0.22, 0.3), (8.93, 0.1, 0.18)]
    return sum(np.sin(2 * np.pi * hz * k * t) * a * decay(t, seconds * d) for k, a, d in partials)


def refuse(rng):
    """An order the game will not carry out (not enough to pay, no room, no house): two dull knocks
    on wood, E4 then B3 — high enough for a laptop's speakers — the second lower: a "no" that does
    not scold."""
    out = np.zeros(int(0.26 * RATE))
    for at, hz in [(0.0, 330.0), (0.11, 247.0)]:
        t = time(0.14)
        body = np.sin(2 * np.pi * hz * t) * decay(t, 0.09) + 0.35 * np.sin(2 * np.pi * hz * 2.1 * t) * decay(t, 0.04)
        tap = hiss(rng, 0.14, 600, 2500) * decay(t, 0.006) * 0.25
        out = place(out, body + tap, at)
    return band(out, 80, 4000)


def chime(rng):
    """Good news for the player — a region taken, a step of the tutorial done: two small bells
    rising a fifth, C6 then G6."""
    out = np.zeros(int(0.95 * RATE))
    for at, hz, loud in [(0.0, 1046.5, 0.8), (0.12, 1568.0, 1.0)]:
        t = time(0.8)
        out = place(out, bell(t, hz, 0.7) * loud, at)
    return out + hiss(rng, len(out) / RATE, 4000, 9000) * decay(time(len(out) / RATE), 0.01) * 0.05


def fanfare(rng):
    """A new age reached, or the tutorial finished: the horn's brass in a short rising call, G3 C4
    E4, the last held."""
    out = np.zeros(int(1.5 * RATE))
    for at, seconds, hz in [(0.0, 0.18, 196.0), (0.2, 0.18, 261.6), (0.4, 0.95, 329.6)]:
        t = time(seconds)
        f = hz * (1 + 0.004 * np.sin(2 * np.pi * 5.5 * t)) * (1 - 0.03 * decay(t, 0.06))
        phase = 2 * np.pi * np.cumsum(f) / RATE
        tone = sum(np.sin(n * phase) / n**1.05 for n in range(1, 15))
        envelope = attack(t, 0.03) * np.clip((seconds - t) / 0.12, 0.0, 1.0)
        breath = hiss(rng, seconds, 400, 4000) * 0.03
        out = place(out, band(tone * envelope, 0, 4200) + breath * envelope, at)
    return out


def warn(rng):
    """Bad news for the player — a region lost, a rival near winning: a low bell, twice, falling
    a minor third, A4 then F#4."""
    out = np.zeros(int(1.2 * RATE))
    for at, hz in [(0.0, 440.0), (0.3, 370.0)]:
        t = time(0.9)
        out = place(out, band(bell(t, hz, 0.8), 0, 3000), at)
    return out + hiss(rng, len(out) / RATE, 200, 800) * decay(time(len(out) / RATE), 0.05) * 0.03


# Each cue, how many takes of it, and the maker.
CUES = [
    ("clash", 4, clash),
    ("thunk", 3, thunk),
    ("arrow", 3, arrow),
    ("musket", 2, musket),
    ("cannon", 2, cannon),
    ("catapult", 2, catapult),
    ("fall", 2, fall),
    ("collapse", 2, collapse),
    ("splash", 1, splash),
    ("built", 1, built),
    ("horn", 1, horn),
    ("click", 1, click),
    ("refuse", 1, refuse),
    ("chime", 1, chime),
    ("fanfare", 1, fanfare),
    ("warn", 1, warn),
]


# ---------------------------------------------------------------- writing and looking


def write_ogg(samples, path):
    pcm = (np.clip(samples, -1, 1) * 32767).astype(np.int16)
    with tempfile.NamedTemporaryFile(suffix=".wav") as tmp:
        with wave.open(tmp.name, "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(RATE)
            w.writeframes(pcm.tobytes())
        subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", tmp.name, "-c:a", "libvorbis", "-q:a", "4", str(path)], check=True)


def tile(samples, name, width=360, height=150):
    """The sound's waveform over its spectrogram (0–8 kHz, log magnitude), with its name."""
    from PIL import Image, ImageDraw

    img = Image.new("RGB", (width, height), (24, 20, 16))
    draw = ImageDraw.Draw(img)
    wave_h = 50
    # Waveform: the peak in each column.
    cols = np.array_split(samples, width)
    for x, c in enumerate(cols):
        p = float(np.max(np.abs(c))) if len(c) else 0.0
        draw.line([(x, wave_h / 2 - p * wave_h / 2), (x, wave_h / 2 + p * wave_h / 2)], fill=(214, 182, 120))
    # Spectrogram.
    frame, hop = 1024, max(1, len(samples) // width)
    window = np.hanning(frame)
    spec_h = height - wave_h - 16
    padded = np.concatenate([samples, np.zeros(frame)])
    image = np.zeros((spec_h, width))
    bins = np.fft.rfftfreq(frame, 1 / RATE)
    top = np.searchsorted(bins, 8000)
    for x in range(width):
        seg = padded[x * hop: x * hop + frame]
        if len(seg) < frame:
            break
        mag = np.abs(np.fft.rfft(seg * window))[:top]
        rows = np.array_split(mag, spec_h)
        image[:, x] = [float(np.max(r)) if len(r) else 0.0 for r in rows][::-1]
    db = 20 * np.log10(image + 1e-6)
    db = np.clip((db - (db.max() - 60)) / 60, 0, 1)
    rgb = (np.stack([db * 255, db * 170, db * 60], axis=-1)).astype(np.uint8)
    img.paste(Image.fromarray(rgb), (0, wave_h))
    seconds = len(samples) / RATE
    draw.text((4, height - 14), f"{name}  {seconds:.2f} s", fill=(236, 226, 200))
    return img


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "assets/audio/sfx"
    out.mkdir(parents=True, exist_ok=True)
    tiles = []
    for name, takes, make in CUES:
        for n in range(1, takes + 1):
            # (seeded from the cue's name and take: the same files on every run)
            rng = np.random.default_rng([ord(c) for c in name] + [n])
            samples = finish(make(rng))
            path = out / f"{name}_{n}.ogg"
            write_ogg(samples, path)
            tiles.append(tile(samples, f"{name}_{n}"))
            print(f"{path.relative_to(ROOT) if path.is_relative_to(ROOT) else path}: {len(samples) / RATE:.2f} s")
    from PIL import Image

    across = 4
    w, h = tiles[0].size
    sheet = Image.new("RGB", (across * w + (across + 1) * 6, ((len(tiles) + across - 1) // across) * (h + 6) + 6), (12, 10, 8))
    for i, t in enumerate(tiles):
        sheet.paste(t, (6 + (i % across) * (w + 6), 6 + (i // across) * (h + 6)))
    sheet_path = ROOT / "docs/art/sfx-sheet.png"
    sheet.save(sheet_path)
    print(f"{sheet_path.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
