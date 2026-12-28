"""Manananggal, Medium, 25 mm base: the self-segmenting night vampire of Philippine (Visayan) folklore. By night she
parts at the waist; the upper half grows bat wings and flies off to hunt, and the lower half is left standing where
it was, helpless until dawn.

Detail pass, sculpted from scratch:
- Upper half: swooping forward off her own hips, in a torn blouse with puffed sleeves. One clawed hand is raised to
  strike, the other gropes below. Below the ragged hem hang the wound, a trailing spine and loops of gut.
- Head: jaw dropped wide on long fangs, bulging eyes under a scowl, pointed ears, a long thin tongue curling down,
  and hair streaming back between the wings in separate locks.
- Wings: arm, wrist and three fingers with a thumb claw, billowing membranes with tension ridges, scalloped and notched
  trailing edges.
- Lower half: bare feet in mid-step under a checked wrap skirt (tapis) with a folded-over edge and a knotted sash; a
  hollow stump with a torn rim, the end of the spine standing in it and a loop of gut slipping down the skirt.
- Base: the edge of a banana grove: a young plant with split leaves, and what the villagers brought against her: a
  clay pot of salt, tipped over before it reached the stump, and a string of garlic.
The spine and the gut join the two halves, so the model prints as one body. In FDM the fingers, locks, membranes and
leaves are thicker, and the check of the skirt is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import rustmodel
from detailed.canine import _n
from detailed.membrane import Slab

META = {"name": "Manananggal", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 98, 96)}
TAGS = {"category": "monster", "race": "manananggal", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["claws", "tongue"], "gear": ["wrap skirt", "torn blouse"], "armor": "none",
        "features": ["bat wings", "severed torso", "entrails", "long hair", "long tongue", "standing lower half",
                     "banana plant", "salt pot", "garlic"],
        "pose": "swooping off her own severed legs, wings raised, claws reaching"}
INFO = {}


def _sheet(a, b, t, edge, sag, nu=14, nv=24):
    """Wing membrane between the fingers a and b (u -> point, both from the wrist); edge(v) is the u at which it ends,
    so the scallops and tears are part of the outline and keep the full thickness. Returns its ops and its surface."""
    n = _n(np.cross(a(0.6) - a(0), b(0.6) - a(0)))
    n = n if n[1] > 0 else -n

    def at(u, v):
        return (1 - v) * a(u) + v * b(u) + n * sag * math.sin(math.pi * v) * math.sin(0.5 * math.pi * min(1.0, u * 1.3))
    Q = [[at(edge(j / nv) * i / nu, j / nv) for j in range(nv + 1)] for i in range(nu + 1)]
    ops = []
    for i in range(nu):
        for j in range(nv):
            for tri in ((Q[i][j], Q[i + 1][j], Q[i + 1][j + 1]), (Q[i][j], Q[i + 1][j + 1], Q[i][j + 1])):
                if np.linalg.norm(np.cross(tri[1] - tri[0], tri[2] - tri[0])) > 1e-4:
                    ops.append(("add", Slab(*tri, t), 0.015))
    return ops, at


def build():
    return rustmodel.build("manananggal", INFO)  # dnd-models/src/models/manananggal.rs


def measure_height(m):
    """Crown of the flying head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/manananggal.py",
#  "items": [
#   {"id": "detail:manananggal", "name": "Manananggal", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["grassland"],
#     "features": ["banana plant", "bat wings", "entrails", "garlic", "long hair", "long tongue", "salt pot", "severed torso", "standing lower half"],
#     "gear": ["torn blouse", "wrap skirt"],
#     "origin": ["philippine"],
#     "pose": ["swooping off her own severed legs, wings raised, claws reaching"],
#     "race": ["manananggal"],
#     "role": ["predator"],
#     "weapons": ["claws", "tongue"]}}
#  ]}
# ///
