"""Draws every downloaded recording, with the separate sounds found in it, to
choose from without listening.   python look.py <folder> <out>"""
import json, pathlib, sys
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from PIL import Image, ImageDraw
import dsp

WIDE, HIGH, SHOWN = 1500, 96, 45


def row(path):
    # Four minutes are enough to know a piece, and all that fits in memory.
    x = dsp.load(path, seconds=240); seconds = len(x) / dsp.RATE; long = seconds > 120
    line = f"{path.parent.name}/{path.stem} | {seconds:.1f}s | {dsp.loudness(x):.0f} LUFS | centre {dsp.centre(x):.0f} | low/mid/high {dsp.balance(x)}"
    if long:
        e = dsp.envelope(x, 0.5); rises = np.maximum(0, np.diff(dsp.envelope(x[:120 * dsp.RATE], 0.02)))
        line += f" | level {np.percentile(e, 10):.0f}..{np.percentile(e, 95):.0f} | sudden rises/s {(rises > 6).sum() / 120:.1f}"
        found = []
    else:
        found = dsp.events(x)
        line += "\n   " + "  ".join(f"{i}:{a:.2f}+{b - a:.2f}/{p:.0f}/{s:.0f}/{dsp.centre(x[int(a * dsp.RATE):int(b * dsp.RATE)]) / 1000:.1f}k" for i, (a, b, p, s) in enumerate(found[:40]))
    m = dsp.mono(x); shown = seconds if long else min(seconds, SHOWN); m = m[:int(shown * dsp.RATE)]
    n = 2048; at = np.linspace(0, max(0, len(m) - n), WIDE).astype(int); m = np.pad(m, (0, n))
    p = np.abs(np.fft.rfft(np.stack([m[i:i + n] for i in at]) * np.hanning(n), axis=1)) ** 2
    f = np.fft.rfftfreq(n, 1 / dsp.RATE); edges = np.geomspace(80, 16000, HIGH + 1); picture = np.empty((HIGH, WIDE))
    for i in range(HIGH):
        k = max(np.searchsorted(f, edges[i]), 1); picture[HIGH - 1 - i] = p[:, k:max(k + 1, np.searchsorted(f, edges[i + 1]))].mean(axis=1)
    d = 10 * np.log10(picture + 1e-12); d = np.clip((d - d.max() + 70) / 70, 0, 1)
    im = Image.fromarray((np.stack([d, d**1.6, 0.25 + 0.5 * d - 0.6 * d**2], -1).clip(0, 1) * 255).astype("uint8"))
    out = Image.new("RGB", (WIDE, HIGH + 14)); out.paste(im, (0, 14)); g = ImageDraw.Draw(out)
    g.text((2, 1), line.split("\n")[0], fill="white")
    for i, (a, b, *_) in enumerate(found):
        if a < shown: left = a / shown * WIDE; g.line([(left, 14), (b / shown * WIDE, 14)], fill=(0, 255, 120), width=2); g.text((left + 1, 16), str(i), fill=(0, 255, 120))
    return line, out


def main(folder, out):
    folder, out = pathlib.Path(folder), pathlib.Path(out); out.mkdir(parents=True, exist_ok=True)
    # Finished sounds can be drawn too; they are named after their folder.
    files = sorted(p for p in folder.rglob("*") if p.suffix in (".wav", ".mp3", ".flac", ".ogg"))
    with ProcessPoolExecutor() as pool: rows = list(pool.map(row, files))
    (out / "look.txt").write_text("\n".join(line for line, _ in rows))
    for i in range(0, len(rows), 11):
        part = [r for _, r in rows[i:i + 11]]; sheet = Image.new("RGB", (WIDE, len(part) * (HIGH + 18)))
        for j, r in enumerate(part): sheet.paste(r, (0, j * (HIGH + 18)))
        sheet.save(out / f"sheet-{i // 11:02}.png")


if __name__ == "__main__": main(*sys.argv[1:3])
