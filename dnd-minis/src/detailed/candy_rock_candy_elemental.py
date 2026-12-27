"""Rock Candy Elemental, Large, 50 mm base: sugar crystals grown over a skeleton of swizzle sticks until they stood up
and walked. It drops its weight behind one enormous crystal fist; the other arm is drawn back, and the sticks it grew
on still jut from its shoulders.

Built from the confectionery kit (`candy.py`, #481): several hundred six-sided crystals, each growing outward from the
mass beneath it, large on the fists and shoulders and fine at the joints.

Base: piped frosting broken through by crystal clusters. Original design. Stand-in stat block: Earth Elemental.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Rock Candy Elemental", "diam": 50.0, "size": "L", "height": 33.0, "color": (120, 170, 204)}
TAGS = {"category": "monster", "race": "rock candy elemental", "creature_type": "elemental", "role": "brute",
        "weapons": ["crystal fists"], "gear": ["swizzle sticks"], "armor": "none", "features": ["sugar crystals", "oversized fists", "sticks"],
        "pose": "stepping into a punch"}


def build():
    return rustmodel.build("candy_rock_candy_elemental")  # dnd-models/src/models/candy_rock_candy_elemental.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_rock_candy_elemental.py",
#  "items": [
#   {"id": "detail:candy_rock_candy_elemental", "name": "Rock Candy Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/candy_rock_candy_elemental.jpg", "hp": 126, "armor_class": 17, "challenge": 5.0, "stat_block": "Earth Elemental (SRD 5.1)", "engraved": "HP 126 (Earth Elemental)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "feywild", "mountain"],
#     "features": ["oversized fists", "sticks", "sugar crystals"],
#     "gear": ["swizzle sticks"],
#     "immunity": ["poison"],
#     "pose": ["stepping into a punch"],
#     "race": ["rock candy elemental"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["brute"],
#     "theme": ["candy"],
#     "vulnerability": ["thunder"],
#     "weapons": ["crystal fists"]}}
#  ]}
# ///
