"""Jelly Bean Swarm, Medium, 25 mm base: a stampede of jelly beans on stubby legs, each no longer than a thumb, that
buries whatever it catches. The last traveler is somewhere under the heap: one arm is still out, the sleeve in rags,
beating the beans off with a soup spoon; one bean has its teeth in the sleeve, another dangles from the spoon. A laced
boot with a gnawed sole sticks out behind.

Built from the confectionery kit (#481): bent beans in cracked and chipped sugar shells, lids over
mismatched eyes, toothed maws, legs with knees and toes.

Base: piped frosting with sprinkles, a coat button, shards of shell. Original design. Stand-in stat block: Swarm of Rats.

Conventions: millimetres, Z up, the swarm faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jelly Bean Swarm", "diam": 25.0, "size": "M", "height": 13.0, "color": (196, 84, 120)}
TAGS = {"category": "monster", "race": "jelly bean", "creature_type": "construct", "role": "swarm", "weapons": ["bites"],
        "gear": ["spoon", "boot"], "armor": "none", "features": ["many bodies", "stubby legs", "round eyes", "arm of a buried traveler", "cracked shells"],
        "pose": "stampeding over a buried traveler"}


def build():
    return rustmodel.build("candy_jelly_bean_swarm")  # dnd-models/src/models/candy_jelly_bean_swarm.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_jelly_bean_swarm.py",
#  "items": [
#   {"id": "detail:candy_jelly_bean_swarm", "name": "Jelly Bean Swarm", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "hp": 24, "armor_class": 10, "challenge": 0.25, "stat_block": "Swarm of Rats (SRD 5.1)", "engraved": "HP 24 (Swarm of Rats)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "urban"],
#     "features": ["arm of a buried traveler", "cracked shells", "many bodies", "round eyes", "stubby legs"],
#     "gear": ["boot", "spoon"],
#     "pose": ["stampeding over a buried traveler"],
#     "race": ["jelly bean"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "theme": ["candy"],
#     "weapons": ["bites"]}}
#  ]}
# ///
