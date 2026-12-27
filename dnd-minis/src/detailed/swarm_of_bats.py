"""Swarm of Bats, Medium, 25 mm base: a roost bursting off a cave stalagmite, bats streaming outward on
every side and one big bat leading them off the tip.

Detail pass:
- Bats: nine in place of six, each flying outward from the stone, so its spread wings face the viewer from
  every side (they were seen edge-on and read as sticks). Seven climb round the stone in a rising helix.
- Wings: upper arm, forearm, clawed thumb and three jointed fingers standing proud of a cupped membrane with
  a scalloped edge that runs down to the ankle; a tail membrane between the legs.
- Bodies: deep chest, tufted fur in overlapping rows with a ruff, cupped ears, brow, muzzle, nose leaf, eyes
  and a shrieking mouth with fangs (on FDM the mouth is shut).
- Stalagmite: flowstone tiers with drip flutes, a leaning tip and smaller stalagmites at its foot.
- Base (rocky): a guano mound, a skull and a dropped torch, with a bat crawling over the floor on its wrists.

The bats hold on by their hind feet and tail membrane, sunk in the stone, so the swarm is one printable piece.

Engraved HP 22 (SRD 5.1 Swarm of Bats).

Conventions: millimetres, Z up, x > 0 is the left side seen from the front (-Y).
"""
import math

import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Func, Noise3

META = {"name": "Swarm of Bats", "diam": 25.0, "size": "M", "height": 26.0, "color": (134, 120, 112)}
TAGS = {"category": "monster", "race": "bat", "creature_type": "swarm", "role": "swarm",
        "weapons": ["bites"], "gear": ["torch"], "armor": "none",
        "features": ["swarm", "wings", "fangs", "fur", "stalagmite", "skull"], "pose": "bursting off a stalagmite"}
INFO = {}


def stone_r(z, h):
    return 0.75 + 2.0 * np.clip(1 - z / h, 0, 1) ** 0.8 + 2.2 * np.exp(-np.maximum(z, 0) / 1.3)


def stalagmite(x, y, H, h, s, seed):
    """Flowstone column of height h: rounded tiers, each lipping over the next, cut by drip flutes."""
    nz = Noise3(1.6, seed)
    lean = 1.0 if s == 1.0 else 0.0
    tier = 2.5 * (0.6 + 0.4 * s)

    def fn(X, Y, Z):
        z = Z - H
        ax = x + lean * 0.35 * np.sin(z * 0.3)
        ay = y + lean * (0.4 * np.sin(z * 0.22 + 0.6) - 0.2)
        dx, dy = X - ax, Y - ay
        rho = np.sqrt(dx * dx + dy * dy)
        th = np.arctan2(dy, dx)
        n = nz(X, Y, Z)
        ph = np.mod((z + 0.45 * n + 0.35 * np.sin(3 * th + seed)) / tier, 1.0)
        lip = np.where(ph < 0.22, ph / 0.22, (1 - ph) / 0.78)  # swells down each tier, then tucks under
        lip = np.sin(0.5 * math.pi * np.clip(lip, 0, 1))
        flute = np.abs(np.sin(5.5 * th + 1.2 * n + 0.8 * np.sin(z * 0.5)))
        r = s * stone_r(z, h) + s * 0.42 * lip * np.clip((h - z) / 3, 0.2, 1) + 0.24 * s * flute + 0.12 * n
        top = z - h
        return 0.7 * np.maximum(rho - r, 0.0) + 0.7 * np.minimum(rho - r, 0.0) if top.max() < 0 else \
            0.7 * np.where(top > 0, np.sqrt(np.maximum(rho, 0) ** 2 + top ** 2) - r, rho - r)
    m = 6.5 * s
    return Func(fn, (x - m, y - m, H - 0.7), (x + m, y + m, H + h + 1.6))


def build():
    return rustmodel.build("swarm_of_bats", INFO)  # dnd-models/src/models/swarm_of_bats.rs


def measure_height(m):
    """Top of the swarm above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_bats.py",
#  "items": [
#   {"id": "detail:swarm_of_bats", "name": "Swarm of Bats", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/swarm_of_bats.jpg", "hp": 22, "armor_class": 12, "challenge": 0.25, "stat_block": "Swarm of Bats (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["swarm"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "hills", "jungle", "mountain", "shadowfell", "tomb", "underdark", "urban"],
#     "features": ["fangs", "fur", "skull", "stalagmite", "swarm", "wings"],
#     "gear": ["torch"],
#     "pose": ["bursting off a stalagmite"],
#     "race": ["bat"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bites"]}}
#  ]}
# ///
