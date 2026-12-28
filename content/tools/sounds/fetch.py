"""Downloads the recordings named in sources.json from archive.org, after
checking on each item's own record that it is still marked CC0.
  python fetch.py <folder>"""
import json, pathlib, subprocess, sys, time, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor

AGENT = "sound-library-builder/1.0 (generic script)"
HERE = pathlib.Path(__file__).parent
CC0 = "creativecommons.org/publicdomain/zero/1.0"


def record(item, tries=4):
    url = "https://archive.org/metadata/" + urllib.parse.quote(item)
    for i in range(tries):
        try: return json.load(urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": AGENT}), timeout=90))
        except Exception as e:
            if i == tries - 1: raise SystemExit(f"{item}: {e}")
            time.sleep(5 * (i + 1))


def fetch(job):
    item, name, to = job
    if to.exists() and to.stat().st_size: return
    url = f"https://archive.org/download/{urllib.parse.quote(item)}/{urllib.parse.quote(name)}"
    part = to.with_suffix(".part")
    subprocess.run(["curl", "-sSfL", "--retry", "5", "--retry-delay", "4", "--retry-all-errors", "--max-filesize", "200M", "-A", AGENT, "-o", str(part), url], check=True)
    part.rename(to)


def main(folder):
    folder = pathlib.Path(folder); folder.mkdir(parents=True, exist_ok=True)
    sources = json.loads((HERE / "sources.json").read_text()); jobs = []; items = {}
    with ThreadPoolExecutor(4) as pool: records = dict(zip(sources, pool.map(record, sources)))
    for item, wanted in sources.items():
        r = records[item]; m = r["metadata"]
        if CC0 not in str(m.get("licenseurl")): raise SystemExit(f"{item} is not marked CC0")
        names = [f["name"] for f in r["files"] if f.get("source") == "original"]
        items[item] = {"title": m.get("title"), "author": m.get("creator") or ("USC School of Cinematic Arts and Sunset Editorial" if "usc-sound-effect-archive" in str(m.get("collection")) else "unknown"), "licence": m["licenseurl"], "files": {}}
        for key, start in wanted.items():
            found = [n for n in names if start in n]
            if len(found) != 1: raise SystemExit(f"{item}: {len(found)} files match {start!r}")
            items[item]["files"][key] = found[0]
            jobs.append((item, found[0], folder / (key + pathlib.Path(found[0]).suffix.lower())))
    (folder / "items.json").write_text(json.dumps(items, indent=1))
    with ThreadPoolExecutor(6) as pool: list(pool.map(fetch, jobs))
    print(len(jobs), "recordings")


if __name__ == "__main__": main(sys.argv[1])
