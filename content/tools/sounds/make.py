"""Makes the sound library from recipe.json and the downloaded recordings:
cuts, cleans, joins loops, evens out loudness, compresses, and then measures
the finished files, because nobody here can listen.
  python make.py <recordings> <out>

A sound is a mix of layers, written as  name[#event[@note] | from-to] [x speed] [+seconds] [±dB]
for example  "bell-glass#2 x1.5 +0.08 -6dB". `#` counts the separate sounds
that look.py found in a recording; `@E5` retunes one to that note. `=bell:E6`
is a note from synth.py instead of a recording.

`effects` are short; `loops` and `music` repeat without a seam; a loop may also
be `scatter`ed sounds over a quiet bed. `packs` are the wav files Windows plays
for its own events, as little melodies on one instrument."""
import json, pathlib, re, sys
from concurrent.futures import ProcessPoolExecutor
from functools import lru_cache
import numpy as np
import dsp, synth

HERE = pathlib.Path(__file__).parent
RECIPE = json.loads((HERE / "recipe.json").read_text())
# How loud, by what a sound is for: loudest tenth of a second, in LUFS.
LEVELS = {"pop": -23, "boing": -22, "hover": -33, "click": -25, "open": -24, "close": -25, "drop": -24, "error": -22, "notify": -20}
LAYER = re.compile(r"^(?:=(?P<voice>\w+):(?P<tone>[A-G]#?\d)|(?P<name>[\w-]+))(?:#(?P<event>\d+)(?:@(?P<note>[A-G]#?\d))?| (?P<from>[\d.]+)-(?P<to>[\d.]+))?(?: x(?P<speed>[\d.]+))?(?: \+(?P<at>[\d.]+))?(?: (?P<db>[+-]?[\d.]+)dB)?$")


def find(folder, name): return next(p for p in pathlib.Path(folder).iterdir() if p.stem == name and p.suffix in (".wav", ".mp3", ".flac"))


@lru_cache(8)
def recording(folder, name): x = dsp.load(find(folder, name)); return x, dsp.events(x)


def clean(x, whole, most=14.0):
    """Turns down tape hiss: each band is lowered while it is no louder than the
    quietest parts of the whole recording."""
    n, hop = 2048, 512; w = np.hanning(n + 1)[:-1]
    frames = lambda m: np.lib.stride_tricks.sliding_window_view(np.pad(m, (n, n * 2)), n)[::hop]
    rest = np.abs(np.fft.rfft(frames(dsp.mono(whole)[:dsp.RATE * 60]) * w, axis=1)) ** 2; energy = rest.sum(axis=1)
    rest = rest[energy > energy.max() * 1e-9]; energy = energy[energy > energy.max() * 1e-9]
    noise = rest[energy <= np.percentile(energy, 10)].mean(axis=0); out = np.empty_like(x)
    for side in range(2):
        s = np.fft.rfft(frames(x[:, side]) * w, axis=1); g = np.sqrt(np.clip(1 - 2.5 * noise / (np.abs(s) ** 2 + 1e-12), dsp.gain(-most) ** 2, 1))
        g = np.stack([np.convolve(row, np.ones(5) / 5, "same") for row in g]); g[1:] = np.maximum(g[1:], g[:-1] * 0.7)
        y = np.fft.irfft(s * g, n, axis=1) * w; total = np.zeros(len(y) * hop + n); weight = np.zeros_like(total)
        for i, f in enumerate(y): total[i * hop:i * hop + n] += f; weight[i * hop:i * hop + n] += w * w
        out[:, side] = (total / np.maximum(weight, 1e-3))[n:n + len(x)]
    return out


def layer(folder, text, soft):
    m = LAYER.match(text.strip())
    if not m: raise SystemExit(f"cannot read the layer {text!r}")
    if m["voice"]: return float(m["at"] or 0), float(m["db"] or 0), dsp.speed(synth.VOICES[m["voice"]](m["tone"]), float(m["speed"] or 1)) * 0.2
    x, found = recording(folder, m["name"]); a, b = 0.0, len(x) / dsp.RATE
    if m["event"]:
        if int(m["event"]) >= len(found): raise SystemExit(f"{text}: only {len(found)} sounds in there")
        a, b = found[int(m["event"])][:2]; b += 0.05
        if int(m["event"]) + 1 < len(found): b = min(b, found[int(m["event"]) + 1][0])
    elif m["from"]: a, b = float(m["from"]), float(m["to"])
    part = x[max(0, int((a - 0.004) * dsp.RATE)):int(b * dsp.RATE)]
    rate = float(m["speed"] or 1) * (synth.hz(m["note"]) / dsp.pitch(part) if m["note"] else 1)
    part = dsp.speed(dsp.fade(clean(part, x), 0.003 if not soft else 0.03, min(0.05, (b - a) / 3) if not soft else 0.08), rate)
    return float(m["at"] or 0), float(m["db"] or 0), part


def level(x, target, peak):
    x = x * dsp.gain(target - dsp.loudest(x)) if peak else x
    top = np.abs(x).max(); return x * min(1, dsp.gain(-3) / top) if top else x


def effect(folder, name, how):
    if isinstance(how, str): how = {"mix": how}
    x = synth.SOUNDS[name]() if how.get("synth") else synth.place([layer(folder, t, how.get("soft")) for t in how["mix"].split("|")])
    x = dsp.high_pass(x, how.get("high", 60))
    if how.get("low"): x = dsp.low_pass(x, how["low"])
    role = name.split("/")[1].split("-")[0]
    # A click has to sound with the click: whatever rustles before it goes.
    if role in LEVELS: x = x[max(0, dsp.attack(x) - dsp.RATE // 330):]
    if how.get("longest"): x = x[:int(how["longest"] * dsp.RATE)]
    x = level(x, how.get("level", LEVELS.get(role, -21)), True)
    # What is too quiet to hear only makes the file bigger.
    loud = np.nonzero(np.abs(x).max(axis=1) > dsp.gain(-62))[0]; x = x[loud[0] if how.get("synth") is None and loud[0] > 480 else 0:loud[-1] + 1]
    # A little silence around it, or compression smears into the ends.
    return np.concatenate([np.zeros((dsp.RATE // 500, 2)), dsp.fade(x, 0.002, min(how.get("tail", 0.04), len(x) / dsp.RATE / 3)), np.zeros((dsp.RATE // 100, 2))]), None


def scattered(folder, how):
    """Sounds at chosen times over a bed. What runs past the end goes on at the
    start, so there is no seam to hide."""
    out = np.tile(looped(folder, how["bed"], -40)[0], (how.get("times", 1), 1)); out *= dsp.gain(how["bed_level"]) / np.sqrt((out**2).mean())
    for i, text in enumerate(how["scatter"].split("|")):
        at, level, part = layer(folder, text, True); part = part * dsp.gain(level) / max(np.sqrt((part**2).mean()), 1e-9) * 0.05
        # Not everything sits in the middle.
        side = 0.5 + 0.32 * np.sin(i * 2.4); part = part * np.array([np.cos(side * np.pi / 2), np.sin(side * np.pi / 2)]) * 1.41
        where = (int(at * dsp.RATE) + np.arange(len(part))) % len(out); np.add.at(out, where, part)
    return out


def looped(folder, how, target):
    if "scatter" in how: x, alike = scattered(folder, how), 1.0; return x * dsp.gain(how.get("level", target) - dsp.loudness(x)), alike
    a, b = how.get("part", [0, 240]); x = whole = dsp.load(find(folder, how["from"]), a, b - a)
    if how.get("clean"): x = clean(x, whole, how["clean"])
    x = dsp.high_pass(x, how.get("high", 35), 2)
    if how.get("low"): x = dsp.low_pass(x, how["low"])
    x, alike = dsp.loop(x, *how["seconds"], how.get("blend", 3))
    x = x * dsp.gain(how.get("level", target) - dsp.loudness(x)); most = dsp.gain(how.get("top", -2))
    if np.abs(x).max() > most: x = soften(x, most)
    return x, alike


def soften(x, limit):
    """Lowers only the moments that would be too loud (a slow limiter)."""
    n = 960; need = np.minimum(1, limit / np.maximum(np.abs(x).max(axis=1), 1e-9)); need = np.pad(need, n, "wrap")
    low = np.lib.stride_tricks.sliding_window_view(need, 2 * n + 1).min(axis=1) if len(x) < 2_000_000 else -_max_of(-need, n)
    k = np.hanning(n + 2)[1:-1]; k /= k.sum(); smooth = np.convolve(np.pad(low, n // 2, "wrap"), k, "same")[n // 2:n // 2 + len(x)]
    return x * np.minimum(smooth, 1)[:, None]


def _max_of(v, n):
    size = 2 * n + 1; pad = (-len(v)) % size; p = np.pad(v, (0, pad), constant_values=-9.0).reshape(-1, size)
    left = np.maximum.accumulate(p, axis=1).ravel(); right = np.maximum.accumulate(p[:, ::-1], axis=1)[:, ::-1].ravel()
    count = len(v) - size + 1; return np.maximum(right[:count], left[size - 1:size - 1 + count])


EVENTS = {".Default": "info", "SystemAsterisk": "info", "SystemNotification": "notify", "Notification.Default": "notify", "Notification.IM": "notify", "Notification.Mail": "mail", "MailBeep": "mail",
          "Notification.Reminder": "mail", "SystemQuestion": "ask", "WindowsUAC": "ask", "SystemExclamation": "warning", "SystemHand": "error", "DeviceConnect": "connect", "DeviceDisconnect": "disconnect",
          "DeviceFail": "error", "LowBatteryAlarm": "battery", "CriticalBatteryAlarm": "battery"}


def packed(folder, how, score):
    """One melody: "E5 A5+0.09" on the pack's instrument."""
    notes = []
    for word in score.split():
        note, _, at = word.partition("+"); part = []
        if how.get("synth"): part.append((0, 0, synth.VOICES[how["synth"]](note)))
        if how.get("voice"): part.append((0, how.get("voice_level", 0), layer(folder, how["voice"].replace("NOTE", note), False)[2]))
        x = synth.place(part); x = x[:int(how["ring"] * dsp.RATE)]; x = x / max(np.abs(x).max(), 1e-9)
        notes.append((float(at or 0), 0, dsp.fade(x, 0.001, how["ring"] * 0.6)))
    x = dsp.high_pass(synth.place(notes), 90); x = x * dsp.gain(how.get("level", -13) - dsp.loudest(x)); top = np.abs(x).max()
    # Windows plays these over everything, so they stay within a narrow range.
    x = x * min(1, dsp.gain(-4) / top); x = x * max(1, dsp.gain(-10) / np.abs(x).max())
    return dsp.fade(x, 0, 0.03)


def pack(job):
    folder, out, name, how = job; to = pathlib.Path(out) / "sounds"; (to / name).mkdir(parents=True, exist_ok=True); report = []
    for sound, score in (RECIPE["scores"] | how.get("scores", {})).items():
        x = packed(folder, how, score); path = to / name / f"{sound}.wav"; dsp.save_wav(path, dsp.speed(x, 1.5), 32000); y = dsp.load(path)
        report.append({"id": f"sound/{name}/{sound}", "seconds": round(len(y) / dsp.RATE, 2), "kb": round(path.stat().st_size / 1024, 1), "peak": round(float(dsp.db(np.abs(y).max())), 1),
                       "loudness": round(dsp.loudest(y), 1), "balance": dsp.balance(y), "ends": round(float(dsp.db(max(np.abs(y[0]).max(), np.abs(y[-1]).max()))), 1)})
    about = {"id": name, "name": how["name"], "description": how["description"], "silent": False, "events": {e: f"builtin:sound/{name}/{s}" for e, s in EVENTS.items()}}
    (to / f"{name}.json").write_text(json.dumps(about, indent=2) + "\n"); return report


def one(job):
    folder, out, kind, name, how = job; loops = kind != "effects"
    x, alike = looped(folder, how, {"music": -21, "loops": -27}[kind]) if loops else effect(folder, name, how)
    path = pathlib.Path(out) / ("music" if kind == "music" else "sounds") / f"{name}.ogg"; path.parent.mkdir(parents=True, exist_ok=True)
    dsp.save_ogg(path, x, (how.get("quality", 2 if loops else 5)) if isinstance(how, dict) else 5)
    y = dsp.load(path); low, mid, high = dsp.balance(y); peak = float(dsp.db(np.abs(y).max())); ends = float(dsp.db(max(np.abs(y[0]).max(), np.abs(y[-1]).max())))
    r = {"id": f"{'music' if kind == 'music' else 'sound'}/{name}", "seconds": round(len(y) / dsp.RATE, 2), "kb": round(path.stat().st_size / 1024, 1), "peak": round(peak, 1),
         "loudness": round(dsp.loudness(y) if loops else dsp.loudest(y), 1), "balance": [low, mid, high]}
    if loops: r |= {"join": round(dsp.click_at_join(y), 2), "alike": alike, "samples_kept": len(y) == len(x)}
    else: r |= {"ends": round(ends, 1), "attack_ms": round(dsp.attack(y) / dsp.RATE * 1000)}
    wrong = []
    if peak > -1: wrong.append("too loud a peak")
    if loops and r["join"] > 1.6: wrong.append("clicks where it repeats")
    if loops and not r["samples_kept"]: wrong.append("the length changed")
    if not loops and ends > -48: wrong.append("clicks at an end")
    if low > 75 and kind != "music": wrong.append("mostly rumble")
    if not loops and name.split("/")[1].split("-")[0] in ("click", "hover") and r["attack_ms"] > 12: wrong.append("comes late")
    if high > 75 and not (isinstance(how, dict) and how.get("bright")): wrong.append("mostly hiss")
    if wrong: r["wrong"] = wrong
    return r


def uses(how):
    """The recordings one recipe line needs."""
    if isinstance(how, str): how = {"mix": how}
    names = {LAYER.match(t.strip().replace("NOTE", "C5"))["name"] for t in "|".join(filter(None, (how.get("mix"), how.get("scatter"), how.get("voice")))).split("|") if t}
    return {n for n in names if n} | ({how["from"]} if "from" in how else set()) | (uses(how["bed"]) if "bed" in how else set())


def credits(folder, out, report):
    items = json.loads((pathlib.Path(folder) / "items.json").read_text())
    origin = {key: (item, file) for item, about in items.items() for key, file in about["files"].items()}
    lines = {}
    for r in report:
        kind, _, name = r["id"].partition("/")
        how = RECIPE["music"].get(name) if kind == "music" else RECIPE["effects"].get(name) or RECIPE["loops"].get(name) or RECIPE["packs"][name.split("/")[0]]
        names = uses(how)
        for key in names or [None]: lines.setdefault(origin[key][0] if key else None, {}).setdefault(origin[key][1] if key else None, []).append(f"`{r['id']}`")
    text = ["# Where the sounds and music come from", "", "Made by `content/tools/sounds/make.py`; please change the recipe, not this file. Everything here is",
            "[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), as marked on each item's own page at archive.org, or made by us.",
            "The recordings were cut, cleaned, retuned, mixed and joined into loops. CC0 asks for no credit; we thank these people anyway.", ""]
    for item, files in sorted(((i, f) for i, f in lines.items() if i), key=lambda p: items[p[0]]["title"].lower()):
        about = items[item]; author = about["author"] if isinstance(about["author"], str) else ", ".join(about["author"])
        text += [f"## {about['title'].strip()}", "", f"By {author}. <https://archive.org/details/{item}>, licence: <{about['licence']}>", ""]
        text += [f"- *{pathlib.Path(file).stem}*: {', '.join(ids)}" for file, ids in sorted(files.items())] + [""]
    text += ["## Made by WinThemr", "", "Synthesised by `content/tools/sounds/synth.py`, alone or under a recording.", "", ", ".join(lines.get(None, {}).get(None, [])), ""]
    (pathlib.Path(out) / "sounds" / "CREDITS.md").write_text("\n".join(text))


def main(folder, out):
    jobs = [(folder, out, kind, name, how) for kind in ("effects", "loops", "music") for name, how in RECIPE.get(kind, {}).items()]
    with ProcessPoolExecutor() as pool: report = list(pool.map(one, jobs)) + sum(pool.map(pack, [(folder, out, n, h) for n, h in RECIPE["packs"].items()]), [])
    credits(folder, out, report)
    (pathlib.Path(out) / "report.json").write_text(json.dumps(report, indent=0))
    for r in report: print(" ".join(f"{k}={v}" for k, v in r.items()))
    print(f"{sum(r['kb'] for r in report) / 1024:.1f} MB, {sum('wrong' in r for r in report)} to look at")


if __name__ == "__main__": main(*sys.argv[1:3])
