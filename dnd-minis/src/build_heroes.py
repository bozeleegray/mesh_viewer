"""Build, validate and render the race x class heroes (#1320).

    python build_heroes.py human_fighter                 # one figure
    python build_heroes.py --race human                  # every class for a race
    python build_heroes.py --cls wizard                  # every race for a class
    python build_heroes.py --all [--jobs 4]              # every combination whose kits exist
    python build_heroes.py human_fighter --quality draft --fdm --keep-stl

STLs go to ../stl/heroes_rc/<race>/<key>.stl (git-ignored; removed after rendering unless --keep-stl),
with <key>.tags.json beside them; four-view sheets to ../previews/heroes/<race>/<key>.jpg and a
contact sheet per race to ../previews/heroes/<race>.jpg (--sheet). The sheets of a race modeled in Rust go to
../previews/rust/ (git-ignored): Mesh Viewer draws its own. Exit status 3 if any figure fails
validation, 1 if any could not be built.
"""
import argparse
import importlib
import json
import os
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import cloud  # noqa: E402
import embedded  # noqa: E402
from detailkit import config, rustmodel  # noqa: E402
from heroes.roster import CLASSES, RACES  # noqa: E402

embedded.add_heroes(RACES, CLASSES)  # a file imported on its own is in no roster

PREVIEW_SIZE = 640
PREVIEWS = os.path.join(HERE, "..", "previews")


def kit_exists(kind, mod):
    return os.path.exists(os.path.join(HERE, "heroes", kind, mod + ".py"))


def split_key(key):
    for c in sorted(CLASSES, key=len, reverse=True):
        if key.endswith("_" + c) and key[: -len(c) - 1] in RACES:
            return key[: -len(c) - 1], c
    raise KeyError(f"not a <race>_<class> key: {key}")


def available(races=None, classes=None):
    out = []
    for r, (_rn, rm) in RACES.items():
        if races and r not in races:
            continue
        for c, (_cn, cm) in CLASSES.items():
            if classes and c not in classes:
                continue
            if kit_exists("races", rm) and kit_exists("classes", cm):
                out.append(f"{r}_{c}")
    return out


def load(key):
    r, c = split_key(key)
    race = importlib.import_module("heroes.races." + RACES[r][1]).KIT
    cls = importlib.import_module("heroes.classes." + CLASSES[c][1]).KIT
    return r, c, race, cls


def build_one(key, quality="print", fdm=False, render=True, keep_stl=False, seed=None):
    cloud.no_builds()
    from detailkit.bases import base_dims
    from detailkit.engrave import DEPTH as ENGRAVE_DEPTH, engrave
    from detailkit.render4 import image_sheet, render_views
    from detailkit.validate import to_trimesh, validate
    from heroes.compose import build
    import tagging

    config.set_mode(quality, fdm)
    r, c, race, cls = load(key)
    name = f"{RACES[r][0]} {CLASSES[c][0]}"
    t = time.time()
    sd = seed if seed is not None else (sum(map(ord, key)) % 997) + 1
    m, hero = build(race, cls, seed=sd)
    zmin = m.bounding_box()[2]
    if abs(zmin) > 1e-3:
        raise RuntimeError(f"{key}: base bottom at z={zmin:.3f}, expected 0")
    m = engrave(m, key, name, hero.D)
    R, H, _ = base_dims(hero.D)
    ok, rep = validate(m, footprint_radius=R, size_class=hero.body["size"], skip_below_z=ENGRAVE_DEPTH + 0.1)
    rep["height_above_base"] = round(m.bounding_box()[5] - H, 2)
    rep["figure_height"] = round(hero.info["crown"], 2)
    suffix = ("_fdm" if fdm else "") + ("_draft" if quality == "draft" else "")
    out = os.path.join(HERE, "..", "stl", "heroes_rc", r, f"{key}{suffix}.stl")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    to_trimesh(m).export(out)
    try:
        tagging.write_tags(out, "heroes", key, quality, fdm, triangles=rep.get("tris"),
                           extra={"passed_validation": bool(ok), "seed": sd})
    except KeyError:
        pass
    rep["seconds"] = round(time.time() - t, 1)
    if render:
        pdir = rustmodel.preview_dir(PREVIEWS, os.path.join("heroes", r), rustmodel.hero_key(race, cls))
        os.makedirs(pdir, exist_ok=True)
        color = getattr(race, "COLOR", (150, 140, 128))
        views = render_views(m, size=PREVIEW_SIZE, color=color)
        note = f"{rep['tris']:,} triangles, {hero.D:.0f} mm base, {quality}{', FDM' if fdm else ''}"
        image_sheet(views, name, os.path.join(pdir, f"{key}{suffix}.jpg"), size=PREVIEW_SIZE, note=note)
        cache = os.path.join(PREVIEWS, "heroes", ".cache")
        os.makedirs(cache, exist_ok=True)
        views[1][1].save(os.path.join(cache, f"{key}{suffix}.png"))
        with open(os.path.join(cache, f"{key}{suffix}.json"), "w") as fh:
            json.dump({"ok": bool(ok), **rep}, fh)
    if not keep_stl:
        os.remove(out)
    return ok, rep


def race_sheet(r, suffix=""):
    """Contact sheet of a race's figures (3/4 views from the cache), 5 per row."""
    from PIL import Image, ImageDraw
    from detailkit.render4 import _font
    cache = os.path.join(PREVIEWS, "heroes", ".cache")
    tiles = []
    for c in CLASSES:
        p = os.path.join(cache, f"{r}_{c}{suffix}.png")
        if os.path.exists(p):
            tiles.append((CLASSES[c][0], Image.open(p).convert("RGB").resize((400, 400))))
    if not tiles:
        return None
    cols = 5
    rows = (len(tiles) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * 400, rows * 440 + 60), (255, 255, 255))
    d = ImageDraw.Draw(sheet)
    d.text((16, 12), f"{RACES[r][0]}: race x class heroes", fill=(20, 20, 20), font=_font(32))
    for i, (label, img) in enumerate(tiles):
        x, y = (i % cols) * 400, 60 + (i // cols) * 440
        sheet.paste(img, (x, y + 30))
        d.text((x + 12, y + 4), label, fill=(50, 50, 50), font=_font(24))
    in_rust = importlib.import_module("heroes.races." + RACES[r][1]).KIT.RUST
    path = os.path.join(PREVIEWS, "rust" if in_rust else "heroes", f"{r}{suffix}.jpg")
    sheet.save(path, quality=85, optimize=True)
    return path


def _worker(args):
    key, quality, fdm, render, keep = args
    try:
        ok, rep = build_one(key, quality, fdm, render, keep)
        return key, ok, rep, None
    except Exception:  # report and continue with the other figures
        return key, False, None, traceback.format_exc()


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("keys", nargs="*")
    ap.add_argument("--race", action="append")
    ap.add_argument("--cls", action="append")
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--quality", default="print", choices=["draft", "print"])
    ap.add_argument("--fdm", action="store_true")
    ap.add_argument("--no-render", action="store_true")
    ap.add_argument("--keep-stl", action="store_true")
    ap.add_argument("--sheet", action="store_true", help="write the per-race contact sheets")
    ap.add_argument("--jobs", type=int, default=1)
    ap.add_argument("--list", action="store_true")
    a = ap.parse_args(argv)
    keys = list(a.keys)
    if a.all or a.race or a.cls:
        keys += available(a.race, a.cls)
    if a.list:
        print("\n".join(keys or available()))
        return 0
    cloud.no_builds()
    jobs = [(k, a.quality, a.fdm, not a.no_render, a.keep_stl) for k in keys]
    failed, stopped = [], []
    if a.jobs > 1 and len(jobs) > 1:
        from multiprocessing import Pool
        with Pool(a.jobs, maxtasksperchild=4) as pool:
            results = pool.imap_unordered(_worker, jobs)
            for key, ok, rep, err in results:
                print(f"{key}: {'PASS' if ok else 'FAIL'} {json.dumps(rep) if rep else err}", flush=True)
                if err:
                    stopped.append(f"{key}: {err.strip().splitlines()[-1]}")
                elif not ok:
                    failed.append(key)
    else:
        for j in jobs:
            key, ok, rep, err = _worker(j)
            print(f"{key}: {'PASS' if ok else 'FAIL'} {json.dumps(rep) if rep else err}", flush=True)
            if err:
                stopped.append(f"{key}: {err.strip().splitlines()[-1]}")
            elif not ok:
                failed.append(key)
    if a.sheet:
        suffix = ("_fdm" if a.fdm else "") + ("_draft" if a.quality == "draft" else "")
        for r in sorted({split_key(k)[0] for k in keys}):
            race_sheet(r, suffix)
    if failed:
        print("FAILED:", ", ".join(failed))
    if stopped:
        print("NOT BUILT:", "; ".join(stopped))
        return 1
    if failed:
        return config.CHECKS_FAILED
    return 0


if __name__ == "__main__":
    sys.exit(main())
