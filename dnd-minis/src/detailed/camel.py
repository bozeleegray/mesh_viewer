"""Camel (#1087), Large beast on a 50 mm base: the last straw. A dromedary under far too much baggage turns its head round to look at the
jerboa that stands on its hump and is about to add one more straw.

- Camel: long neck down out of the breast, up and round to the left; heavy lids with lashes, split upper lip, hanging lower lip; shaggy
  throat, woolly crown on the hump, callused knees, broad pads with two toes. Halter with a tassel, collar with a bell, breeching.
- Load: striped blanket with the hump through it; a rolled carpet over two saddlebags on the left, a treasure chest over two sacks of
  grain on the right, two ropes over it all.
- Jerboas: one on the hump, the straw over its head in both hands; two in the queue, one straw stood up like a pike, one over the shoulder.
- Ground: rippled sand with the camel's track, the straw heap, and the bones of the camel before, the straw still on its back; stones, grass.

Statistics: name, size and hit points (HP 15) from the SRD 5.1 (Wizards of the Coast, CC-BY-4.0); the SRD 5.2 gives 17. The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Camel", "diam": 50.0, "size": "L", "height": 27.7, "color": (190, 152, 104)}
TAGS = {"category": "monster", "race": "camel", "creature_type": "beast", "role": "mount", "armor": "none",
        "weapons": ["bite"], "gear": ["halter", "bell", "carpet", "saddlebag", "chest", "sack"],
        "features": ["hump", "shaggy throat", "jerboa", "straw", "straw heap", "skeleton"],
        "pose": "standing under its load, head turned back to a jerboa on its hump that holds up the last straw"}
INFO = {}


def build():
    return rustmodel.build("camel", INFO)  # dnd-models/src/models/camel.rs


def measure_height(m):
    """Top of the head between the ears above the base top (ears and the jerboa on the hump excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/camel.py",
#  "items": [
#   {"id": "detail:camel", "name": "Camel", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.7, "hp": 15, "armor_class": 9, "challenge": 0.125, "stat_block": "Camel (SRD 5.1)", "engraved": "HP 15",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["hump", "jerboa", "shaggy throat", "skeleton", "straw", "straw heap"],
#     "gear": ["bell", "carpet", "chest", "halter", "sack", "saddlebag"],
#     "pose": ["standing under its load, head turned back to a jerboa on its hump that holds up the last straw"],
#     "race": ["camel"],
#     "role": ["mount"],
#     "weapons": ["bite"]}}
#  ]}
# ///
