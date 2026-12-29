"""Yara-ma-yha-who, Small, 25 mm base: the little red man like a frog of Aboriginal folklore in southeastern
Australia, as David Unaipon told of him: he waits in a fig tree, drops on travelers who rest under it, holds
them with the suckers of his hands and feet, swallows them whole with his toothless mouth and later brings them
up again, a little shorter and redder. He sits on a root of his fig tree, one hand on his full belly, the other
raised in greeting; of the traveler only the boots still show.

- Very big head with a wide, toothless mouth and bulging eyes; round body with someone's knees and elbows
  showing from inside; thin limbs with a sucker on every finger and toe.
- The traveler's hat and rolled blanket lie before him.

Base: a fig tree with aerial roots, leaves and fruit, and a thick root as a seat, on trodden earth.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yara-ma-yha-who", "diam": 25.0, "size": "S", "height": 21.0, "color": (170, 48, 36)}
TAGS = {"category": "monster",
        "race": "yara-ma-yha-who",
        "creature_type": "fey",
        "role": "tree-dwelling ambush predator",
        "weapons": ["suckers", "swallow"],
        "gear": [],
        "armor": "none",
        "features": ["very big head", "toothless mouth", "suckers", "boots in the mouth", "fig tree", "hat", "bedroll"],
        "pose": "seated on a root, one hand on the belly, the other raised"}
INFO = {}


def build():
    return rustmodel.build("yara_ma_yha_who", INFO)  # dnd-models/src/models/yara_ma_yha_who.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yara_ma_yha_who.py",
#  "items": [
#   {"id": "detail:yara_ma_yha_who", "name": "Yara-ma-yha-who", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "jungle"],
#     "features": ["bedroll", "boots in the mouth", "fig tree", "hat", "suckers", "toothless mouth", "very big head"],
#     "origin": ["australian"],
#     "pose": ["seated on a root, one hand on the belly, the other raised"],
#     "race": ["yara-ma-yha-who"],
#     "role": ["tree-dwelling ambush predator"],
#     "weapons": ["suckers", "swallow"]}}
#  ]}
# ///
