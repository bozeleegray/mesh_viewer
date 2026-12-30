"""Swarm of Larvae (#1063), Large, 50 mm base: a ladder that leads nowhere.

They have found a ladder. Nobody has told them that it leads nowhere; the one at the top has just found out. Twelve
larvae, nine on and round a heap of those who lie under them and three on the ladder, each with a face of its own to
wail with. Base: a mound of ringed flesh, bones, cinders.

Size, hit points 22, armor class 13 and challenge 1 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Swarm of Larvae", "diam": 50.0, "size": "L", "height": 34.7, "color": (190, 160, 142)}
TAGS = {"category": "monster",
        "race": "larva",
        "creature_type": "fiend",
        "role": "swarm",
        "weapons": ["bite"],
        "gear": ["ladder"],
        "armor": "none",
        "features": ["many bodies", "maggot body", "human face", "rings", "bones"],
        "pose": "a heap of larvae climbing a ladder"}
INFO = {}


def build():
    return rustmodel.build("swarm_of_larvae", INFO)  # dnd-models/src/models/swarm_of_larvae.rs


def measure_height(m):
    """Crown of the topmost head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_larvae.py",
#  "items": [
#   {"id": "detail:swarm_of_larvae", "name": "Swarm of Larvae", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.7, "hp": 22, "armor_class": 13, "challenge": 1.0, "stat_block": "Swarm of Larvae (Monster Manual 2024)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["necrotic"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["bones", "human face", "maggot body", "many bodies", "rings"],
#     "gear": ["ladder"],
#     "pose": ["a heap of larvae climbing a ladder"],
#     "race": ["larva"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bite"]}}
#  ]}
# ///
