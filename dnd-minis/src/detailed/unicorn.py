"""Unicorn, Large, 50 mm base: a proud white unicorn stepping through a woodland glade, its left foreleg
raised and its head held high, the long spiral horn pointing forward. It has a flowing mane, a goat-like
tuft of beard, a lion's tasselled tail and cloven hooves.

Body on the Horse kit (`horse.horse_ops`) with the left foreleg raised and the neck carried high.

Detail pass:
- Horn: one fluted, tapering spiral (a two-start twist cut into the cone itself), half as long again as the
  old cone with a ridge wound round it.
- Mane: locks of three wavy strands each that root along the crest and lie down the side of the neck, every
  point laid on the neck's surface, most to the left and a few to the right; a forelock parted round the horn.
- Tail: a lion's, smooth and slim, curving down to a full brush of wavy strands. Goat's beard of five strands.
- Hooves: deeper clefts, the raised one with a flat sole, and feathering at every fetlock.
- Head and body: leaf-shaped, cupped ears; the loin and belly filled so the barrel has no ledge under it.
- Base: a fallen log with bark ridges, end grain, a snapped limb and moss; ferns; daisies and toadstools.

Base (earth): a woodland glade.

Engraved HP 67 (SRD 5.1 Unicorn).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import rustmodel
from detailed.undead import Tube

META = {"name": "Unicorn", "diam": 50.0, "size": "L", "height": 34.0, "color": (232, 230, 222)}
TAGS = {"category": "monster", "race": "unicorn", "creature_type": "celestial", "role": "guardian",
        "weapons": ["horn", "hooves"], "gear": [], "armor": "none",
        "features": ["spiral horn", "flowing mane", "goat beard", "lion tail", "cloven hooves", "horse", "feathered fetlocks"],
        "pose": "stepping, foreleg raised, head high"}
INFO = {}


# Parts that the kelpie, the hippocampus and the onamazu still build in Python.
def _curve(pts, n=5):
    """Catmull-Rom through pts, n steps a span."""
    P = np.asarray(pts, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1:i + 3]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    return np.array(out + [P[-1]])


def _tube(pts, r0, r1, n=5, belly=0.0):
    Q = _curve(pts, n)
    t = np.linspace(0, 1, len(Q))
    return Tube(Q, r0 + (r1 - r0) * t + belly * np.sin(math.pi * t), exact=True)


def build():
    return rustmodel.build("unicorn", INFO)  # dnd-models/src/models/unicorn.rs


def measure_height(m):
    """Top of the poll above the base top (horn excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/unicorn.py",
#  "items": [
#   {"id": "detail:unicorn", "name": "Unicorn", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "hp": 67, "armor_class": 12, "challenge": 5.0, "stat_block": "Unicorn (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["feywild", "forest", "jungle"],
#     "features": ["cloven hooves", "feathered fetlocks", "flowing mane", "goat beard", "horse", "lion tail", "spiral horn"],
#     "immunity": ["poison"],
#     "origin": ["greek", "roman"],
#     "pose": ["stepping, foreleg raised, head high"],
#     "race": ["unicorn"],
#     "role": ["guardian"],
#     "weapons": ["hooves", "horn"]}}
#  ]}
# ///
