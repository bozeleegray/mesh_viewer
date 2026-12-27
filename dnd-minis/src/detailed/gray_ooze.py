"""Gray Ooze, Medium, 25 mm base: a low, slick sheet of stone-gray slime oozing up out of a split in the
cobbles, so like wet rock that only its movement gives it away, rearing one thick pseudopod to strike.
A corroded breastplate and a rust-eaten sword lie half dissolved in the slick, pitted through.

Detail pass:
- Slick: one solid sheet with a rounded, lobed edge that runs down to the stones. The old one was a lens hovering
  at plate level, so it broke up into holes between the cobbles.
- Body: slow, sagging folds run down the mound and round its foot; the stone crust is kept to patches on top,
  as camouflage. Blisters, two burst craters.
- Pseudopod: a tapering column with a hooked, bulbous tip, trailing ropes of slime; a second, smaller one is
  just rising behind.
- Victims: a real breastplate (waisted, keeled, rolled rims, neck and arm openings), eaten into ragged holes and
  leaning on the mound; a skull half sunk in the front; a sword stuck upright in the slick, its blade notched.

Base (cobblestone): cobbles split by a crack the ooze wells out of, with corroded, pitted cobbles around it.

Engraved HP 22 (SRD 5.1 Gray Ooze).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import rustmodel
from detailed.undead import Tube

META = {"name": "Gray Ooze", "diam": 25.0, "size": "M", "height": 12.0, "color": (128, 130, 132)}
TAGS = {"category": "monster", "race": "gray ooze", "creature_type": "ooze", "role": "lurker",
        "weapons": ["pseudopod", "acid"], "gear": ["corroded breastplate", "corroded sword", "skull"], "armor": "none",
        "features": ["amoeboid", "stone camouflage", "pseudopod", "blisters"], "pose": "welling from a crack, pseudopod rearing"}
INFO = {}


def _curve(pts, n=6):
    P = np.asarray(pts, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1:i + 3]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    return np.array(out + [P[-1]])


def _limb(pts, rs, n=6):
    Q = _curve(pts, n)
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def build():
    return rustmodel.build("gray_ooze", INFO)  # dnd-models/src/models/gray_ooze.rs


def measure_height(m):
    """Top of the mound above the base top (pseudopod excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gray_ooze.py",
#  "items": [
#   {"id": "detail:gray_ooze", "name": "Gray Ooze", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/gray_ooze.jpg", "hp": 22, "armor_class": 8, "challenge": 0.5, "stat_block": "Gray Ooze (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid", "bludgeoning"],
#     "environment": ["caves", "mountain", "plane-of-earth", "ruins", "sewer", "underdark", "water"],
#     "features": ["amoeboid", "blisters", "pseudopod", "stone camouflage"],
#     "gear": ["corroded breastplate", "corroded sword", "skull"],
#     "pose": ["welling from a crack, pseudopod rearing"],
#     "race": ["gray ooze"],
#     "resistance": ["acid", "cold", "fire"],
#     "role": ["lurker"],
#     "weapons": ["acid", "pseudopod"]}}
#  ]}
# ///
