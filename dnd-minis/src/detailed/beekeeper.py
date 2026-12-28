"""Beekeeper (#1760), Small NPC, 25 mm base: a halfling calmly lifting a dripping comb out of a log hive while a bear cub
behind him empties his honey jar.

Left foot up on the hive's lid, left hand holding the comb by its top bar, a long string of honey still joining it to the
hive; the right hand works a bellows smoker, whose smoke climbs beside him.

Clothes: a belted smock (`Smock`, an elliptical profile swept up a centre line), long flared gloves, rolled trousers, bare
hairy feet, and a straw hat with a woven veil (`veil`) parted round the face.

Base: the hollow-log hive with combs inside and bees crowding its door, the lid, clover, the cub with the jar and its paw
prints across the turf.

Townsfolk NPC; the SRD has no beekeeper, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Beekeeper", "diam": 25.0, "size": "S", "height": 21.0, "color": (196, 150, 62)}
TAGS = {"category": "npc", "race": "halfling", "creature_type": "humanoid", "role": "beekeeper",
        "weapons": ["none"], "gear": ["bee smoker", "honeycomb", "honey jar"], "armor": "none",
        "features": ["straw hat", "veil", "long gloves", "barefoot", "side whiskers", "bees", "log hive", "bear cub", "clover"],
        "pose": "lifting a dripping honeycomb out of a hive, smoker in the other hand"}
INFO = {}


def build():
    return rustmodel.build("beekeeper", INFO)  # dnd-models/src/models/beekeeper.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beekeeper.py",
#  "items": [
#   {"id": "detail:beekeeper", "name": "Beekeeper", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/beekeeper.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["barefoot", "bear cub", "bees", "clover", "log hive", "long gloves", "side whiskers", "straw hat", "veil"],
#     "gear": ["bee smoker", "honey jar", "honeycomb"],
#     "pose": ["lifting a dripping honeycomb out of a hive, smoker in the other hand"],
#     "race": ["halfling"],
#     "role": ["beekeeper"]}}
#  ]}
# ///
