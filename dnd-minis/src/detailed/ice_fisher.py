"""Ice Fisher (#1701), Medium NPC, 25 mm base: an ice fisher braced against a fish far too big for her short rod.

She has shot up off her stool, which has gone over behind her, and hauls back with both boots dug in. The rod is bent
double toward the hole, where the fish has just broken the surface through a crown of splashing water and split ice.
One mitten is still on; the other was pulled off for the bite and swings from its cord.

Clothes: a fur-trimmed parka (`Swept` from the Ferryman) with a deep hood and ruff, fur boots, slit goggles pushed up.

Townsfolk NPC; the SRD has no ice fisher, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Ice Fisher", "diam": 25.0, "size": "M", "height": 23.6, "color": (126, 146, 160)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "ice fisher", "armor": "none",
        "weapons": ["fish knife"], "gear": ["fishing rod", "ice auger", "stool", "frozen fish"],
        "features": ["parka", "fur ruff", "mittens on a cord", "snow goggles", "hooked fish", "ice hole"],
        "pose": "hauling back on a bent rod as a big fish breaks through the ice hole"}
INFO = {}


def build():
    return rustmodel.build("ice_fisher", INFO)  # dnd-models/src/models/ice_fisher.rs


def measure_height(m):
    """Top of the hood above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ice_fisher.py",
#  "items": [
#   {"id": "detail:ice_fisher", "name": "Ice Fisher", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.6, "preview": "dnd-minis/previews/detail/ice_fisher.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["arctic"],
#     "features": ["fur ruff", "hooked fish", "ice hole", "mittens on a cord", "parka", "snow goggles"],
#     "gear": ["fishing rod", "frozen fish", "ice auger", "stool"],
#     "pose": ["hauling back on a bent rod as a big fish breaks through the ice hole"],
#     "race": ["human"],
#     "role": ["ice fisher"],
#     "weapons": ["fish knife"]}}
#  ]}
# ///
