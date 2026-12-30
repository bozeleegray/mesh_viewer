"""Lizardfolk Sovereign (#1064), Medium, 25 mm base: nobody mentions the wren.

In the middle of the audience a wren has landed on the royal snout. The frog who is received, hat off, pretends not to
have seen it. Crown of stone splinters, the earthen maul at rest on its head, a cattail for a scepter; since the rite
of the elemental earth, crystals grow from the shoulders. Necklace of teeth, loincloth. Base: swamp earth with stones.

Size, hit points 78, armor class 15 and challenge 4 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Lizardfolk Sovereign", "diam": 25.0, "size": "M", "height": 29.6, "color": (86, 118, 104)}
TAGS = {"category": "monster",
        "race": "lizardfolk",
        "creature_type": "elemental",
        "role": "ruler",
        "weapons": ["maul", "bite"],
        "gear": ["crown", "cattail", "necklace", "rope belt"],
        "armor": "none",
        "features": ["loincloth", "scales", "claws", "tail", "crest", "crystals", "wren", "frog"],
        "pose": "standing in state, maul at rest, a wren on the snout"}
INFO = {}


def build():
    return rustmodel.build("lizardfolk_sovereign", INFO)  # dnd-models/src/models/lizardfolk_sovereign.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lizardfolk_sovereign.py",
#  "items": [
#   {"id": "detail:lizardfolk_sovereign", "name": "Lizardfolk Sovereign", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.6, "hp": 78, "armor_class": 15, "challenge": 4.0, "stat_block": "Lizardfolk Sovereign (Monster Manual 2024)", "engraved": "HP 78",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["forest", "swamp"],
#     "features": ["claws", "crest", "crystals", "frog", "loincloth", "scales", "tail", "wren"],
#     "gear": ["cattail", "crown", "necklace", "rope belt"],
#     "pose": ["standing in state, maul at rest, a wren on the snout"],
#     "race": ["lizardfolk"],
#     "role": ["ruler"],
#     "weapons": ["bite", "maul"]}}
#  ]}
# ///
