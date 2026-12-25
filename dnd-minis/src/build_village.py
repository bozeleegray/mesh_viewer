"""Build, validate and render the village buildings and props (#76).

    python build_village.py                       # everything
    python build_village.py cottage barrels       # selected keys
    python build_village.py --quality draft --no-render
    python build_village.py --fdm

Each printable piece goes to ../stl/village/<key>_<piece>.stl (git-ignored), moved so it
rests on Z = 0 in its print orientation (the assembled orientation). Four-view sheets of the
assembled model go to ../previews/village/<key>.jpg. Exit status 1 if any piece fails.
"""
import argparse
import json
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import numpy as np  # noqa: E402
from manifold3d import Manifold, Mesh  # noqa: E402

from detailkit import config  # noqa: E402
from detailkit.render4 import four_view_sheet, image_sheet, render_views  # noqa: E402
from detailkit.validate import to_trimesh, validate  # noqa: E402
from village.buildings import BUILDINGS, G  # noqa: E402
from village.vkit import clean  # noqa: E402
from village.vkit_terrain import ENGRAVED  # noqa: E402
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
        name, (nx, ny), fn, cls = catalog[k]
        t = time.time()
        pieces = {pn: clean(m) for pn, m in fn().items()}
        fx, fy = nx * G / 2, ny * G / 2
        tris = 0
        for pn, m in pieces.items():
            z0 = m.bounding_box()[2]
            # the key engraved under a base piece is relief on a solid base, not thin walls: measure above it,
            # as build_detail.py does
            skip = ENGRAVE_DEPTH + 0.1 if k in ENGRAVED and abs(z0) < 0.01 else None
            ok, rep = validate(m, footprint_box=(-fx, fx, -fy, fy), size_class=cls, skip_below_z=skip)
            tris += rep["tris"]
            out = os.path.join(HERE, "..", "stl", "village", f"{k}_{pn}{suffix}.stl")
            os.makedirs(os.path.dirname(out), exist_ok=True)
            to_trimesh(m.translate((0, 0, -z0))).export(out)
            print(f"{k}/{pn}: {'PASS' if ok else 'FAIL'} {json.dumps(rep)}")
            if not ok:
                failed.append(f"{k}/{pn}")
        if not a.no_render:
            pdir = os.path.join(HERE, "..", "previews", "village")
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
                                         views=((f"{lab}, from SE", -35.0), (f"{lab}, from SW", 35.0)))
                image_sheet(imgs, f"{name}: interior", os.path.join(pdir, f"{k}_open{suffix}.jpg"),
                            note="pieces lifted off")
        print(f"  {k}: {time.time() - t:.1f} s")
    if failed:
        print("FAILED:", ", ".join(failed))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
