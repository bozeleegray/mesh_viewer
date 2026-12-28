"""Build, validate and render the village buildings and props (#76).

    python build_village.py                       # everything
    python build_village.py cottage barrels       # selected keys
    python build_village.py --quality draft --no-render
    python build_village.py --fdm

Each printable piece goes to ../stl/village/<key>_<piece>.stl (git-ignored), moved so it
rests on Z = 0 in its print orientation (the assembled orientation). A piece that stands on the ground must
do so on a flat underside: parts below the plate fail the "underside" check. Parts that only touch along a line
are overlapped by a small bead (vkit.weld), and an edge left with more than two faces fails the "shared_edges"
check (mesh_viewer#1279). Sealed cavities are filled (vkit.fill_voids), and any that is left fails the "voids"
check (mesh_viewer#1318). Pieces of one building that cut into each other fail the "fit" line, because they cannot be
put together (mesh_viewer#1639). Four-view sheets of the assembled model go to ../previews/village/<key>.jpg,
or ../previews/rust/<key>.jpg (git-ignored) for a model written in Rust.
Exit status 3 if any piece fails, 1 if the program stops before every piece is written.
"""
import argparse
import itertools
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import cloud  # noqa: E402
if __name__ == "__main__":
    cloud.no_builds()  # before the packages below are asked for

import numpy as np  # noqa: E402
from manifold3d import Manifold, Mesh  # noqa: E402

import embedded  # noqa: E402
from detailkit import config, rustmodel  # noqa: E402
from detailkit.render4 import four_view_sheet, image_sheet, render_views  # noqa: E402
from detailkit.validate import to_trimesh, validate  # noqa: E402
from village.buildings import BUILDINGS, G  # noqa: E402
from village.vkit import clean, fill_voids, shared_edges, voids, weld  # noqa: E402
from village.vkit_terrain import ENGRAVED, PLAIN  # noqa: E402
from detailkit.engrave import DEPTH as ENGRAVE_DEPTH  # noqa: E402
from village.props import PROPS  # noqa: E402


def compose(parts):
    """Disjoint (non-boolean) combination of pieces for the preview render. Manifold.compose was
    removed in manifold3d 4.0, so the meshes are concatenated instead."""
    if hasattr(Manifold, "compose"):
        return Manifold.compose(parts)
    vs, fs, n = [], [], 0
    for p in parts:
        mesh = p.to_mesh()
        v = np.asarray(mesh.vert_properties)[:, :3]
        vs.append(v)
        fs.append(np.asarray(mesh.tri_verts) + n)
        n += len(v)
    return Manifold(Mesh(vert_properties=np.ascontiguousarray(np.vstack(vs), np.float32),
                         tri_verts=np.ascontiguousarray(np.vstack(fs), np.uint32)))


OVERLAP_TOL = 0.05      # mm3: more than this between two pieces fails; faces that only touch give rounding slivers
FILM = 0.05             # mm: a shared part thinner than this along an axis is two faces in contact, not a collision


def overlaps(pieces):
    """[(name, name, volume in mm3, box of the largest part)] of the pairs of pieces that cut into each other, as built."""
    out = []
    for (a, p), (b, q) in itertools.combinations(pieces.items(), 2):
        x = p ^ q
        if x.volume() <= OVERLAP_TOL:
            continue
        parts = [(c.volume(), c.bounding_box()) for c in x.decompose()]
        parts = [(v, bb) for v, bb in parts if min(bb[i + 3] - bb[i] for i in range(3)) >= FILM]
        v = sum(v for v, _ in parts)
        if v > OVERLAP_TOL:
            out.append((a, b, round(v, 2), [round(c, 1) for c in max(parts)[1]]))
    return out


def flat_underside(m):
    """True if m stands on its underside and not on a few nubs below it (#1239): the area in contact at the lowest
    0.01 mm is at least half of the cross-section 0.6 mm higher up. Returns (ok, contact area in mm2)."""
    z0 = m.bounding_box()[2]
    contact = m.slice(z0 + 0.01).area()
    return contact >= 0.5 * m.slice(z0 + 0.6).area(), round(contact, 1)


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("keys", nargs="*")
    ap.add_argument("--quality", default="print", choices=["draft", "print"])
    ap.add_argument("--fdm", action="store_true")
    ap.add_argument("--no-render", action="store_true")
    a = ap.parse_args(argv)
    config.set_mode(a.quality, a.fdm)
    catalog = {**{k: (v[0], v[1], v[2], "building") for k, v in BUILDINGS.items()},
               **{k: (v[0], v[1], v[2], "prop") for k, v in PROPS.items()}}
    keys = a.keys or list(catalog)
    suffix = ("_fdm" if a.fdm else "") + ("_draft" if a.quality == "draft" else "")
    failed = []
    for k in keys:
        # a file imported on its own is in no roster
        name, (nx, ny), fn, cls = catalog.get(k) or embedded.building(k) or catalog[k]
        t = time.time()
        raw = {pn: clean(m) for pn, m in fn().items()}
        welded = {pn: weld(m) for pn, m in raw.items()}
        pieces = {pn: fill_voids(m) for pn, m in welded.items()}
        fx, fy = nx * G / 2, ny * G / 2
        tris = 0
        for pn, m in pieces.items():
            z0 = m.bounding_box()[2]
            # the key engraved under a base piece is relief on a solid base, not thin walls: measure above it,
            # as build_detail.py does
            skip = ENGRAVE_DEPTH + 0.1 if k in ENGRAVED and abs(z0) < 0.01 else None
            # walls are measured before the key is cut, the contacts are welded and the cavities are filled: the first
            # two change no wall and the last only removes thin ones, but all three move the random samples
            plain = clean(PLAIN[k, pn]) if (k, pn) in PLAIN else raw[pn] if skip is None else None
            ok, rep = validate(m, footprint_box=(-fx, fx, -fy, fy), size_class=cls, skip_below_z=skip, plain=plain)
            if cls == "building" and z0 < 0.005 and pn not in getattr(fn, "on_pins", ()):   # on_pins: locating pins below
                rep["checks"]["underside"], rep["contact_mm2"] = flat_underside(m)
                ok = ok and rep["checks"]["underside"]
            m = m.translate((0, 0, -z0))
            rep["shared_edges"] = len(shared_edges(m))      # counted where the piece is exported: moving it rounds it anew
            rep["checks"]["shared_edges"] = rep["shared_edges"] == 0
            filled = voids(welded[pn])
            rep["voids_filled"], rep["void_mm3"] = len(filled), round(sum(filled), 2)
            rep["voids"] = len(voids(m))
            rep["checks"]["voids"] = rep["voids"] == 0
            ok = ok and rep["checks"]["shared_edges"] and rep["checks"]["voids"]
            tris += rep["tris"]
            out = os.path.join(HERE, "..", "stl", "village", f"{k}_{pn}{suffix}.stl")
            os.makedirs(os.path.dirname(out), exist_ok=True)
            to_trimesh(m).export(out)
            print(f"{k}/{pn}: {'PASS' if ok else 'FAIL'} {json.dumps(rep)}")
            if not ok:
                failed.append(f"{k}/{pn}")
        if len(pieces) > 1:
            # loose: pieces that are not returned in assembled position, or that overlap others by design
            loose = getattr(fn, "loose", ())
            hits = overlaps({pn: m for pn, m in pieces.items() if pn not in loose})
            rep = {"overlap_mm3": {f"{p}+{q}": v for p, q, v, _ in hits}, "at": {f"{p}+{q}": at for p, q, _, at in hits}}
            print(f"{k}: fit {'FAIL' if hits else 'PASS'} {json.dumps(rep) if hits else ''}".rstrip())
            failed += [f"{k}/{p}+{q}" for p, q, _, _ in hits]
        if not a.no_render:
            pdir = rustmodel.preview_dir(os.path.join(HERE, "..", "previews"), "village", k)
            os.makedirs(pdir, exist_ok=True)
            asm = compose(list(pieces.values()))
            note = f"{nx}x{ny} squares, {len(pieces)} piece{'s' if len(pieces) > 1 else ''}: {', '.join(pieces)}"
            four_view_sheet(asm, name, os.path.join(pdir, f"{k}{suffix}.jpg"), color=(184, 172, 152), note=note)
            # interior sheet: for each set of lifted-off pieces, two high views of what is left
            opened = getattr(fn, "open_view", ())
            if opened:
                imgs = []
                for hidden in opened:
                    rest = compose([m for pn, m in pieces.items() if pn not in hidden])
                    lab = ("without " + " + ".join(hidden)) if hidden else "high view"     # () = nothing lifted, for open scenery
                    imgs += render_views(rest, size=1024, color=(184, 172, 152), el=getattr(fn, "open_el", 55.0),
                                         views=tuple((f"{lab}, {v}", az) for v, az in getattr(fn, "open_az", (("from SE", -35.0), ("from SW", 35.0)))))
                image_sheet(imgs, f"{name}: interior", os.path.join(pdir, f"{k}_open{suffix}.jpg"),
                            note="pieces lifted off")
        print(f"  {k}: {time.time() - t:.1f} s")
    if failed:
        print("FAILED:", ", ".join(failed))
        return config.CHECKS_FAILED
    return 0


if __name__ == "__main__":
    sys.exit(main())
