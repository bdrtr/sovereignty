"""The units' voices (`docs/art/voices.md`), made on this computer with Chatterbox Multilingual
(Resemble AI, MIT licence) — no recording, no service. The lines are read from the script's tables
in `docs/art/voices.md`; each nation in a language the model speaks (Turkish, Greek, English for
the Middle English) is made, the Mongols' left silent (the model has no Mongolian).

Who speaks: eight speakers, one to a role, none a real person's voice. Each is the model's own
voice reading a neutral sentence in the nation's language, then made another speaker — its pitch
and the size of its throat (formants) moved with Rubber Band — and that is the voice the model is
given to speak the role's lines in (`SPEAKERS`).

Each line is said `TAKES` times (more, up to `MOST_TAKES`, while none is heard right); each take is cut to its sound, heard back by Whisper
(large-v3-turbo), and the one heard nearest to what it should say is kept, if under two seconds.
`report.tsv` in the work folder says, line by line, what was heard. The kept takes are made as the
game wants them: mono, 44.1 kHz, −18 LUFS, peaks under −1 dBFS, Vorbis q4.

    python3 -m venv ~/.cache/sovereignty-voices
    ~/.cache/sovereignty-voices/bin/pip install chatterbox-tts==0.1.7 "setuptools<81" \\
        soundfile librosa pyloudnorm
    ~/.cache/sovereignty-voices/bin/python tools/voices/make_voices.py [--work DIR] [nation ...]
        [--only LINE ...]

Needs an NVIDIA GPU (6 GB is enough), `rubberband` and `ffmpeg` (with libvorbis). The first run
downloads the two models (some 5 GB, into the Hugging Face cache).
"""

import argparse
import csv
import math
import re
import subprocess
import sys
import unicodedata
import zlib
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "docs/art/voices.md"
OUT = ROOT / "assets/audio/voice"

#: Each nation made: the heading of its table in the script, and the model's language.
NATIONS = {
    "ottoman": ("Ottomans", "tr"),
    "byzantine": ("Byzantium", "el"),
    "england": ("England", "en"),
}
#: The roles that do not fight: their fourth line is a second `sent`.
PEACEFUL = {"villager", "priest", "driver"}

#: The neutral sentence each language's speakers are made from (some nine seconds).
NEUTRAL = {
    "tr": "Köyün kenarında eski bir değirmen vardı. Her sabah erkenden kalkar, atlarımızı suya "
    "götürür, sonra tarlaya giderdik.",
    "el": "Στην άκρη του χωριού υπήρχε ένας παλιός μύλος. Κάθε πρωί σηκωνόμασταν νωρίς, "
    "πηγαίναμε τα άλογα στο νερό και ύστερα στα χωράφια.",
    "en": "At the edge of the village there was an old mill. Every morning we rose early, took "
    "the horses down to the water, and then went out to the fields.",
}

#: Each role's speaker: the pitch it speaks at (Hz, its median) and the size of its throat (its
#: formants times this: under 1 a bigger, darker man).
SPEAKERS = {
    "villager": (118.0, 0.94),
    "soldier": (100.0, 0.88),
    "archer": (132.0, 0.98),
    "rider": (112.0, 0.91),
    "gunner": (92.0, 0.86),
    "priest": (108.0, 0.95),
    "sailor": (98.0, 0.89),
    "driver": (122.0, 0.92),
}
#: How a line is said, by its kind: the model's exaggeration and its CFG weight (lower is freer,
#: as the model's authors advise with a high exaggeration).
DELIVERY = {"picked": (0.5, 0.5), "sent": (0.6, 0.45), "fight": (0.9, 0.3)}

#: The Middle English as the English model should say it, where it would read the spelling as no
#: one would understand it: near today's sound, the old words kept (the script keeps the spelling).
SAY_ENGLISH = {
    "What wole ye, sire?": "What wol ye, sire?",
    "I am al redy.": "I am all reddy.",
    "Al redy, maister.": "All ready, maister.",
    "To werke, than.": "To werk, than.",
    "At youre heste.": "At your hest.",
    "Forth we goon.": "Forth we gawn.",
    "Looseth youre arwes!": "Looseth your arrows!",
    "My hors is redy.": "My horse is reddy.",
    "Ryde we!": "Ride we!",
    "The engyn is redy.": "The engine is reddy.",
    "Stoon and fyr.": "Stone and fire.",
    "Smyteth doun the walles!": "Smiteth down the walls!",
    "Hale up the seyl!": "Hale up the sail!",
    "Ley us to hire syde!": "Lay us to her side!",
    "We goon softely.": "We gawn softly.",
}

#: Takes said of each line; more, up to `MOST_TAKES`, while none is heard within `CLOSE`.
TAKES = 5
MOST_TAKES = 15
CLOSE = 0.2
LONGEST = 2.0
RATE = 44100
LUFS = -18.0


def lines(nation: str) -> list[tuple[str, str, str]]:
    """The nation's lines from the script: (role, file stem, words)."""
    heading, _ = NATIONS[nation]
    text = SCRIPT.read_text(encoding="utf-8")
    section = re.search(rf"^### {heading} — .*?\n(.*?)(?=^### |\Z)", text, re.S | re.M)
    if not section:
        sys.exit(f"{nation}: no table headed '{heading}' in {SCRIPT}")
    out = []
    for row in section.group(1).splitlines():
        cells = [c.strip() for c in row.strip().strip("|").split("|")]
        if len(cells) != 5 or cells[0] in ("role", "") or set(cells[0]) <= set("-"):
            continue
        role, said = cells[0], cells[1:]
        last = "sent_2" if role in PEACEFUL else "fight_1"
        for stem, words in zip(("picked_1", "picked_2", "sent_1", last), said):
            out.append((role, f"{role}_{stem}", words))
    if len(out) != 32:
        sys.exit(f"{nation}: {len(out)} lines in the script, not 32")
    return out


def monotonic(text: str) -> str:
    """Polytonic Greek as today's single accent, which the model reads: breathings and the iota
    under a vowel dropped, the grave and the circumflex made the acute."""
    out = []
    for ch in unicodedata.normalize("NFD", text):
        if ch in "̓̔ͅ":
            continue
        out.append("́" if ch in "̀͂" else ch)
    return unicodedata.normalize("NFC", "".join(out))


#: Greek lines the model says otherwise than the script: a word too short to be said alone.
SAY_GREEK = {"Πῦρ!": "Πυρ! Πυρ!"}


def spoken(lang: str, words: str) -> str:
    if lang == "el":
        return SAY_GREEK.get(words, monotonic(words))
    if lang == "en":
        return SAY_ENGLISH.get(words, words)
    return words


def plain(lang: str, text: str) -> str:
    """Text to compare by: lower case, no accents or punctuation, single spaces."""
    text = unicodedata.normalize("NFD", text.lower())
    text = "".join(c for c in text if not unicodedata.combining(c))
    text = re.sub(r"[^\w\s]", " ", text)
    return " ".join(text.split())


def distance(a: str, b: str) -> float:
    """Letters wrong, as a share of what should have been heard (Levenshtein over `a`)."""
    if not a:
        return 1.0 if b else 0.0
    row = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        last, row[0] = row[0], i
        for j, cb in enumerate(b, 1):
            last, row[j] = row[j], min(row[j] + 1, row[j - 1] + 1, last + (ca != cb))
    return row[-1] / len(a)


def median_pitch(audio: np.ndarray, sr: int) -> float:
    import librosa

    f0, _, _ = librosa.pyin(audio, fmin=60, fmax=400, sr=sr)
    f0 = f0[~np.isnan(f0)]
    return float(np.median(f0)) if len(f0) else 150.0


def make_speaker(base: Path, base_pitch: float, pitch: float, throat: float, out: Path) -> None:
    """The base voice made another man: its formants and pitch moved by `throat` (resampled),
    then its length put back and its pitch moved on to `pitch` with the formants kept."""
    import soundfile as sf

    audio, sr = sf.read(base)
    moved = out.with_suffix(".throat.wav")
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-i", str(base), "-af",
         f"asetrate={sr * throat:.0f},aresample={sr}", str(moved)],
        check=True,
    )
    semitones = 12.0 * math.log2(pitch / (base_pitch * throat))
    subprocess.run(
        ["rubberband", "-q", "-3", "-F", "-t", f"{throat:.4f}", "-p", f"{semitones:.3f}",
         str(moved), str(out)],
        check=True,
    )
    moved.unlink()


def cut(audio: np.ndarray, sr: int) -> np.ndarray:
    """The take's sound, its silences cut off but a breath kept at each end."""
    import librosa

    _, (start, end) = librosa.effects.trim(audio, top_db=38)
    pad = int(0.04 * sr)
    return audio[max(0, start - pad): min(len(audio), end + pad)]


def finish(audio: np.ndarray, sr: int, out: Path) -> None:
    """Made as the game wants it: −18 LUFS, peaks under −1 dBFS, faded at its ends, mono
    44.1 kHz Vorbis q4."""
    import pyloudnorm
    import soundfile as sf

    meter = pyloudnorm.Meter(sr, block_size=min(0.4, len(audio) / sr * 0.9))
    loud = meter.integrated_loudness(audio)
    if math.isfinite(loud):
        audio = audio * 10 ** ((LUFS - loud) / 20)
    peak = np.max(np.abs(audio))
    if peak > 10 ** (-1 / 20):
        audio = audio * (10 ** (-1 / 20) / peak)
    fade = int(0.01 * sr)
    audio[:fade] *= np.linspace(0, 1, fade)
    audio[-fade:] *= np.linspace(1, 0, fade)
    out.parent.mkdir(parents=True, exist_ok=True)
    wav = out.with_suffix(".wav")
    sf.write(wav, audio.astype(np.float32), sr)
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-i", str(wav), "-ac", "1", "-ar", str(RATE),
         "-c:a", "libvorbis", "-q:a", "4", "-map_metadata", "-1", str(out)],
        check=True,
    )
    wav.unlink()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("nations", nargs="*", help="nations to make (all three without)")
    parser.add_argument("--work", type=Path, default=ROOT / "target/voices",
                        help="where the speakers, the takes and the report go")
    parser.add_argument("--only", nargs="+", metavar="LINE",
                        help="only these lines (villager_picked_1, …), made again")
    parser.add_argument("--takes-from", type=int, default=0, metavar="N",
                        help="number the takes from N: other takes than the last run's")
    args = parser.parse_args()
    unknown = [n for n in args.nations if n not in NATIONS]
    if unknown:
        sys.exit(f"no voices made for: {', '.join(unknown)} (made: {', '.join(NATIONS)})")

    import librosa
    import soundfile as sf
    import torch
    from chatterbox.mtl_tts import ChatterboxMultilingualTTS
    from transformers import pipeline

    tts = ChatterboxMultilingualTTS.from_pretrained(device="cuda")
    hear = pipeline("automatic-speech-recognition", model="openai/whisper-large-v3-turbo",
                    torch_dtype=torch.float16, device="cuda")
    work = args.work
    work.mkdir(parents=True, exist_ok=True)
    report = open(work / "report.tsv", "a", newline="", encoding="utf-8")
    log = csv.writer(report, delimiter="\t")

    def heard(audio: np.ndarray, lang: str) -> str:
        audio16 = librosa.resample(audio, orig_sr=tts.sr, target_sr=16000)
        result = hear({"raw": audio16, "sampling_rate": 16000},
                      generate_kwargs={"language": lang, "task": "transcribe"})
        return result["text"].strip()

    for nation in args.nations or NATIONS:
        _, lang = NATIONS[nation]
        # The speakers of this language.
        voices = work / "speakers" / lang
        voices.mkdir(parents=True, exist_ok=True)
        base = voices / "base.wav"
        if not base.exists():
            torch.manual_seed(1)
            wav = tts.generate(NEUTRAL[lang], language_id=lang).squeeze(0).cpu().numpy()
            sf.write(base, wav, tts.sr)
        base_audio, _ = sf.read(base)
        base_pitch = median_pitch(base_audio, tts.sr)
        for role, (pitch, throat) in SPEAKERS.items():
            if not (voices / f"{role}.wav").exists():
                make_speaker(base, base_pitch, pitch, throat, voices / f"{role}.wav")

        for role, stem, words in lines(nation):
            if args.only and stem not in args.only:
                continue
            say = spoken(lang, words)
            kind = stem.split("_")[1]
            exaggeration, cfg = DELIVERY[kind]
            best = None
            take = 0
            while take < TAKES or (best[1] > CLOSE and take < MOST_TAKES):
                seed = f"{nation}/{stem}/{take + args.takes_from}"
                torch.manual_seed(zlib.crc32(seed.encode()))
                wav = tts.generate(say, language_id=lang,
                                   audio_prompt_path=str(voices / f"{role}.wav"),
                                   exaggeration=exaggeration, cfg_weight=cfg, temperature=0.8)
                audio = cut(wav.squeeze(0).cpu().numpy().astype(np.float64), tts.sr)
                length = len(audio) / tts.sr
                got = heard(audio.astype(np.float32), lang)
                wrong = distance(plain(lang, say), plain(lang, got))
                # Too long is worse than any misheard word: the game wants it under two seconds.
                score = wrong + (10.0 if length > LONGEST else 0.0)
                if best is None or score < best[0]:
                    best = (score, wrong, length, got, audio)
                take += 1
            score, wrong, length, got, audio = best
            if length > LONGEST:
                # Said a little quicker, with its pitch kept.
                audio = librosa.effects.time_stretch(audio, rate=length / (LONGEST - 0.05))
                length = len(audio) / tts.sr
            finish(audio, tts.sr, OUT / nation / f"{stem}_1.ogg")
            log.writerow([nation, stem, words, say, got, f"{wrong:.2f}", f"{length:.2f}"])
            report.flush()
            print(f"{nation}/{stem}: {words!r} heard {got!r} ({wrong:.2f} wrong, {length:.2f} s)",
                  flush=True)
    report.close()


if __name__ == "__main__":
    main()
