"""Octopus (#1093), Small, 25 mm base: an octopus that has moved into a sunken strongbox and will not share it.

It bulges out of the open chest with its mantle slumped against the lid and somebody's crown on top. One arm has wound itself
round a dagger, one lifts a goblet, two hang over the front of the chest, one holds down a crab by the claw, one rounds the
corner of the chest and one hooks over the lid; the eighth is out of sight in the hoard.

Arms: `Arm` is a spline with a sucker-side normal at every control point; `curl` and `coil` append a spiral tip or turns round a
handle, and the suckers follow the normals. Chest: a shell of planks with iron bands, filled with coins.

Engraved HP 3 (SRD 5.1 Octopus). The size is the one listed in SRD 5.1 (Small).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. V(x, y, z) takes z above the base top.
"""
from manifold3d import ManifoldError
import numpy as np

from detailkit import rustmodel
from detailkit.bases import base_dims, bevel_base

META = {"name": "Octopus", "diam": 25.0, "size": "S", "height": 18.5, "color": (176, 104, 92)}
TAGS = {"category": "monster", "race": "octopus", "creature_type": "beast", "role": "hoarder", "armor": "none",
        "weapons": ["dagger"], "gear": ["strongbox", "crown", "goblet", "coins", "padlock"],
        "features": ["tentacles", "suckers", "slit pupils", "papillae", "crab", "starfish", "kelp"],
        "pose": "bulging out of a sunken strongbox, crowned, a dagger and a goblet held up, one arm pinning a crab"}
INFO = {}


def build():
    return rustmodel.build("octopus", INFO)  # dnd-models/src/models/octopus.rs


# used by other Python models
H = base_dims(META["diam"])[1]


def local(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return tuple(sum(L.R[i, k] * d[i] for i in range(3)) for k in range(3))


def finish(f, diam):
    """Trim the field to the base, fill its voids, mesh it and set it on a bevelled base. A field value that falls exactly on zero
    can leave marching cubes with a non-manifold edge; the surface is then moved by 0.4 micron and meshed again."""
    R, _, R_top = base_dims(diam)
    X, Y, Z = f.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), rim).astype(np.float32)
    f.fill_voids()
    for i in range(6):
        try:
            m = f.to_manifold()
            break
        except ManifoldError:
            if i == 5:
                raise
            f.d += 4e-4
    out = bevel_base(diam) + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the crown above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/octopus.py",
#  "items": [
#   {"id": "detail:octopus", "name": "Octopus", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.5, "preview": "dnd-minis/previews/detail/octopus.jpg", "hp": 3, "armor_class": 12, "challenge": 0.0, "stat_block": "Octopus (SRD 5.1)", "engraved": "HP 3",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["water"],
#     "features": ["crab", "kelp", "papillae", "slit pupils", "starfish", "suckers", "tentacles"],
#     "gear": ["coins", "crown", "goblet", "padlock", "strongbox"],
#     "pose": ["bulging out of a sunken strongbox, crowned, a dagger and a goblet held up, one arm pinning a crab"],
#     "race": ["octopus"],
#     "role": ["hoarder"],
#     "weapons": ["dagger"]}}
#  ]}
# ///
