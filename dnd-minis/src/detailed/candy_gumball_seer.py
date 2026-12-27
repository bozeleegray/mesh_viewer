"""Gumball Seer, Medium, 25 mm base: a coin-worked oracle who has stood at the crossroads longer than the road has. Its
head is a glass globe of gumballs, two of which are watching you. Put a copper in the slot and it will read the one
that rolls out, held up here between finger and thumb.

Built from the confectionery kit (`candy.py`, #481): a caged globe packed with gumballs, a brass collar and finial, a
coin plate with a turning key and a chute, jointed brass arms, a fringed shawl over a pleated robe.

Base: piped frosting with gumballs and coins. Original design. Stand-in stat block: Priest.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gumball Seer", "diam": 25.0, "size": "M", "height": 29.0, "color": (196, 92, 84)}
TAGS = {"category": "npc", "race": "automaton", "creature_type": "construct", "role": "oracle",
        "weapons": [], "gear": ["coin slot", "shawl", "cane", "gumballs"], "armor": "none",
        "features": ["glass globe head", "gumball eyes", "brass arms"], "pose": "holding up a gumball to read it"}


def build():
    return rustmodel.build("candy_gumball_seer")  # dnd-models/src/models/candy_gumball_seer.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gumball_seer.py",
#  "items": [
#   {"id": "detail:candy_gumball_seer", "name": "Gumball Seer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/candy_gumball_seer.jpg", "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "grassland"],
#     "features": ["brass arms", "glass globe head", "gumball eyes"],
#     "gear": ["cane", "coin slot", "gumballs", "shawl"],
#     "pose": ["holding up a gumball to read it"],
#     "race": ["automaton"],
#     "role": ["oracle"],
#     "theme": ["candy"]}}
#  ]}
# ///
