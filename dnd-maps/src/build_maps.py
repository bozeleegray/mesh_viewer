#!/usr/bin/env python3
"""Build layered battle-map PDFs.

    python build_maps.py [--paper archE|roll42] [--previews] [keys...]

Writes dnd-maps/pdf/<key>.pdf plus the Letter reference sheets
<key>_player_sheet.pdf and <key>_dm_sheet.pdf (all git-ignored) and, with
--previews, three 20 dpi PNGs per map in dnd-maps/previews/ (player, DM,
hex + low ink) and a 50 dpi PNG of page 1 of each sheet.
"""
import argparse
import json
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from compose import compose, set_visibility  # noqa: E402
import modelplan  # noqa: E402
import sheets  # noqa: E402
from layers import LAYERS, layers_for  # noqa: E402
from mapdata import ROOT, all_keys, load  # noqa: E402
from maplib.grid import Sheet  # noqa: E402

PDF_DIR = os.path.join(ROOT, "pdf")
PREV_DIR = os.path.join(ROOT, "previews")
DPI = 20
SHEET_DPI = 50


def names(nums, table=LAYERS):
    return {n for k, n, _, _ in table if k in nums}


DEFAULT_ON = {k for k, _, on, _ in LAYERS if on}
VIEWS = {
    "player": DEFAULT_ON,
    "dm": DEFAULT_ON | {6, 14, 18, 19},
    "hex_lowink": (DEFAULT_ON - {1, 8}) | {2, 9},
}


def preview(pdf_path, key, model=None):
    os.makedirs(PREV_DIR, exist_ok=True)
    out = []
    table = layers_for(model) if model is not None else LAYERS
    views = dict(VIEWS)
    if any(k == 23 for k, *_ in table) and model.d.get("tide"):
        views["tide"] = DEFAULT_ON | {23}          # high-water view (#421)
    if any(k == 24 for k, *_ in table):
        views["lowtide"] = DEFAULT_ON | {24}       # low-water view (#914)
    under = model is not None and model.d.get("underground")
    if under:
        views["dark"] = DEFAULT_ON | {7}           # caves with only their own light (#40, #41, #42)
    elif model is not None and (model.d.get("lighting") or {}).get("lights"):
        if model.d["lighting"].get("ambient") == "dim":
            views["dusk"] = DEFAULT_ON | {7}       # dusk view (#46)
        else:
            views["night"] = DEFAULT_ON | {5, 7}   # firelight view, tents closed (#44)
    if model is not None and (model.d.get("lighting") or {}).get("tint"):
        views["dark"] = DEFAULT_ON | {7}           # unlit interior (#45)
    if model is not None and (model.d.get("lighting") or {}).get("squall"):
        views["squall"] = DEFAULT_ON | {7}         # snow squall over the pass (#39)
    with tempfile.TemporaryDirectory() as td:
        for view, nums in views.items():
            tmp = os.path.join(td, "%s.pdf" % view)
            set_visibility(pdf_path, tmp, names(nums, table))
            stem = os.path.join(PREV_DIR, "%s_%s" % (key, view))
            subprocess.run(["pdftoppm", "-r", str(DPI), "-png", "-singlefile", tmp, stem], check=True)
            out.append(stem + ".png")
    return out


def record_models(key, model):
    """Note in previews/models.json which state of the dnd-minis models the previews of a map show (#1675)."""
    path = os.path.join(PREV_DIR, "models.json")
    seen = {}
    if os.path.exists(path):
        with open(path) as f:
            seen = json.load(f)
    seen.pop(key, None)
    now = modelplan.digests(model)
    if now:
        seen[key] = now
    with open(path, "w") as f:
        json.dump(seen, f, indent=1, sort_keys=True)
        f.write("\n")


def sheet_preview(pdf_path):
    stem = os.path.join(PREV_DIR, os.path.splitext(os.path.basename(pdf_path))[0])
    subprocess.run(["pdftoppm", "-r", str(SHEET_DPI), "-png", "-singlefile", pdf_path, stem], check=True)
    return stem + ".png"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--paper", default="archE", choices=["archE", "roll42"])
    ap.add_argument("--previews", action="store_true")
    ap.add_argument("keys", nargs="*")
    a = ap.parse_args(argv)
    keys = a.keys or all_keys()
    os.makedirs(PDF_DIR, exist_ok=True)
    sheet = Sheet(a.paper)
    for key in keys:
        model = load(key)
        suffix = "" if a.paper == "archE" else "_" + a.paper
        out = os.path.join(PDF_DIR, key + suffix + ".pdf")
        compose(sheet, model, out)
        print("%s: %s (%.1f MB)" % (key, os.path.relpath(out, ROOT), os.path.getsize(out) / 1e6))
        sheet_paths = sheets.build(model, PDF_DIR)
        for p in sheet_paths:
            print("  sheet", os.path.relpath(p, ROOT))
        if a.previews:
            pngs = preview(out, key + suffix, model)
            if a.paper == "archE":
                pngs += [sheet_preview(p) for p in sheet_paths]
                record_models(key, model)
            for p in pngs:
                print("  preview", os.path.relpath(p, ROOT))
    return 0


if __name__ == "__main__":
    sys.exit(main())
