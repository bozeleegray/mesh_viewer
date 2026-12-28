"""Bridge to the models written in Rust (`dnd-models/` in the repository root). The module of such a figure keeps its
description, META and TAGS, and its build() is `return rustmodel.build("key")`; the builder of a building is `return rustmodel.pieces("key")`. Base
text, validation, tags and previews are the same for both kinds.

Mesh Viewer names itself in DND_MODELS, so its users need no Rust. In the repository, cargo builds the program."""
import json
import os
import subprocess
import tempfile

import numpy as np
from manifold3d import Error, Manifold, Mesh

import cloud

from . import config

BUILT = set()  # keys of the Rust models built by this program

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))


def _program():
    cloud.no_builds()
    if os.environ.get("DND_MODELS"):
        return [os.environ["DND_MODELS"], "--dnd-model"]
    manifest = os.path.join(ROOT, "dnd-models", "Cargo.toml")
    if not os.path.isfile(manifest):
        raise RuntimeError("this figure is modeled in Rust: build it with Mesh Viewer or in its repository (dnd-models/)")
    return ["cargo", "run", "--release", "--quiet", "--manifest-path", manifest, "--"]


def pieces(key, info=None):
    """{piece name: solid} of a Rust model in the current quality and print target: what a village builder returns.
    info: dict that takes the model's numbers."""
    BUILT.add(key)
    with tempfile.TemporaryDirectory() as tmp:
        out = os.path.join(tmp, "mesh")
        cmd = _program() + ["build", key, "--out", out]
        cmd += ["--draft"] * (config.QUALITY == "draft") + ["--fdm"] * config.FDM
        r = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf-8", errors="replace")
        if r.returncode or not os.path.isfile(out):
            raise RuntimeError(r.stderr.strip() or f"{key}: the Rust model program wrote nothing")
        with open(out, "rb") as f:
            data = f.read()
    if info is not None:
        info.update(json.loads(r.stdout.strip().splitlines()[-1]))
    solids, at = {}, 0

    def take(kind, n):
        nonlocal at
        a = np.frombuffer(data, kind, n, at)
        at += a.nbytes
        return a
    while at < len(data):  # format: `write` in dnd-models/src/mesh.rs
        name = take("u1", int(take("<u4", 1)[0])).tobytes().decode()
        nv, nt = (int(n) for n in take("<u4", 2))
        verts, tris = take("<f4", 3 * nv).reshape(-1, 3), take("<u4", 3 * nt).reshape(-1, 3)
        m = Manifold(Mesh(vert_properties=verts.astype(np.float32), tri_verts=tris.astype(np.uint32)))
        if m.status() != Error.NoError:
            raise RuntimeError(f"{key} {name}: {m.status()}")
        solids[name] = m
    return solids


def hero_key(race, cls):
    """Key of the Rust model of a race and class (`heroes::PREFIX`): another figure can have the name without prefix."""
    return f"hero-{race.KEY}_{cls.KEY}"


def preview_dir(previews, folder, key):
    """Where the preview sheet of `key` goes: a Rust model's is only for looking at (git-ignored), because Mesh Viewer
    draws its own."""
    return os.path.join(previews, "rust" if key in BUILT else folder)


def build(key, info=None):
    """The one solid of a figure."""
    solid, = pieces(key, info).values()
    return solid
