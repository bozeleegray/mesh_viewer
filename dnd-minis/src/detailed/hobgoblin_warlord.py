"""Hobgoblin Warlord (#1060), Medium, 25 mm base: the crown of the last king on the helm, a boot on the king's own statue.

- Pose: left boot on the stone head, the longsword raised, the shield forward on the left arm.
- Statue: sunk to the lip, with a dent where its crown was; the eyes look up at the boot. A stone hand still points.
- Armor: full plate with greaves, lamed pauldrons and skirt; the crested helm of the legion with a stolen crown on it.
- Shield: heater with a crown upside down. Back: a cape, and nine javelins in a fan on a leather hub.
- Base: soil, blocks of the plinth, grass.

Statistics: Hobgoblin Warlord from the Monster Manual (2024), as listed on aidedd.org (AC 20, HP 112, CR 6); no such
stat block in SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. Conventions:
millimeters, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Hobgoblin Warlord", "diam": 25.0, "size": "M", "height": 30.6, "color": (172, 86, 56)}
TAGS = {"category": "monster", "race": "hobgoblin", "creature_type": "fey", "role": "warlord",
        "weapons": ["longsword", "javelin"], "gear": ["shield", "cape", "javelin rack", "crown"], "armor": "plate",
        "features": ["pointed ears", "tusks", "crowned helm", "flat nose", "toppled statue", "stone hand", "nine javelins"],
        "pose": "boot on the head of a toppled statue, longsword raised, shield forward"}
INFO = {}


def build():
    return rustmodel.build("hobgoblin_warlord", INFO)  # dnd-models/src/models/hobgoblin_warlord.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hobgoblin_warlord.py",
#  "items": [
#   {"id": "detail:hobgoblin_warlord", "name": "Hobgoblin Warlord", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.6, "hp": 112, "armor_class": 20, "challenge": 6.0, "stat_block": "Hobgoblin Warlord (Monster Manual 2024)", "engraved": "HP 112",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["fey"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["caves", "desert", "forest", "grassland", "hills", "mountain", "underdark"],
#     "features": ["crowned helm", "flat nose", "nine javelins", "pointed ears", "stone hand", "toppled statue", "tusks"],
#     "gear": ["cape", "crown", "javelin rack", "shield"],
#     "pose": ["boot on the head of a toppled statue, longsword raised, shield forward"],
#     "race": ["hobgoblin"],
#     "role": ["warlord"],
#     "weapons": ["javelin", "longsword"]}}
#  ]}
# ///
