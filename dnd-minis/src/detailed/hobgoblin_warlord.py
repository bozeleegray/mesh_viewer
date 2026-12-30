"""Hobgoblin Warlord (#1060), Medium, 25 mm base: appearances matter.

He points out the next country with his sword and takes three arrows on the shield without a look. A goblin on its knees goes on polishing
his right boot, because the last one stopped.

Hobgoblin in a horned helmet with a brush of horsehair; full plate with spikes on shoulders and elbows, a round shield with the sign of
the legion, nine javelins fanned out in the case on his back. Base: trodden earth with a fallen banner and a tin of polish.

Size, hit points 112, armor class 20 and challenge 6 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD
5.1 or 5.2. Longsword, Shield, Plate Armor and nine Javelins are the gear of the stat block; the arrows in the shield stand for Parry.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hobgoblin Warlord", "diam": 25.0, "size": "M", "height": 33.4, "color": (146, 92, 78)}
TAGS = {"category": "monster",
        "race": "hobgoblin",
        "creature_type": "fey",
        "role": "warlord",
        "weapons": ["longsword", "javelins"],
        "gear": ["round shield", "javelin case", "fallen banner", "polish tin"],
        "armor": "plate",
        "features": ["horned helmet", "horsehair crest", "tusks", "pointed ears", "goblin squire"],
        "pose": "sword raised, shield with arrows in it, a goblin polishing one boot"}
INFO = {}


def build():
    return rustmodel.build("hobgoblin_warlord", INFO)  # dnd-models/src/models/hobgoblin_warlord.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hobgoblin_warlord.py",
#  "items": [
#   {"id": "detail:hobgoblin_warlord", "name": "Hobgoblin Warlord", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.4, "hp": 112, "armor_class": 20, "challenge": 6.0, "stat_block": "Hobgoblin Warlord (Monster Manual 2024)", "engraved": "HP 112",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["fey"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["desert", "forest", "grassland", "hills", "mountain", "underdark"],
#     "features": ["goblin squire", "horned helmet", "horsehair crest", "pointed ears", "tusks"],
#     "gear": ["fallen banner", "javelin case", "polish tin", "round shield"],
#     "pose": ["sword raised, shield with arrows in it, a goblin polishing one boot"],
#     "race": ["hobgoblin"],
#     "role": ["warlord"],
#     "weapons": ["javelins", "longsword"]}}
#  ]}
# ///
