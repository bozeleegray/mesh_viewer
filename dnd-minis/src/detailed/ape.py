"""Ape (#1086), Medium beast on a 25 mm base: a gorilla has caught a knight and grooms him.

- Ape: seated on a rock, bent over its work; crest, heavy brow, half-shut eyes on the louse, pouting lips, bare face and
  breast, overlapping locks that run back to the elbow on the forearms, grasping feet. One hand parts the knight's hair,
  the other holds the louse in front of its lips, little finger spread.
- Knight: seated stiffly between its feet in plate, hands on his knees, teeth clenched, eyes rolled up, a drop of sweat.
- Young ape: sits in front with a banana, lost in the knight's helmet.
- Base: earth, two rocks, the shield with a hand of bananas on it, the sword stuck in the ground, broad leaves, grass.

Statistics: name, size and hit points (HP 19) from the SRD 5.1 (Wizards of the Coast, CC-BY-4.0); the SRD 5.2 gives the
same. The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ape", "diam": 25.0, "size": "M", "height": 22.4, "color": (92, 86, 88)}
TAGS = {"category": "monster", "race": "ape", "creature_type": "beast", "role": "groomer", "armor": "none",
        "weapons": ["fist"], "gear": ["knight's helmet", "shield", "sword", "bananas"],
        "features": ["gorilla build", "sagittal crest", "shaggy coat", "seated knight", "louse", "young ape", "broad leaves"],
        "pose": "sitting on a rock, grooming a captive knight and about to eat the louse it has found"}
INFO = {}


def build():
    return rustmodel.build("ape", INFO)  # dnd-models/src/models/ape.rs


def measure_height(m):
    """Top of the crest above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ape.py",
#  "items": [
#   {"id": "detail:ape", "name": "Ape", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.4, "hp": 19, "armor_class": 12, "challenge": 0.5, "stat_block": "Ape (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "jungle"],
#     "features": ["broad leaves", "gorilla build", "louse", "sagittal crest", "seated knight", "shaggy coat", "young ape"],
#     "gear": ["bananas", "knight's helmet", "shield", "sword"],
#     "pose": ["sitting on a rock, grooming a captive knight and about to eat the louse it has found"],
#     "race": ["ape"],
#     "role": ["groomer"],
#     "weapons": ["fist"]}}
#  ]}
# ///
