"""Sounds that are honest synthesis: an old game console, and tuned bars for
toys and chimes. Everything is made from numbers, so it is ours."""
import numpy as np
from dsp import RATE, fade, gain, low_pass

NOTES = {n: i for i, n in enumerate(["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"])}


def hz(note): return 440 * 2 ** ((NOTES[note[:-1]] + 12 * int(note[-1]) - 57) / 12)
def stereo(m): return np.stack([m, m], 1)


def pulse(f, duty):
    """A square wave without the harsh aliasing; `f` may change over time."""
    phase = np.cumsum(f) / RATE; f0 = max(float(np.mean(f)), 20); out = np.zeros(len(f))
    for k in range(1, min(40, int(16000 / f0)) + 1): out += 2 / (k * np.pi) * np.sin(np.pi * k * duty) * np.cos(2 * np.pi * k * phase)
    return out


def triangle(f):
    phase = np.cumsum(f) / RATE
    # Sixteen steps, as the old chips had.
    return np.round((2 * np.abs(2 * (phase % 1) - 1) - 1) * 7.5) / 7.5


def chip(notes, step=0.06, duty=0.25, voice="pulse", hold=0.0, slide=0.0, decay=8.0):
    """Notes after each other, like one channel of a console."""
    parts = []
    for i, note in enumerate(notes):
        long = step + (hold if i == len(notes) - 1 else 0); t = np.arange(int(long * RATE)) / RATE
        f = np.full(len(t), hz(note)) * 2 ** (slide * t / max(long, 1e-3) / 12); wave = pulse(f, duty) if voice == "pulse" else triangle(f)
        # Volume in fifteen steps, softened a little so it does not tick.
        level = np.round(np.exp(-decay * t) * 15) / 15; level = np.convolve(np.pad(level, 48, "edge"), np.ones(97) / 97, "valid")
        parts.append(fade(stereo(wave * level), 0.002, 0.004))
    return low_pass(np.concatenate(parts), 9000)


def bar(note, seconds=0.9, bright=0.5, soft=0.004, partials=((1, 1), (3.98, 0.35), (9.6, 0.12)), wobble=0.0):
    """A struck bar: wood, metal or toy, by its partials."""
    t = np.arange(int(seconds * RATE)) / RATE; f = hz(note); out = np.zeros(len(t))
    for ratio, level in partials:
        if f * ratio > 15000: continue
        out += level * (bright if ratio > 1 else 1) * np.sin(2 * np.pi * f * ratio * t) * np.exp(-t * (4.5 / seconds) * ratio**0.55)
    out *= 1 + wobble * np.sin(2 * np.pi * 5 * t)
    return fade(stereo(out), soft, seconds * 0.3)


MUSIC_BOX = ((1, 1), (2.0, 0.18), (3.01, 0.3), (6.27, 0.12))
KALIMBA = ((1, 1), (2.76, 0.10), (5.4, 0.22), (6.1, 0.08))


def place(parts):
    """[(seconds, dB, sound)] into one."""
    long = max(int(at * RATE) + len(x) for at, _, x in parts); out = np.zeros((long, 2))
    for at, level, x in parts: i = int(at * RATE); out[i:i + len(x)] += x * gain(level)
    return out


def melody(notes, step, make, level=0): return place([(i * step, level, make(n)) for i, n in enumerate(notes) if n])


toy = lambda n: bar(n, 0.8, 0.8, 0.002, MUSIC_BOX)
thumb = lambda n: bar(n, 0.9, 0.7, 0.003, KALIMBA)

def soft(note):
    """A felt-covered hammer on a string: round, no edge."""
    x = bar(note, 0.95, 0.5, 0.009, ((1, 1), (2.0, 0.4), (3.0, 0.1))); return low_pass(x + 0.35 * bar(note, 0.95, 0.4, 0.012, ((1.004, 1), (0.5, 0.35))), 2600)


# Instruments for the sound packs and for `=name:note` in the recipe.
VOICES = {"bell": lambda n: bar(n, 1.5, 0.8, 0.001, ((1, 1), (2.0, 0.45), (2.41, 0.3), (3.0, 0.25), (4.5, 0.18), (5.33, 0.12)), 0.05), "soft": soft, "wood": lambda n: bar(n, 0.4, 0.9, 0.0008, ((1, 1), (3.93, 0.4), (9.2, 0.15))), "chip": lambda n: chip([n], 0.05, 0.25, hold=0.12, decay=9),
          "toy": toy, "thumb": thumb}

SOUNDS = {
    "8-bit/click-1": lambda: chip(["C6"], 0.035, 0.5, decay=30),
    "8-bit/click-2": lambda: chip(["D6"], 0.035, 0.5, decay=30),
    "8-bit/click-3": lambda: chip(["A5"], 0.035, 0.5, decay=30),
    "8-bit/hover": lambda: chip(["G6"], 0.022, 0.5, "triangle", decay=20),
    "8-bit/open": lambda: chip(["C5", "E5", "G5", "C6"], 0.045, 0.25, hold=0.08),
    "8-bit/close": lambda: chip(["C6", "G5", "E5", "C5"], 0.045, 0.25, hold=0.05),
    "8-bit/drop": lambda: chip(["E5"], 0.16, 0.5, "triangle", slide=-14, decay=12),
    "8-bit/notify": lambda: chip(["E5", "B5", "E6"], 0.085, 0.25, hold=0.3, decay=6),
    "8-bit/error": lambda: chip(["D#4", "D4"], 0.13, 0.5, hold=0.1, decay=5),
    "8-bit/coin": lambda: chip(["B5", "E6"], 0.07, 0.5, hold=0.35, decay=6),
    "8-bit/jump": lambda: chip(["G4"], 0.17, 0.25, slide=16, decay=6),
    "8-bit/power-up": lambda: chip(["G4", "B4", "D5", "G5", "B5", "D6", "G6"], 0.05, 0.25, hold=0.2),
    "toy/click-1": lambda: bar("C6", 0.18, 0.7, 0.001, MUSIC_BOX),
    "toy/click-2": lambda: bar("E6", 0.18, 0.7, 0.001, MUSIC_BOX),
    "toy/click-3": lambda: bar("G5", 0.18, 0.7, 0.001, MUSIC_BOX),
    "toy/hover": lambda: bar("C7", 0.1, 0.3, 0.002, MUSIC_BOX),
    "toy/open": lambda: melody(["C5", "E5", "G5"], 0.07, toy),
    "toy/close": lambda: melody(["G5", "E5", "C5"], 0.07, toy),
    "thumb-piano/click-1": lambda: bar("A4", 0.3, 0.6, 0.002, KALIMBA),
    "thumb-piano/click-2": lambda: bar("C5", 0.3, 0.6, 0.002, KALIMBA),
    "thumb-piano/click-3": lambda: bar("E5", 0.3, 0.6, 0.002, KALIMBA),
    "thumb-piano/hover": lambda: bar("A5", 0.14, 0.3, 0.004, KALIMBA),
    "thumb-piano/open": lambda: melody(["A4", "C5", "E5"], 0.09, thumb),
    "thumb-piano/close": lambda: melody(["E5", "C5", "A4"], 0.09, thumb),
    "felt/notify": lambda: melody(["E5", "A5"], 0.12, soft),
    "felt/error": lambda: melody(["D4", "A#3"], 0.16, soft),
    "chime/hour": lambda: melody(["E5", "C5", "D5", "G4"], 0.42, lambda n: bar(n, 2.2, 0.5, 0.004, ((1, 1), (2.0, 0.35), (3.0, 0.2), (4.2, 0.12), (5.4, 0.06)), 0.04)),
    "chime/strike": lambda: bar("C4", 3.0, 0.6, 0.004, ((0.5, 0.25), (1, 1), (1.19, 0.4), (1.5, 0.3), (2.0, 0.5), (2.74, 0.2), (3.76, 0.1)), 0.04),
}
