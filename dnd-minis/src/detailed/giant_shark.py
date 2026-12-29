"""Giant Shark (#1093), Huge beast on the 50 mm base of the other Huge figures: fetch. A merfolk child threw a stick; the shark brought a
fishing boat instead, with the fisherman and his cat still in it.

- Shark: upright out of the water, one form along a bent backbone; gill slits, rough back over a smooth belly, a notched back fin, the end
  of a harpoon, scars on the snout. It looks down at the child with big round eyes and raised brows, breast fins held up like begging
  paws, the tail fin wagging out of the water. A collar of rope with a brass tag.
- Boat: lapped planks, thwarts, stem and stern posts, held crosswise in two rows of teeth; one plank has sprung.
- Fisherman: sou'wester, beard, mouth wide open, both arms round his oar.
- Cat: sits at the other end with the catch in its mouth and sees no reason for a fuss.
- Child: on a rock, scaly tail in the water, a starfish in its hair, one fist on its hip; it points at the shark: drop it.
- Base: water with a swell and rings; the stick floats in front, with a twig and a leaf.

Statistics: name, size and hit points (HP 126) from the SRD 5.1 (Wizards of the Coast, CC-BY-4.0); the SRD 5.2 gives 92. The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Shark", "diam": 50.0, "size": "L", "height": 36.8, "color": (98, 116, 134)}
TAGS = {"category": "monster", "race": "shark", "creature_type": "beast", "role": "predator", "armor": "none",
        "weapons": ["bite"], "gear": ["fishing boat", "oar", "rope collar", "stick"],
        "features": ["teeth", "fins", "gill slits", "fisherman", "cat", "merfolk child", "harpoon"],
        "pose": "begging upright in the water, a fishing boat in its jaws instead of the stick"}
INFO = {}


def build():
    return rustmodel.build("giant_shark", INFO)  # dnd-models/src/models/giant_shark.rs


def measure_height(m):
    """Top of the shark's head above the base top (brows and passengers excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_shark.py",
#  "items": [
#   {"id": "detail:giant_shark", "name": "Giant Shark", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.8, "hp": 126, "armor_class": 13, "challenge": 5.0, "stat_block": "Giant Shark (SRD 5.1)", "engraved": "HP 126",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "ocean", "water"],
#     "features": ["cat", "fins", "fisherman", "gill slits", "harpoon", "merfolk child", "teeth"],
#     "gear": ["fishing boat", "oar", "rope collar", "stick"],
#     "pose": ["begging upright in the water, a fishing boat in its jaws instead of the stick"],
#     "race": ["shark"],
#     "role": ["predator"],
#     "weapons": ["bite"]}}
#  ]}
# ///
