"""Scorpion (#1094), Tiny beast on a 25 mm base: the reason to shake out your boots in the morning.

An ordinary scorpion climbs out of a traveler's boot left standing in the camp overnight. Its front half leans over the rim with
both pincers open; the tail rises out of the shaft behind it and arches over its back. The boot has been walked half to
death: slumped shaft, tongue lolling, lace trailing in the sand, and a hole worn through at the toe.

The animal is shown well over life size next to the boot so that its segments print.

Engraved HP 1 (SRD 5.1 and 5.2 Scorpion).

Conventions: millimetres, Z up, the scorpion faces -Y, x > 0 is its left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Scorpion", "diam": 25.0, "size": "S", "height": 25.1, "color": (158, 122, 78)}
TAGS = {"category": "monster", "race": "scorpion", "creature_type": "beast", "role": "vermin", "armor": "none",
        "weapons": ["pincers", "sting"], "gear": ["old boot", "dagger", "coins"],
        "features": ["pincers", "stinger", "segmented tail", "eight legs", "boot"],
        "pose": "climbing out of a boot, pincers open, tail arched over its back"}
INFO = {}


def build():
    return rustmodel.build("scorpion", INFO)  # dnd-models/src/models/scorpion.rs


def measure_height(m):
    """Top of the tail above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/scorpion.py",
#  "items": [
#   {"id": "detail:scorpion", "name": "Scorpion", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 25.1, "hp": 1, "armor_class": 11, "challenge": 0.0, "stat_block": "Scorpion (SRD 5.1)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["desert", "grassland"],
#     "features": ["boot", "eight legs", "pincers", "segmented tail", "stinger"],
#     "gear": ["coins", "dagger", "old boot"],
#     "pose": ["climbing out of a boot, pincers open, tail arched over its back"],
#     "race": ["scorpion"],
#     "role": ["vermin"],
#     "weapons": ["pincers", "sting"]}}
#  ]}
# ///
