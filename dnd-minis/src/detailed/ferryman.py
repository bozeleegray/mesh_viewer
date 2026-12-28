"""Ferryman (#1703), Medium NPC, 25 mm base: a gaunt ferryman leaning on his punt pole, the other hand out for the fare.

His weight hangs on the pole and the back foot; the left foot is set forward on the raft. A wide, ragged reed hat shades a hollow
face with a thin beard. The lantern burns on a bent stick at the front of the raft, and a frog has come aboard without paying.

Clothes: `Swept`, an elliptical profile carried up a leaning centre line, is used twice: a long ragged robe, and a patched cape
over it that is open in front. Raft: planks on two cross logs, lashed with rope, on still water with reeds.

Townsfolk NPC; the SRD has no ferryman, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import numpy as np

from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Ferryman", "diam": 25.0, "size": "M", "height": 28.0, "color": (112, 122, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "ferryman", "armor": "none",
        "weapons": ["hook knife"], "gear": ["punt pole", "coin pouch", "lantern", "raft"],
        "features": ["reed hat", "patched cloak", "bare feet", "thin beard", "frog", "reeds", "still water"],
        "pose": "leaning on a punt pole on his raft, weight on the back foot, open hand held out for the fare"}
INFO = {}

# used by other figures
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])


def V(x, y, z):
    return np.array([x, y, H + z], float)


def D(x, y, z):
    return np.array([x, y, z], float)


def build():
    return rustmodel.build("ferryman", INFO)  # dnd-models/src/models/ferryman.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ferryman.py",
#  "items": [
#   {"id": "detail:ferryman", "name": "Ferryman", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/ferryman.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp", "water"],
#     "features": ["bare feet", "frog", "patched cloak", "reed hat", "reeds", "still water", "thin beard"],
#     "gear": ["coin pouch", "lantern", "punt pole", "raft"],
#     "pose": ["leaning on a punt pole on his raft, weight on the back foot, open hand held out for the fare"],
#     "race": ["human"],
#     "role": ["ferryman"],
#     "weapons": ["hook knife"]}}
#  ]}
# ///
