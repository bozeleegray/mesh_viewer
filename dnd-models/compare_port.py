#!/usr/bin/env python3
"""Compare a model ported to Rust with its Python original: same box, same volume, little volume in only one of them.

    python3 dnd-models/compare_port.py detailed.candy_jelly_bean_swarm [--rev origin/main] [--draft] [--fdm] [--pieces N]
    python3 dnd-models/compare_port.py village.bakery:bakery

Builds MODULE[:FUNCTION] (default function: build) from the working tree and from the revision --rev, which must still
hold the Python version. Exits with 1 if the box differs by more than 0.1 mm or more than 1 % of the volume differs."""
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
module, function, out, quality, fdm = sys.argv[1:]
config.set_mode(quality, fdm == "1")
if module.startswith("village."):
    importlib.import_module("village.buildings")  # first: some village modules import each other
r = getattr(importlib.import_module(module), function)()
r = r if isinstance(r, dict) else {"figure": r}
r = {k: m.to_mesh() for k, m in r.items()}
np.savez(out, **{k + ".v": np.asarray(m.vert_properties)[:, :3] for k, m in r.items()}, **{k + ".t": np.asarray(m.tri_verts) for k, m in r.items()})
"""


def start(src, a, out):
    module, _, function = a.model.partition(":")
    env = {**os.environ, "PYTHONPATH": src, "PYTHONDONTWRITEBYTECODE": "1"}
    return subprocess.Popen([sys.executable, "-c", CHILD, module, function or "build", out, "draft" if a.draft else "print",
                             str(int(a.fdm))], cwd=src, env=env, stdout=subprocess.DEVNULL)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("model")
    p.add_argument("--rev", default="origin/main")
    p.add_argument("--draft", action="store_true")
    p.add_argument("--fdm", action="store_true")
    p.add_argument("--pieces", type=int, default=0, metavar="N", help="also list the N largest differences and the bodies of each version")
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
        diff = ((old - new).volume() + (new - old).volume()) / old.volume()
        bad |= bool(box > 0.1 or diff > 0.01)
        print(f"{name}: triangles {old.num_tri()} -> {new.num_tri()}, volume {old.volume():.2f} -> {new.volume():.2f} mm3, "
              f"largest box difference {box:.4f} mm, volume in only one of them {100 * diff:.3f} %")
        for sign, d in [("-", old - new), ("+", new - old)] if a.pieces else []:
            for q in sorted(d.decompose(), key=lambda q: -q.volume())[:a.pieces]:
                print(f"  {sign} {q.volume():.3f} mm3, box {np.round(q.bounding_box(), 2).tolist()}")
        for q in [old, new] if a.pieces else []:
            print("  bodies, mm3:", [round(x.volume(), 4) for x in q.decompose()][:8])
    return int(bad)


if __name__ == "__main__":
    sys.exit(main())
