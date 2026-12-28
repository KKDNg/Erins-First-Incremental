"""Makes the game's sound effects (app/public/sounds/*.wav) from scratch: short, soft, chip-like tones. Needs numpy.

    python3 tools/make_sounds.py
"""
import wave
from pathlib import Path
import numpy as np

RATE = 32000
OUT = Path(__file__).resolve().parent.parent / "app" / "public" / "sounds"
A4 = 440.0
note = lambda semitones: A4 * 2 ** (semitones / 12)  # from A4


def tone(freq, seconds, shape="tri", attack=0.005, decay=6.0, glide=0.0, vibrato=0.0):
    t = np.arange(int(RATE * seconds)) / RATE
    f = freq * (1 + glide * t / seconds) * (1 + vibrato * np.sin(2 * np.pi * 6 * t))
    phase = np.cumsum(f) / RATE
    x = phase % 1
    wave_ = {"tri": 4 * np.abs(x - 0.5) - 1, "sine": np.sin(2 * np.pi * phase),
             "pulse": sum(np.sin(2 * np.pi * phase * k) / k for k in (1, 3, 5)) * 0.8}[shape]
    env = np.minimum(1, t / attack) * np.exp(-decay * t / seconds) * np.minimum(1, (seconds - t) / 0.01)
    return wave_ * env


def mix(parts, seconds):
    """parts: (start, samples, loudness)"""
    out = np.zeros(int(RATE * seconds))
    for start, x, loud in parts:
        i = int(start * RATE)
        x = x[: len(out) - i]
        out[i: i + len(x)] += x * loud
    return out


def melody(notes, step, length, shape="tri", loud=0.5, seconds=None):
    parts = [(i * step, tone(note(n), length, shape), loud) for i, n in enumerate(notes) if n is not None]
    return mix(parts, seconds or len(notes) * step + length)


def noise(seconds, decay=8.0, smooth=6):
    rng = np.random.default_rng(7)
    x = np.convolve(rng.uniform(-1, 1, int(RATE * seconds)), np.ones(smooth) / smooth, "same")
    return x * np.exp(-decay * np.arange(len(x)) / len(x))


SOUNDS = {
    "click": mix([(0, tone(note(12), 0.05, "tri", decay=5), 0.35)], 0.06),
    "learn": melody([7, 12, 19], 0.06, 0.18, "tri", 0.4),
    "join": melody([3, 7, 10, 15], 0.09, 0.3, "pulse", 0.32),
    "evolve": mix([(i * 0.07, tone(note(n), 0.5, "sine", decay=4), 0.3) for i, n in enumerate([-2, 2, 5, 9, 10, 14, 17, 22])], 1.1),
    "badge": mix([(s, tone(note(n), d, "pulse", decay=3), 0.26) for s, n, d in
                  [(0, 3, 0.16), (0.14, 3, 0.16), (0.28, 3, 0.16), (0.42, 10, 0.9), (0.42, 7, 0.9), (0.42, 15, 0.9)]], 1.4),
    "shiny": mix([(i * 0.055, tone(note(n), 0.45, "sine", decay=5), 0.26) for i, n in enumerate([27, 31, 34, 39, 34, 39, 43])], 0.95),
    "gift": mix([(0, noise(0.12), 0.25), (0.05, tone(note(10), 0.2, "tri"), 0.4), (0.14, tone(note(17), 0.35, "tri"), 0.4)], 0.55),
    "points": melody([14, 21], 0.08, 0.35, "sine", 0.42),
    "battle": mix([(i * 0.08, tone(note(n), 0.2, "pulse", decay=4), 0.24) for i, n in enumerate([-9, -2, -9, -2, 3])]
                  + [(0.42, tone(note(6), 0.45, "pulse", decay=4, vibrato=0.01), 0.24)], 0.95),
    "fail": mix([(0, tone(note(-2), 0.22, "tri", glide=-0.06), 0.4), (0.2, tone(note(-9), 0.45, "tri", glide=-0.12), 0.4)], 0.7),
    "skill": mix([(0, tone(note(0), 0.35, "tri", decay=3, glide=1.0), 0.32), (0.02, noise(0.3, 5, 14), 0.2)], 0.4),
}

if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for name, x in SOUNDS.items():
        x = np.clip(x, -0.98, 0.98)
        with wave.open(str(OUT / f"{name}.wav"), "wb") as w:
            w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE)
            w.writeframes((x * 32767).astype("<i2").tobytes())
        print(f"{name:8} {len(x) / RATE:.2f}s  loudest {np.abs(x).max():.2f}")
