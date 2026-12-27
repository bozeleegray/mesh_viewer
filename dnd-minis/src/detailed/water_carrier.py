"""Water Carrier (#1746), Medium NPC, 25 mm base: a bazaar water carrier pouring a cup without setting down the skin.

He stoops under a whole goatskin of water on his back. Its neck comes round under his right arm; the right hand squeezes it, and a
thin stream falls into the brass cup in his left. A thirsty kid stands on its toes beneath the cup for whatever runs over.

Clothes: `Swept` of the Ferryman (#1703) for the loose tunic. The headcloth is a cap with a draped `Swept`-like fall at the back.

Townsfolk NPC; the SRD has no water carrier, so the base carries the Commoner stand-in (HP 4).

Conventions: millimeters, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Water Carrier", "diam": 25.0, "size": "M", "height": 26.0, "color": (150, 128, 96)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "water carrier", "armor": "none",
        "weapons": [], "gear": ["waterskin", "brass cups", "bell", "strap", "water jar"],
        "features": ["headcloth", "loose tunic", "sandals", "short beard", "stream of water", "thirsty goat", "well curb", "wet paving"],
        "pose": "stooped under a full waterskin, pouring a thin stream from its neck into a cup"}
_INFO = {}


def build():
    return rustmodel.build("water_carrier", _INFO)


def measure_height(m):
    """Top of the headcloth above the base top."""
    return _INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/water_carrier.py",
#  "items": [
#   {"id": "detail:water_carrier", "name": "Water Carrier", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/water_carrier.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["headcloth", "loose tunic", "sandals", "short beard", "stream of water", "thirsty goat", "well curb", "wet paving"],
#     "gear": ["bell", "brass cups", "strap", "water jar", "waterskin"],
#     "pose": ["stooped under a full waterskin, pouring a thin stream from its neck into a cup"],
#     "race": ["human"],
#     "role": ["water carrier"]}}
#  ]}
# ///
