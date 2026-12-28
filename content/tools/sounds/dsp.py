"""Small audio helpers for the sound library. 48 kHz float arrays shaped
(samples, 2), numpy only, ffmpeg for reading and writing files."""
import subprocess, wave
import numpy as np

RATE = 48000


def load(path, start=0.0, seconds=None):
    cut = (["-ss", str(start)] if start else []) + (["-t", str(seconds)] if seconds else [])
    raw = subprocess.run(["ffmpeg", "-v", "error", *cut, "-i", str(path), "-ac", "2", "-ar", str(RATE), "-f", "f32le", "-"], check=True, capture_output=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, 2).astype(np.float64)


def save_wav(path, x, rate=RATE):
    """16 bit; mono when both sides are the same. Always a plain 44 byte header."""
    mono = np.allclose(x[:, 0], x[:, 1], atol=1e-6)
    ints = np.round(np.clip(x[:, :1] if mono else x, -1, 1) * 32767).astype("<i2")
    with wave.open(str(path), "wb") as f:
        f.setnchannels(ints.shape[1]); f.setsampwidth(2); f.setframerate(rate); f.writeframes(ints.tobytes())


def save_ogg(path, x, quality=3):
    """Vorbis keeps the exact number of samples, so loops stay seamless."""
    raw = np.clip(x, -1, 1).astype("<f4").tobytes()
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", "-", "-map_metadata", "-1", "-fflags", "+bitexact",
                    *(["-ac", "1"] if np.allclose(x[:, 0], x[:, 1], atol=1e-4) else []), "-c:a", "libvorbis", "-q:a", str(quality), str(path)], input=raw, check=True)


def db(v): return 20 * np.log10(np.maximum(v, 1e-9))
def gain(d): return 10 ** (d / 20)
def mono(x): return x.mean(axis=1)


def shape(x, curve):
    """Filters by a curve: function of frequency in Hz -> gain."""
    n = len(x) + RATE // 10
    f = np.fft.rfftfreq(n, 1 / RATE)
    return np.fft.irfft(np.fft.rfft(x, n, axis=0) * curve(f)[:, None], n, axis=0)[:len(x)]


def high_pass(x, hz, order=4): return shape(x, lambda f: 1 / np.sqrt(1 + (hz / np.maximum(f, 1e-3)) ** (2 * order)))
def low_pass(x, hz, order=2): return shape(x, lambda f: 1 / np.sqrt(1 + (f / hz) ** (2 * order)))


def _k_weight(f):
    """ITU-R BS.1770: a shelf for the head, then a high-pass."""
    z = np.exp(-2j * np.pi * f / RATE)
    a = (1.53512485958697 - 2.69169618940638 * z + 1.19839281085285 * z**2) / (1 - 1.69065929318241 * z + 0.73248077421585 * z**2)
    b = (1 - 2 * z + z**2) / (1 - 1.99004745483398 * z + 0.99007225036621 * z**2)
    return np.abs(a * b)


def _blocks(x, seconds):
    y = shape(x, _k_weight) ** 2
    size = min(len(y), int(seconds * RATE)); step = max(1, size // 4)
    sums = np.concatenate([[0], np.cumsum(y.sum(axis=1))])
    starts = np.arange(0, len(y) - size + 1, step)
    return (sums[starts + size] - sums[starts]) / size


def loudness(x):
    """LUFS as in BS.1770, with its two gates. Short sounds count as one block."""
    p = _blocks(x, 0.4); lufs = lambda v: -0.691 + 10 * np.log10(np.maximum(v, 1e-12))
    p = p[lufs(p) > -70]
    if not len(p): return -99.0
    p = p[lufs(p) > lufs(p.mean()) - 10]
    return float(lufs(p.mean()))


def loudest(x):
    """The loudest 0.1 seconds, for effects: what makes someone jump."""
    return float(-0.691 + 10 * np.log10(max(_blocks(x, 0.1).max(), 1e-12)))


def fade(x, start=0.002, end=0.01):
    x = x.copy(); a, b = int(start * RATE), min(int(end * RATE), len(x))
    if a: x[:a] *= (0.5 - 0.5 * np.cos(np.linspace(0, np.pi, a)))[:, None]
    if b: x[-b:] *= (0.5 + 0.5 * np.cos(np.linspace(0, np.pi, b)))[:, None]
    return x


def speed(x, rate):
    """Like a tape: higher rate, shorter and higher. Band limited."""
    if rate == 1: return x
    if rate > 1: x = low_pass(x, RATE / 2 / rate * 0.95, 8)
    at = np.arange(0, len(x) - 1, rate); i = at.astype(int); t = (at - i)[:, None]
    p = np.pad(x, ((1, 3), (0, 0)))
    a, b, c, d = p[i], p[i + 1], p[i + 2], p[i + 3]
    return b + 0.5 * t * (c - a + t * (2 * a - 5 * b + 4 * c - d + t * (3 * (b - c) + d - a)))


def envelope(x, step=0.005):
    n = int(step * RATE); m = high_pass(x, 70); m = m[:len(m) // n * n]
    return db(np.sqrt((m.reshape(-1, n, 2) ** 2).mean(axis=(1, 2))))


def attack(x):
    """The first sample that is nearly as loud as it gets (10 dB below)."""
    n = RATE // 1000; m = np.abs(x).max(axis=1); m = m[:len(m) // n * n].reshape(-1, n).max(axis=1)
    return int(np.argmax(m > m.max() * gain(-10))) * n if len(m) else 0


def events(x, gap=0.08, depth=34):
    """Separate sounds in a recording: (start, end, peak dB, dB over the noise)."""
    e = envelope(x)
    if len(e) < 4: return []
    floor = np.percentile(e, 12); level = max(floor + 9, e.max() - depth); out = []; start = last = None
    for i, v in enumerate(e):
        if v > level:
            if start is None: start = i
            last = i
        elif start is not None and (i - last) * 0.005 > gap:
            out.append((start, last)); start = None
    if start is not None: out.append((start, last))
    return [(a * 0.005, (b + 1) * 0.005, float(e[a:b + 1].max()), float(e[a:b + 1].max() - floor)) for a, b in out if e[a:b + 1].max() > level + 3]


def spectrum(x):
    n = 4096; m = mono(x); m = np.pad(m, (0, max(0, n - len(m)))); w = np.hanning(n)
    frames = np.lib.stride_tricks.sliding_window_view(m, n)[::n // 2]
    return np.fft.rfftfreq(n, 1 / RATE), (np.abs(np.fft.rfft(frames * w, axis=1)) ** 2).mean(axis=0)


def centre(x):
    f, p = spectrum(x); return float((f * p).sum() / max(p.sum(), 1e-20))


def pitch(x):
    """The strongest tone between 150 Hz and 5 kHz, in Hz."""
    m = mono(x)[:RATE // 2]; n = 1 << 17; p = np.abs(np.fft.rfft(m * np.hanning(len(m)), n)); f = np.fft.rfftfreq(n, 1 / RATE)
    return float(f[np.argmax(p * ((f > 150) & (f < 5000)))])


def balance(x):
    """How the energy is split over low, middle and high (250 Hz, 4 kHz), in %."""
    f, p = spectrum(x); t = max(p.sum(), 1e-20)
    return [round(100 * float(p[(f >= a) & (f < b)].sum() / t)) for a, b in ((0, 250), (250, 4000), (4000, 24001))]


def features(x, hop=2048, bands=36):
    """Log band energies over time: what a loop should match at its ends."""
    n = 8192; m = mono(x); w = np.hanning(n); f = np.fft.rfftfreq(n, 1 / RATE)
    edges = np.geomspace(60, 10000, bands + 1); which = np.digitize(f, edges)
    out = []
    for i in range(0, len(m) - n, hop):
        p = np.abs(np.fft.rfft(m[i:i + n] * w)) ** 2
        out.append(np.bincount(which, p, bands + 2)[1:bands + 1])
    return np.log(np.array(out) + 1e-7)


def loop(x, shortest, longest, blend):
    """Finds a stretch whose end sounds like its start and joins the two, so it
    can repeat for ever. Returns the loop and how alike the ends were (0..1)."""
    hop = 2048; f = features(x, hop); f = f - f.mean(axis=0); span = max(8, int(blend * RATE / hop)); best = (-2, 0, 0)
    limit = len(f) - span
    for a in range(0, max(1, min(limit - int(shortest * RATE / hop), int(len(f) * 0.6))), 3):
        for b in range(a + int(shortest * RATE / hop), min(limit, a + int(longest * RATE / hop))):
            u, v = f[a:a + span], f[b:b + span]
            s = float((u * v).sum() / np.sqrt((u * u).sum() * (v * v).sum() + 1e-9) - 0.15 * np.abs(u - v).mean())
            if s > best[0]: best = (s, a, b)
    score, a, b = best[0], best[1] * hop, best[2] * hop
    # Line the waves up to the sample.
    n = min(int(blend * RATE), len(x) - b - hop); probe = mono(x[a + hop:a + hop + n // 2]); around = mono(x[b:b + hop * 2 + n // 2])
    size = len(around) + len(probe); c = np.fft.irfft(np.fft.rfft(around, size) * np.conj(np.fft.rfft(probe, size)), size)[:hop * 2]
    energy = np.sqrt(np.convolve(around**2, np.ones(len(probe)), "valid")[:hop * 2] + 1e-9)[:len(c)]
    shift = int(np.argmax(c[:len(energy)] / energy)); alike = float(c[shift] / energy[shift] / np.sqrt((probe**2).sum() + 1e-9))
    a, b = a + hop, b + shift
    out = x[a:b].copy(); n = min(n, len(x) - b, len(out) // 3); t = np.linspace(0, 1, n)[:, None]
    # Alike waves add up as they are; unlike ones need more of each in the middle.
    k = 1 - 0.5 * np.clip(alike, 0, 1); fade_in, fade_out = t**k, (1 - t) ** k
    out[:n] = x[a:a + n] * fade_in + x[b:b + n] * fade_out
    return out, max(0.0, round(score, 2))


def click_at_join(x):
    """The jump from the last sample to the first, against jumps nearby (1 = normal)."""
    m = mono(x); near = np.abs(np.diff(np.concatenate([m[-2400:], m[:2400]]))); jump = abs(m[0] - m[-1])
    return float(jump / max(np.percentile(near, 99.5), 1e-6))
