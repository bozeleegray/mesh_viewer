"""Saddler (#1847), Medium, 25 mm base: a woman leaning over a saddle tree on a trestle, pulling a waxed thread tight
with an awl in her right hand while her left holds the leather down. Sleeves pushed up, a thimble on the thread
finger, a leather apron over a wool skirt.

Base (earth): the trestle with its saddle tree, a stirrup hanging from the near side.

Townsfolk NPC of the Saddler's Tent (`village:steppe_saddler`); the SRD has no saddler, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Saddler", "diam": 25.0, "size": "M", "height": 24.0, "color": (150, 110, 74)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "saddler", "armor": "none",
        "weapons": [], "gear": ["awl", "thread", "leather apron", "saddle tree", "stirrup"],
        "features": ["sleeves pushed up", "thimble", "leather apron", "bun"],
        "pose": "leaning over a saddle, awl pulling thread tight"}
INFO = {}


def build():
    return rustmodel.build("saddler", INFO)  # dnd-models/src/models/saddler.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/saddler.py",
#  "items": [
#   {"id": "detail:saddler", "name": "Saddler", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["bun", "leather apron", "sleeves pushed up", "thimble"],
#     "gear": ["awl", "leather apron", "saddle tree", "stirrup", "thread"],
#     "pose": ["leaning over a saddle, awl pulling thread tight"],
#     "race": ["human"],
#     "role": ["saddler"]}}
#  ]}
# ///
