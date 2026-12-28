"""Faerie Dragon, Tiny, 25 mm base: a cat-sized, playful little dragon perched with its forefeet up on a
mossy stone in a fairy ring, neck raised in a curious S-curve and head cocked, a pair of broad butterfly
wings spread in a V behind it, and its long tail curling round the base to a leaf-shaped tip.

Built from the Pseudodragon (spine-swept trunk, scale pass, dorsal fins, imp-kit limbs, dragon head with
horns and frills), reworked: the bat wings are replaced by butterfly wings, and the stinger by a flat
leaf-shaped tail tip. Wings: on each side a broad forewing and a smaller, rounder hindwing, each a flat
plate of even thickness (an ellipse in its plane, so the edge stays printable), with raised veins
radiating from the root, a thickened leading edge and an eye-spot ring on the forewing.

Base (rocky): the stone under the forefeet, a ring of toadstools around it (a fairy ring), two small
five-petalled flowers and pebbles.

Engraved HP 14 (SRD 5.1 Faerie Dragon).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Func

META = {"name": "Faerie Dragon", "diam": 25.0, "size": "S", "height": 15.0, "color": (120, 110, 168)}
TAGS = {"category": "monster", "race": "faerie dragon", "creature_type": "dragon", "role": "trickster",
        "weapons": [], "gear": ["stone", "toadstools", "flowers"], "armor": "none",
        "features": ["butterfly wings", "scales", "horns", "frill", "claws", "fangs", "tail", "spines", "digitigrade"],
        "pose": "perched, forefeet on a stone, wings spread"}
INFO = {}


class _FlatEllipse(Func):
    """Flat elliptical plate of even half-thickness t in the plane (u, v) through c, normal n."""

    def __init__(self, c, u, v, n, a, b, t):
        c, u, v, n = (np.asarray(q, float) for q in (c, u, v, n))
        r = min(a, b)

        def fn(X, Y, Z):
            px, py, pz = X - c[0], Y - c[1], Z - c[2]
            uu = px * u[0] + py * u[1] + pz * u[2]
            vv = px * v[0] + py * v[1] + pz * v[2]
            ww = px * n[0] + py * n[1] + pz * n[2]
            e = (np.sqrt((uu / a) ** 2 + (vv / b) ** 2) - 1.0) * r
            return np.maximum(e, np.abs(ww) - t)
        m = max(a, b) + t + 0.2
        super().__init__(fn, c - m, c + m)


def build():
    return rustmodel.build("faerie_dragon", INFO)  # dnd-models/src/models/faerie_dragon.rs


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/faerie_dragon.py",
#  "items": [
#   {"id": "detail:faerie_dragon", "name": "Faerie Dragon", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "hp": 14, "armor_class": 15, "challenge": 2.0, "stat_block": "Faerie Dragon (Monster Manual 2014)", "engraved": "HP 14",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "forest"],
#     "features": ["butterfly wings", "claws", "digitigrade", "fangs", "frill", "horns", "scales", "spines", "tail"],
#     "gear": ["flowers", "stone", "toadstools"],
#     "pose": ["perched, forefeet on a stone, wings spread"],
#     "race": ["faerie dragon"],
#     "role": ["trickster"]}}
#  ]}
# ///
