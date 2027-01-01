"""Roster of the baseline figures without a detailed version (`build_detail.py` has all others), and their build entry point.

Usage:
    python catalog.py [--quality draft|print] [--fdm] [--views] [--no-validate] [--jobs N] [keys...]

ROSTER entries: (category, display name, base size, builder[, opts]) where opts is an optional dict
with "texture" (base texture) and "footprint_allow" (mm of allowed footprint overhang).
"""
import argparse
import io
import multiprocessing as mp
import os

import sys
import time

import cloud  # noqa: E402
if __name__ == "__main__":
    cloud.no_builds()  # before the packages below are asked for

import creatures as C
from detailkit import config
from detailkit.engrave import add_arguments, engrave
import quality
import sdf
import tagging
from minilib import BASES, on_base, save_stl, stats

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "stl")
OUT_DRAFT = os.path.join(HERE, "..", "stl_draft")
PREV = os.path.join(HERE, "..", "previews")


# key: (category, display name, base size, builder[, opts])

# ID tags (tagging.py) for catalog keys that have no detailed module to borrow TAGS from; fields as in
# src/detailed/*.py; plain literals (read with ast.literal_eval). Source: README.md.
CATALOG_TAGS = {
    "tabaxi_storm_cleric_hammer": {
        "category": "hero", "race": "tabaxi", "creature_type": "humanoid", "role": "cleric",
        "weapons": ["warhammer"], "gear": ["shield", "tabard", "holy symbol"], "armor": "mixed",
        "features": ["cloak", "tail", "fur", "claws", "pointed ears"], "pose": "striding"},
    "tabaxi_storm_cleric_lightning": {
        "category": "hero", "race": "tabaxi", "creature_type": "humanoid", "role": "cleric",
        "weapons": [], "gear": ["holy symbol", "tabard"], "armor": "mixed",
        "features": ["cloak", "tail", "fur", "claws", "pointed ears", "open mouth", "lightning"], "pose": "casting"},
    "killer_whale": {
        "category": "monster", "race": "killer whale", "creature_type": "beast", "role": "predator",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["black back", "white flanks", "dorsal fin", "flukes", "pectoral fins"], "pose": "surfacing"},
    "lamplighter": {
        "category": "npc", "race": "human", "creature_type": "humanoid", "role": "lamplighter",
        "weapons": ["torch"], "gear": ["lantern", "pouch"], "armor": "none",
        "features": ["beard", "flat cap", "tunic", "belt pouches"], "pose": "raising torch"},
}

ROSTER = {
    # ---------------------------------------------------------------- heroes
    "tabaxi_storm_cleric_hammer": ("heroes", "Tabaxi Storm Cleric (hammer & shield)", "M",
        C.figure("tabaxi_storm_cleric_hammer")),
    "tabaxi_storm_cleric_lightning": ("heroes", "Tabaxi Storm Cleric (calling lightning)", "M",
        C.figure("tabaxi_storm_cleric_lightning")),
    # ---------------------------------------------------------------- NPCs
    "lamplighter": ("npcs", "Lamplighter", "M", C.figure("lamplighter")),
    # ---------------------------------------------------------------- monsters
    "killer_whale": ("monsters", "Killer Whale", "L", C.figure("killer_whale")),
}


DEFAULT_TEXTURE = {"heroes": "flagstone", "npcs": "cobble", "monsters": "rocky"}


def build_one(key, mode, fdm, views, do_validate=True, extra_stats=(), hp=True):
    quality.set_quality(mode, fdm)
    config.set_mode(mode, fdm)  # stroke width of the engraving
    t0 = time.time()
    from render import four_view, render_manifold
    from validate import validate
    entry = ROSTER[key]
    cat, name, size, fn = entry[:4]
    opts = entry[4] if len(entry) > 4 else {}
    quality.Q["size"] = size
    m = sdf.clean(fn())  # fill enclosed voids, drop unprintable specks
    m = on_base(m, size, texture=opts.get("texture", DEFAULT_TEXTURE[cat]), name=name)
    m = engrave(m, key, name, BASES[size], extra_stats, hp)
    # Fill voids (robe/skirt cavities closed off by the base) and collapse sub-micron sliver edges, which
    # otherwise merge into non-manifold edges when an STL reader welds vertices.
    m0 = sdf.clean(m)
    for tol in (0.001, 0.0015, 0.002, 0.003, 0.005):
        m = sdf.clean(m0.simplify(tol))  # re-clean: simplification can leave zero-volume slivers
        if not quality.pinched(m):
            break
    print_mode = mode == "print"
    if print_mode:
        lo, hi = quality.tri_range(size)
        m = sdf.clean(quality.fit_tris(m, hi, lo))
    if quality.pinched(m):  # fit_tris / simplify can leave float32-coincident vertex pairs
        m = quality.depinch(m)
    if print_mode:
        path = os.path.join(OUT, cat, f"{key}{'_fdm' if fdm else ''}.stl")
    else:
        path = os.path.join(OUT_DRAFT, cat, f"{key}.stl")
    save_stl(m, path)
    st = stats(m)
    tagging.write_tags(path, "catalog", key, mode, fdm, triangles=st["tris"],
                       extra={"base_texture": opts.get("texture", DEFAULT_TEXTURE[cat])})  # <stem>.tags.json
    val = None
    if do_validate:
        val = validate(m, BASES[size] + 2 * opts.get("footprint_allow", 0.0), min_wall=quality.min_feature(),
                       tri_range=quality.tri_range(size) if print_mode else None)
    buf = io.BytesIO()
    render_manifold(m, size=360).save(buf, format="PNG")
    if views:
        vdir = os.path.join(PREV, "rust")  # git-ignored: Mesh Viewer draws its own
        os.makedirs(vdir, exist_ok=True)
        four_view(m, size=1000, title=name).save(os.path.join(vdir, f"baseline_{key}{'' if print_mode else '_draft'}.png"))
    return dict(key=key, cat=cat, name=name, size=size, tris=st["tris"], seconds=time.time() - t0,
                validation=val, preview=buf.getvalue())


def _work(a):
    return build_one(*a)


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--quality", choices=("draft", "print"), default="print")
    ap.add_argument("--fdm", action="store_true")
    ap.add_argument("--views", action="store_true")
    ap.add_argument("--no-validate", action="store_true")
    ap.add_argument("--jobs", type=int, default=1)
    ap.add_argument("keys", nargs="*")
    add_arguments(ap)
    args = ap.parse_args(argv)
    quality.set_quality(args.quality, args.fdm)
    keys = args.keys or list(ROSTER)
    bad = [k for k in keys if k not in ROSTER]
    if bad:
        sys.exit(f"unknown keys: {bad}")
    if args.stat and len(keys) != 1:
        ap.error("--stat needs exactly one figure")
    jobs = [(k, args.quality, args.fdm, args.views, not args.no_validate, args.stat, not args.no_hp) for k in keys]
    if args.jobs > 1:
        pool = mp.Pool(args.jobs)
        it = pool.imap_unordered(_work, jobs)
    else:
        it = map(_work, jobs)
    results, fails = {}, 0
    for r in it:
        results[r["key"]] = r
        v = r["validation"]
        status = "n/a" if v is None else ("OK" if v["ok"] else "FAIL " + "; ".join(v["failures"]))
        if v is not None and not v["ok"]:
            fails += 1
        print(f"{r['key']:30s} {r['cat']:9s} base {r['size']}  tris {r['tris']:7d}  {r['seconds']:6.1f}s  {status}",
              flush=True)
    if args.jobs > 1:
        pool.close()
    from PIL import Image
    from render import contact_sheet
    sheets = os.path.join(PREV, "rust")  # git-ignored, like the views
    os.makedirs(sheets, exist_ok=True)
    for cat in dict.fromkeys(r["cat"] for r in results.values()):
        full = [k for k, e in ROSTER.items() if e[0] == cat]
        done = [k for k in full if k in results]  # roster order
        items = [(results[k]["name"], Image.open(io.BytesIO(results[k]["preview"]))) for k in done]
        complete = len(done) == len(full)
        sfx = "" if args.quality == "print" else "_draft"
        fname = f"{cat}{sfx}.png" if complete else f"partial_{cat}.png"
        contact_sheet(items, cols=5, cell=300, title=cat.capitalize()).save(os.path.join(sheets, fname))
    if fails:
        print(f"{fails} validation failure(s)")
    sys.exit(config.CHECKS_FAILED if fails else 0)


if __name__ == "__main__":
    main()


# /// mesh_viewer
# {"path": "dnd-minis/src/catalog.py",
#  "items": [
#   {"id": "catalog:killer_whale", "name": "Killer Whale", "kind": "monster", "size": "L", "base_mm": 50.0, "description": "Baseline figure from catalog.py.", "hp": 90, "armor_class": 12, "challenge": 3.0, "stat_block": "Killer Whale (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "ocean"],
#     "features": ["black back", "dorsal fin", "flukes", "pectoral fins", "white flanks"],
#     "pose": ["surfacing"],
#     "race": ["killer whale"],
#     "role": ["predator"]}},
#   {"id": "catalog:lamplighter", "name": "Lamplighter", "kind": "npc", "size": "M", "base_mm": 25.0, "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["beard", "belt pouches", "flat cap", "tunic"],
#     "gear": ["lantern", "pouch"],
#     "pose": ["raising torch"],
#     "race": ["human"],
#     "role": ["lamplighter"],
#     "weapons": ["torch"]}},
#   {"id": "catalog:tabaxi_storm_cleric_hammer", "name": "Tabaxi Storm Cleric (hammer & shield)", "kind": "hero", "size": "M", "base_mm": 25.0, "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["claws", "cloak", "fur", "pointed ears", "tail"],
#     "gear": ["holy symbol", "shield", "tabard"],
#     "pose": ["striding"],
#     "race": ["tabaxi"],
#     "role": ["cleric"],
#     "weapons": ["warhammer"]}},
#   {"id": "catalog:tabaxi_storm_cleric_lightning", "name": "Tabaxi Storm Cleric (calling lightning)", "kind": "hero", "size": "M", "base_mm": 25.0, "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["claws", "cloak", "fur", "lightning", "open mouth", "pointed ears", "tail"],
#     "gear": ["holy symbol", "tabard"],
#     "pose": ["casting"],
#     "race": ["tabaxi"],
#     "role": ["cleric"]}}
#  ]}
# ///
