"""Jelly Bean Swarm, Medium, 25 mm base: a stampede of jelly beans on stubby legs, each no longer than a thumb, that
buries whatever it catches. They pour over one another in a heap; one has got hold of a spoon, and a boot sticks out
of the pile where the last traveler was.

Built from the confectionery kit (#481): bent beans with round eyes, gnashing mouths and four legs each.

Base: piped frosting with sprinkles. Original design. Stand-in stat block: Swarm of Rats.

Conventions: millimetres, Z up, the swarm faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jelly Bean Swarm", "diam": 25.0, "size": "M", "height": 13.0, "color": (196, 84, 120)}
TAGS = {"category": "monster", "race": "jelly bean", "creature_type": "construct", "role": "swarm", "weapons": ["bites"],
        "gear": ["spoon", "boot"], "armor": "none", "features": ["many bodies", "stubby legs", "round eyes"],
        "pose": "stampeding over one another"}


def build():
    return rustmodel.build("candy_jelly_bean_swarm")  # dnd-models/src/models/candy_jelly_bean_swarm.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_jelly_bean_swarm.py",
#  "items": [
#   {"id": "detail:candy_jelly_bean_swarm", "name": "Jelly Bean Swarm", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/candy_jelly_bean_swarm.jpg", "hp": 24, "armor_class": 10, "challenge": 0.25, "stat_block": "Swarm of Rats (SRD 5.1)", "engraved": "HP 24 (Swarm of Rats)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "urban"],
#     "features": ["many bodies", "round eyes", "stubby legs"],
#     "gear": ["boot", "spoon"],
#     "pose": ["stampeding over one another"],
#     "race": ["jelly bean"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "theme": ["candy"],
#     "weapons": ["bites"]}}
#  ]}
# ///
