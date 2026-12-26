#!/usr/bin/env python3
"""Verify built battle-map PDFs and their YAML data (#399).

    python check_pdf.py [keys...]

PDF checks: page size (ARCH E landscape, 3456 x 2592 pt); the OCG names in
order (common stack plus the map's own 23+ layers); default ON/OFF states; 01/02 radio group; layers 18/19 never
printed by default; the 100 mm and 4 in scale-check bars measured from the
content stream; no layer except 20 draws inside the outer 0.5 in.
Data checks: building footprints equal their set-issue size; encounter keys
exist in the dnd-minis roster and markers equal the base diameter; Large
markers sit on a free 2x2 block; marked routes are wide enough.
Reference sheets (#708): <key>_player_sheet.pdf and <key>_dm_sheet.pdf exist
and every page is US Letter portrait (612 x 792 pt).
Warning, not a failure (#1675): a dnd-minis model has changed since the
committed previews of a map were made (previews/models.json).
"""
import json
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import pikepdf  # noqa: E402
from PIL import Image  # noqa: E402

import modelplan  # noqa: E402
from compose import set_visibility  # noqa: E402
from layers import SCALE_CHECK_IN, SCALE_CHECK_MM, layers_for  # noqa: E402
from mapdata import ROOT, TERRAIN, all_keys, footprints, load, roster  # noqa: E402
from maplib.grid import PT_PER_MM, cell, cell_name  # noqa: E402

PDF_DIR = os.path.join(ROOT, "pdf")
TOL_MM = 0.1


class Fail(Exception):
    pass


def check(cond, msg, errors):
    if not cond:
        errors.append(msg)


# ------------------------------------------------------------ PDF
def scale_bars(pdf):
    """Widths (pt) of filled rectangles in the layer 15 form XObject."""
    page = pdf.pages[0]
    fx = page.Resources.XObject["/Fx15"]
    widths = []
    for operands, op in pikepdf.parse_content_stream(fx):
        if str(op) == "re":
            widths.append(float(operands[2]))
        if str(op) == "cm":
            a, b, c, d = [float(x) for x in operands[:4]]
            if (a, b, c, d) != (1.0, 0.0, 0.0, 1.0):
                raise Fail("layer 15 uses a scaling transform; bar widths cannot be read directly")
    return widths


def margin_clean(pdf_path, errors, LAYERS):
    """Render each layer alone at 10 dpi; the outer 0.5 in must stay white
    (layer 20 Print aids may put crop marks there)."""
    dpi = 10
    band = int(round(0.5 * dpi))
    with tempfile.TemporaryDirectory() as td:
        for num, name, _, _ in LAYERS:
            if num == 20:
                continue
            tmp = os.path.join(td, "l.pdf")
            set_visibility(pdf_path, tmp, {name})
            stem = os.path.join(td, "l")
            subprocess.run(["pdftoppm", "-r", str(dpi), "-gray", "-singlefile", tmp, stem], check=True)
            im = Image.open(stem + ".pgm")
            w, h = im.size
            px = im.load()
            dirty = 0
            for y in range(h):
                for x in range(w):
                    if (x < band or y < band or x >= w - band or y >= h - band) and px[x, y] < 250:
                        dirty += 1
            check(dirty == 0, "layer %s draws %d px inside the 0.5 in plotter margin" % (name, dirty), errors)


def check_pdf(key, pdf_path, errors, render=True, model=None):
    LAYERS = layers_for(model or load(key))
    with pikepdf.open(pdf_path) as pdf:
        check(len(pdf.pages) == 1, "expected 1 page, found %d" % len(pdf.pages), errors)
        mb = [float(v) for v in pdf.pages[0].MediaBox]
        check(abs(mb[2] - mb[0] - 3456) < 0.01 and abs(mb[3] - mb[1] - 2592) < 0.01,
              "page size %.2f x %.2f pt, expected 3456 x 2592 (ARCH E landscape)" % (mb[2] - mb[0], mb[3] - mb[1]),
              errors)
        ocp = pdf.Root.OCProperties
        names = [str(o.Name) for o in ocp.OCGs]
        expect = [n for _, n, _, _ in LAYERS]
        check(names == expect, "OCG names/order differ: %s" % names, errors)
        D = ocp.D
        order = [str(o.Name) for o in D.Order]
        check(order == expect, "layer panel /Order differs from the table", errors)
        on = {str(o.Name) for o in D.ON}
        off = {str(o.Name) for o in D.OFF}
        check(on == {n for _, n, d, _ in LAYERS if d}, "default ON set differs: %s" % sorted(on), errors)
        check(off == {n for _, n, d, _ in LAYERS if not d}, "default OFF set differs: %s" % sorted(off), errors)
        rb = [[str(o.Name) for o in g] for g in D.get("/RBGroups", [])]
        check([expect[0], expect[1]] in rb, "01/02 radio-button group missing", errors)
        as_print = set()
        for a in D.get("/AS", []):
            if str(a.Event) == "/Print":
                as_print |= {str(o.Name) for o in a.OCGs}
        for o in ocp.OCGs:
            nm = str(o.Name)
            never = any(n == nm and np for _, n, _, np in LAYERS)
            ps = str(o.get("/Usage", {}).get("/Print", {}).get("/PrintState", "")) if "/Usage" in o else ""
            if never:
                check(ps == "/OFF", "%s: /Usage /Print /PrintState is not /OFF" % nm, errors)
                check(nm in as_print, "%s: not in the /AS print event" % nm, errors)
                check(nm in off, "%s: not in /D /OFF" % nm, errors)
        widths = scale_bars(pdf)
        mm100 = SCALE_CHECK_MM * PT_PER_MM
        in4 = SCALE_CHECK_IN * 72.0
        best_mm = min(widths, key=lambda w: abs(w - mm100)) / PT_PER_MM if widths else 0
        best_in = min(widths, key=lambda w: abs(w - in4)) / 72.0 if widths else 0
        check(abs(best_mm - SCALE_CHECK_MM) <= TOL_MM, "100 mm scale-check bar measures %.3f mm" % best_mm, errors)
        check(abs(best_in * 25.4 - SCALE_CHECK_IN * 25.4) <= TOL_MM,
              "4 in scale-check bar measures %.4f in" % best_in, errors)
    size_mb = os.path.getsize(pdf_path) / 1e6
    check(size_mb < 25, "PDF is %.1f MB (limit 25 MB)" % size_mb, errors)
    if render:
        margin_clean(pdf_path, errors, LAYERS)
    return best_mm, best_in


# ------------------------------------------------------------ data
def check_data(m, errors):
    rost = roster()
    fps = footprints()
    blocked = m.blocked()
    water = {c for c, k in m.kind.items() if TERRAIN[k]["fill"].startswith("water")}
    marker_cells = set()
    for b in m.buildings:
        ref = fps.get(b["key"])
        check(ref is not None, "building %s: no set-issue size in footprints.yaml" % b["key"], errors)
        if ref:
            check((b["w"], b["h"]) == (ref["w"], ref["h"]),
                  "building %s: footprint %dx%d, set issue says %dx%d" % (b["key"], b["w"], b["h"], ref["w"], ref["h"]),
                  errors)
        if not b.get("doors") and not b.get("solid"):          # solid scenery and wall modules have no door
            errors.append("building %s: no door marked" % b["key"])
        for d in m.door_squares(b):
            check(d not in blocked or d in m.building_cells(b), "building %s: door square %s is blocked"
                  % (b["key"], cell_name(*d)), errors)
    for pc in m.d.get("pieces", []):           # optional printed pieces (#417)
        ref = fps.get(pc["key"])
        check(ref is not None and (pc["w"], pc["h"]) == (ref["w"], ref["h"]),
              "printed piece %s: footprint %dx%d does not match footprints.yaml" % (pc["key"], pc["w"], pc["h"]),
              errors)
    for e in m.encounters:
        k = e["key"]
        dmm = rost.get(k)
        check(k in rost, "encounter key %r is not in the dnd-minis roster" % k, errors)
        if k in rost:
            check(dmm is not None, "encounter key %r has no base size in catalog.py" % k, errors)
        if not dmm:
            continue
        n = 3 if dmm >= 75 else 2 if dmm >= 50 else 1
        check(abs(n * 25.4 - dmm) <= 1.0 * n, "%s: %d mm base does not fit %dx%d squares" % (k, dmm, n, n), errors)
        c0, r0 = cell(e["at"])
        block = {(c0 + i, r0 + j) for i in range(n) for j in range(n)}
        marker_cells |= block
        bad = sorted(block & (blocked | water))
        if n >= 2:
            check(not bad, "Large %s at %s: block has wall/cliff/water squares %s"
                  % (k, e["at"], [cell_name(*c) for c in bad]), errors)
        else:
            check(not (block & blocked), "%s at %s stands on a blocked square" % (k, e["at"]), errors)
    for p in m.party:
        marker_cells.add(cell(p["at"]))
    for rt in m.d.get("routes", []):
        ok = m.route_ok(m.route_cells(rt), rt["from"], rt["to"], int(rt.get("width", 1)))
        check(ok, "route %r is not %d square(s) wide from %s to %s" % (rt["name"], rt.get("width", 1), rt["from"],
                                                                        rt["to"]), errors)
    import dressing
    errors.extend(dressing.check(m))


def check_sheets(key, errors):
    for suffix in ("_player_sheet", "_dm_sheet"):
        path = os.path.join(PDF_DIR, key + suffix + ".pdf")
        if not os.path.exists(path):
            errors.append("missing %s (run build_maps.py first)" % os.path.relpath(path, ROOT))
            continue
        with pikepdf.open(path) as pdf:
            check(1 <= len(pdf.pages) <= 4, "%s: %d pages" % (suffix[1:], len(pdf.pages)), errors)
            for i, pg in enumerate(pdf.pages):
                mb = [float(v) for v in pg.MediaBox]
                check(abs(mb[2] - mb[0] - 612) < 0.01 and abs(mb[3] - mb[1] - 792) < 0.01,
                      "%s page %d is not US Letter portrait" % (suffix[1:], i + 1), errors)


def changed_models(key, model):
    """Models of the map that differ from those its previews show."""
    path = os.path.join(ROOT, "previews", "models.json")
    seen = {}
    if os.path.exists(path):
        with open(path) as f:
            seen = json.load(f).get(key, {})
    return sorted(k for k, h in modelplan.digests(model).items() if seen.get(k) != h)


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    render = "--no-render" not in argv
    keys = [a for a in argv if not a.startswith("--")] or all_keys()
    failed = 0
    for key in keys:
        errors = []
        pdf_path = os.path.join(PDF_DIR, key + ".pdf")
        if not os.path.exists(pdf_path):
            errors.append("missing %s (run build_maps.py first)" % os.path.relpath(pdf_path, ROOT))
            mm = inch = 0
        else:
            mm, inch = check_pdf(key, pdf_path, errors, render, load(key))
        check_data(load(key), errors)
        check_sheets(key, errors)
        if errors:
            failed += 1
            print("FAIL %s" % key)
            for e in errors:
                print("  - " + e)
        else:
            print("PASS %s (scale check %.3f mm / %.4f in)" % (key, mm, inch))
        old = changed_models(key, load(key))
        if old:
            print("  warning: previews are older than %s; run build_maps.py --previews %s" % (", ".join(old), key))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
