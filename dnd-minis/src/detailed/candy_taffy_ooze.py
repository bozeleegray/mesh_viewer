"""Taffy Ooze, Large, 50 mm base: a vat of saltwater taffy that kept on pulling itself. It heaves up a twisted trunk
that folds over at the top into a slack, stringing maw, and throws out ropes of itself to stick to anything that
moves. It has caught a confectioner's halfling apprentice by the ankle and pulls: arms locked round the hook post,
the apprentice is stretched level between the two, screaming. A skein of the ooze's own taffy is looped over the hook. A
helmet with taffy welling out of its face is sunk in the body, and a hand gropes out of the folds beside it.

Built from the confectionery kit (`candy.py`, #481): pulled strands wound round a leaning trunk, sagging folds at the
foot, burst bubbles, strings across the mouth.

Base: piped frosting under a spreading skirt of taffy, the apprentice's toque, sprinkles. Original design. Stand-in stat block: Ochre Jelly.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Taffy Ooze", "diam": 50.0, "size": "L", "height": 29.0, "color": (150, 196, 178)}
TAGS = {"category": "monster", "race": "taffy ooze", "creature_type": "ooze", "role": "engulfer", "weapons": ["sticky pseudopods"],
        "gear": ["helmet", "wrapped sweet", "taffy skein", "toque"], "armor": "none", "features": ["pulled strands", "stringing maw", "ropes", "hook post", "halfling apprentice", "groping hand"],
        "pose": "rearing up and folding over its prey"}


def build():
    return rustmodel.build("candy_taffy_ooze")  # dnd-models/src/models/candy_taffy_ooze.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_taffy_ooze.py",
#  "items": [
#   {"id": "detail:candy_taffy_ooze", "name": "Taffy Ooze", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 29.0, "hp": 45, "armor_class": 8, "challenge": 2.0, "stat_block": "Ochre Jelly (SRD 5.1)", "engraved": "HP 45 (Ochre Jelly)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid", "bludgeoning"],
#     "environment": ["feywild", "swamp"],
#     "features": ["groping hand", "halfling apprentice", "hook post", "pulled strands", "ropes", "stringing maw"],
#     "gear": ["helmet", "taffy skein", "toque", "wrapped sweet"],
#     "immunity": ["lightning", "slashing"],
#     "pose": ["rearing up and folding over its prey"],
#     "race": ["taffy ooze"],
#     "resistance": ["acid"],
#     "role": ["engulfer"],
#     "theme": ["candy"],
#     "weapons": ["sticky pseudopods"]}}
#  ]}
# ///
