#!/usr/bin/env python3
"""Compare a model ported to Rust with its Python original: same box, same volume, little volume in only one of them.

    python3 dnd-models/compare_port.py detailed.candy_jelly_bean_swarm [--rev origin/main] [--draft] [--fdm]
    python3 dnd-models/compare_port.py village.bakery:bakery
    python3 dnd-models/compare_port.py catalog:wolf          (a baseline figure, by its key in catalog.py)

Builds MODULE[:FUNCTION] (default function: build) from the working tree and from the revision --rev, which must still
hold the Python version. Exits with 1 if the box differs by more than 0.1 mm or more than 1 % of the volume differs,
and lists the largest differences. It also lists the places where the surfaces are farther than 0.25 mm apart: 1 % of a
figure with a large base can hide a missing limb. These are no failure by themselves, but each needs an explanation."""
import argparse
import io
import os
import subprocess
import sys
import tarfile
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHILD = """import importlib, sys
import numpy as np
from detailkit import config
module, function, out, mode, fdm = sys.argv[1:]
config.set_mode(mode, fdm == "1")
if module.startswith("village."):
    importlib.import_module("village.buildings")  # first: some village modules import each other
if module == "catalog":
    import catalog, quality
    quality.set_quality(config.QUALITY, config.FDM)
    quality.Q["size"], build = catalog.ROSTER[function][2:4]
else:
    build = getattr(importlib.import_module(module), function)
r = build()
r = r if isinstance(r, dict) else {"figure": r}
r = {k: m.to_mesh() for k, m in r.items()}
np.savez(out, **{k + ".v": np.asarray(m.vert_properties)[:, :3] for k, m in r.items()}, **{k + ".t": np.asarray(m.tri_verts) for k, m in r.items()})
"""


def start(src, a, out):
    module, _, function = a.model.partition(":")
    env = {**os.environ, "PYTHONPATH": src, "PYTHONDONTWRITEBYTECODE": "1"}
    return subprocess.Popen([sys.executable, "-c", CHILD, module, function or "build", out, "draft" if a.draft else "print",
                             str(int(a.fdm))], cwd=src, env=env, stdout=subprocess.DEVNULL)


def far(old, new, n=200000, limit=0.25):
    """Places of one surface farther than the limit from the other, largest first: (points, greatest distance, center, whose)."""
    import numpy as np
    from scipy.spatial import cKDTree
    rng = np.random.default_rng(0)

    def points(m):
        q = m.to_mesh()
        a, b, c = np.moveaxis(np.asarray(q.vert_properties)[:, :3].astype(float)[np.asarray(q.tri_verts)], 1, 0)
        area = np.linalg.norm(np.cross(b - a, c - a), axis=1)
        i = rng.choice(len(a), n, p=area / area.sum())
        r, t = np.sqrt(rng.random(n))[:, None], rng.random(n)[:, None]
        return a[i] * (1 - r) + b[i] * r * (1 - t) + c[i] * r * t, area.sum() / 2
    (p, area), (q, _) = points(old), points(new)
    out, gap = [], 2.5 * (area / n) ** 0.5  # points are sparse on a large figure
    for whose, x, y in (("original", p, q), ("port", q, p)):
        d = cKDTree(y).query(x, workers=2)[0]
        left = list(np.nonzero(d > limit + gap)[0])
        while left:  # the farthest point and those within 2 mm of it
            top = max(left, key=lambda i: d[i])
            near = {i for i in left if np.linalg.norm(x[i] - x[top]) < 2.0}
            out.append((len(near), d[top], x[top], whose))
            left = [i for i in left if i not in near]
            if len(out) > 60: break
    return sorted(out, key=lambda t: -t[0] * t[1])


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("model")
    p.add_argument("--rev", default="origin/main")
    p.add_argument("--draft", action="store_true")
    p.add_argument("--fdm", action="store_true")
    a = p.parse_args()
    import numpy as np
    from manifold3d import Manifold, Mesh
    with tempfile.TemporaryDirectory() as tmp:
        tar = subprocess.run(["git", "archive", a.rev, "dnd-minis/src"], cwd=ROOT, check=True, stdout=subprocess.PIPE).stdout
        tarfile.open(fileobj=io.BytesIO(tar)).extractall(tmp, filter="data")
        outs = [os.path.join(tmp, f"{i}.npz") for i in range(2)]
        jobs = [start(os.path.join(r, "dnd-minis", "src"), a, o) for r, o in zip((tmp, ROOT), outs)]
        if any([j.wait() for j in jobs]):
            sys.exit("a build failed")
        before, after = ({k[:-2]: Manifold(Mesh(vert_properties=d[k].astype(np.float32), tri_verts=d[k[:-1] + "t"].astype(np.uint32)))
                          for k in d.files if k.endswith(".v")} for d in map(np.load, outs))
    if before.keys() != after.keys():
        sys.exit(f"pieces differ: {', '.join(before)} -> {', '.join(after)}")
    bad = False
    for name, old in before.items():
        new = after[name]
        box = np.abs(np.subtract(old.bounding_box(), new.bounding_box())).max()
        only = {"original": old - new, "port": new - old}
        diff = sum(m.volume() for m in only.values()) / old.volume()
        wrong = bool(box > 0.1 or diff > 0.01)
        bad |= wrong
        print(f"{name}: triangles {old.num_tri()} -> {new.num_tri()}, volume {old.volume():.2f} -> {new.volume():.2f} mm3, "
              f"largest box difference {box:.4f} mm, volume in only one of them {100 * diff:.3f} %")
        places = far(old, new)
        if places:
            print(f"  surfaces apart at {len(places)} places: " + "; ".join(
                f"{d:.2f} mm at " + " ".join(f"{t:.1f}" for t in c) + f" ({k} points, only in the {w})" for k, d, c, w in places[:6]))
        parts = [(q.volume(), where, q.bounding_box()) for where, m in only.items() for q in m.decompose()] if wrong else []
        for volume, where, b in sorted(parts, reverse=True)[:8]:  # where to look for the mistake
            print(f"  only in the {where}: {volume:.2f} mm3 at " + " ".join(f"{x:.1f}..{y:.1f}" for x, y in zip(b[:3], b[3:])))
    return int(bad)


if __name__ == "__main__":
    sys.exit(main())
