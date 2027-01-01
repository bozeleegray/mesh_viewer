#!/usr/bin/env python3
"""Compare a model with its version in an older commit, in Python or in Rust: same box, same volume, little volume in only
one of them, no place where the surfaces are far apart. For ports, and for changes of a kit that must not change its models.

    python3 dnd-models/compare_port.py detailed.candy_jelly_bean_swarm [--rev origin/main] [--draft] [--fdm]
    python3 dnd-models/compare_port.py village.bakery:bakery
    python3 dnd-models/compare_port.py heroes:elf_wizard
    python3 dnd-models/compare_port.py catalog:wolf          (a baseline figure, by its key in catalog.py)
    python3 dnd-models/compare_port.py detailed.lamia detailed.spy --rev e6a97b8       (several, against an older kit)

Builds MODULE[:FUNCTION] (default function: build), or the hero RACE_CLASS, from the working tree and from the revision
--rev. To check a port, that revision must still hold the Python version. If it holds the model in Rust, cargo compiles the
crate of that revision once; its files and the compiled program stay in target/compare/ (delete it when done). Exits with 1 if the box differs by more than 0.1 mm or more than 1 % of the volume differs,
and lists the largest differences.

One percent of the volume can hide a missing limb on a large base. The program therefore also lists the places where the
surface of one is more than FAR mm from the surface of the other. They do not fail the comparison, because some ports
differ on purpose (fur scattered by another routine): look at each of them."""
import argparse
import io
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile

FAR = 0.25  # mm
POINTS = 400_000  # on each surface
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
elif module == "heroes":
    import build_heroes
    from heroes import compose
    build = lambda: compose.build(*build_heroes.load(function)[2:])[0]
else:
    build = getattr(importlib.import_module(module), function)
r = build()
r = r if isinstance(r, dict) else {"figure": r}
r = {k: m.to_mesh() for k, m in r.items()}
np.savez(out, **{k + ".v": np.asarray(m.vert_properties)[:, :3] for k, m in r.items()}, **{k + ".t": np.asarray(m.tri_verts) for k, m in r.items()})
"""


# What the models of a revision are built from: the Python sources, the crate, and the files the crate takes in. Cargo also wants
# to see the workspace.
SOURCES = ["dnd-minis/src", "dnd-minis/stl-export/fonts", "dnd-maps/src", "dnd-models", "Cargo.toml", "Cargo.lock", "build.rs", "src"]


def checkout(rev):
    """Folder with the SOURCES of the revision. Each has its own, so that cargo compiles it only once."""
    def git(*args):
        return subprocess.run(["git", *args], cwd=ROOT, check=True, stdout=subprocess.PIPE).stdout
    sha = git("rev-parse", "--verify", rev + "^{commit}").decode().strip()
    store = os.path.join(ROOT, "target", "compare")
    tree = os.path.join(store, sha)
    if not os.path.isdir(tree):
        os.makedirs(store, exist_ok=True)
        there = git("ls-tree", "--name-only", sha, *SOURCES).decode().split()  # the oldest revisions have no crate
        tmp = tempfile.mkdtemp(dir=store)
        try:
            tarfile.open(fileobj=io.BytesIO(git("archive", sha, *there))).extractall(tmp, filter="data")
            os.rename(tmp, tree)
        except OSError:
            if not os.path.isdir(tree):  # else another comparison was faster
                raise
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    return tree


def start(tree, a, model, out):
    src = os.path.join(tree, "dnd-minis", "src")
    module, _, function = model.partition(":")
    env = {**os.environ, "PYTHONPATH": src, "PYTHONDONTWRITEBYTECODE": "1"}
    env.pop("DND_MODELS", None)  # one program for both trees would compare the model with itself
    if tree != ROOT:
        env["CARGO_TARGET_DIR"] = os.path.join(ROOT, "target", "compare", "target")
    return subprocess.Popen([sys.executable, "-c", CHILD, module, function or "build", out, "draft" if a.draft else "print",
                             str(int(a.fdm))], cwd=src, env=env, stdout=subprocess.DEVNULL)


def sample(m, seed):
    """POINTS random points on the surface of `m`, the triangle of each, and all triangles."""
    import numpy as np
    mesh = m.to_mesh()
    tri = np.asarray(mesh.vert_properties)[:, :3].astype(float)[np.asarray(mesh.tri_verts)]
    a, b, c = tri[:, 0], tri[:, 1], tri[:, 2]
    area = np.linalg.norm(np.cross(b - a, c - a), axis=1)
    rng = np.random.default_rng(seed)
    at = rng.choice(len(tri), POINTS, p=area / area.sum())
    r, t = np.sqrt(rng.random((POINTS, 1))), rng.random((POINTS, 1))
    return a[at] * (1 - r) + b[at] * r * (1 - t) + c[at] * r * t, at, tri


def far_places(m, other):
    """[(points, greatest distance, box)]: where the surface of `m` is more than FAR from the surface of `other`,
    the places with the most points first."""
    import numpy as np
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components
    from scipy.spatial import cKDTree
    from trimesh.triangles import closest_point
    points, _, _ = sample(m, 0)
    near, at, tri = sample(other, 1)
    tree = cKDTree(near)
    dist, _ = tree.query(points, workers=-1)
    points = points[dist > FAR]
    if not len(points):
        return []
    # The distance to the nearest sample is too long where the samples are sparse: measure to the triangles near by.
    dist = []
    for part in np.array_split(points, len(points) // 20_000 + 1):
        ids = tree.query(part, k=12, workers=-1)[1]
        on = closest_point(tri[at[ids.ravel()]], np.repeat(part, ids.shape[1], axis=0))
        dist.append(np.linalg.norm(on.reshape(*ids.shape, 3) - part[:, None], axis=2).min(axis=1))
    dist = np.concatenate(dist)
    points, dist = points[dist > FAR], dist[dist > FAR]
    if not len(points):
        return []
    cells, cell = np.unique(np.floor(points / 0.5).astype(int), axis=0, return_inverse=True)  # touching cells: one place
    pairs = cKDTree(cells).query_pairs(1.0, p=np.inf, output_type="ndarray")
    links = coo_matrix((np.ones(len(pairs)), pairs.T), shape=(len(cells),) * 2)
    place = connected_components(links, directed=False)[1][cell.ravel()]
    found = [(int((place == i).sum()), dist[place == i].max(), (*points[place == i].min(0), *points[place == i].max(0)))
             for i in range(place.max() + 1)]
    return sorted(found, reverse=True)


def span(b):
    return " ".join(f"{x:.1f}..{y:.1f}" for x, y in zip(b[:3], b[3:]))


def compare(a, model):
    """Build both versions of the model and print the differences. True if they are too large."""
    import numpy as np
    from manifold3d import Manifold, Mesh
    with tempfile.TemporaryDirectory() as tmp:
        outs = [os.path.join(tmp, f"{i}.npz") for i in range(2)]
        old = checkout(a.rev)
        jobs = [start(old, a, model, outs[0])]
        if os.path.isdir(os.path.join(old, "dnd-models")):
            jobs[0].wait()  # cargo may compile the crate twice: one after the other, for the memory
        jobs.append(start(ROOT, a, model, outs[1]))
        if any([j.wait() for j in jobs]):
            print(f"{model}: a build failed")
            return True
        before, after = ({k[:-2]: Manifold(Mesh(vert_properties=d[k].astype(np.float32), tri_verts=d[k[:-1] + "t"].astype(np.uint32)))
                          for k in d.files if k.endswith(".v")} for d in map(np.load, outs))
    if before.keys() != after.keys():
        print(f"{model}: pieces differ: {', '.join(before)} -> {', '.join(after)}")
        return True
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
        parts = [(q.volume(), where, q.bounding_box()) for where, m in only.items() for q in m.decompose()] if wrong else []
        for volume, where, b in sorted(parts, reverse=True)[:8]:  # where to look for the mistake
            print(f"  only in the {where}: {volume:.2f} mm3 at {span(b)}")
        for where, places in (("original", far_places(old, new)), ("port", far_places(new, old))):
            for n, d, b in places[:5]:
                print(f"  far apart, surface of the {where}: up to {d:.2f} mm at {span(b)} ({n} of {POINTS} points)")
            if len(places) > 5:
                print(f"  far apart, surface of the {where}: {len(places) - 5} smaller places")
    return bad


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("model", nargs="+")
    p.add_argument("--rev", default="origin/main")
    p.add_argument("--draft", action="store_true")
    p.add_argument("--fdm", action="store_true")
    a = p.parse_args()
    sys.path.insert(0, os.path.join(ROOT, "dnd-minis", "src"))
    import cloud
    cloud.no_builds()
    bad = False
    for model in a.model:
        if len(a.model) > 1:
            print(model)
        bad |= compare(a, model)
    return int(bad)


if __name__ == "__main__":
    sys.exit(main())
