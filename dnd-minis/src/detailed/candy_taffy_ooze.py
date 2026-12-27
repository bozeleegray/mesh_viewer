"""Taffy Ooze, Large, 50 mm base: a vat of saltwater taffy that kept on pulling itself. It heaves up a twisted trunk
that folds over at the top into a slack, stringing maw, and throws out ropes of itself to stick to anything that
moves. A helmet, a wheel and a wrapped sweet are already on their way in.

Built from the confectionery kit (`candy.py`, #481): pulled strands wound round a leaning trunk, sagging folds at the
foot, strings across the mouth.

Base: piped frosting under a spreading skirt of taffy, sprinkles. Original design. Stand-in stat block: Ochre Jelly.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Taffy Ooze", "diam": 50.0, "size": "L", "height": 29.0, "color": (150, 196, 178)}
TAGS = {"category": "monster", "race": "taffy ooze", "creature_type": "ooze", "role": "engulfer", "weapons": ["sticky pseudopods"],
        "gear": ["helmet", "cart wheel", "wrapped sweet"], "armor": "none", "features": ["pulled strands", "stringing maw", "ropes"],
        "pose": "rearing up and folding over its prey"}


def build():
    return rustmodel.build("candy_taffy_ooze")  # dnd-models/src/models/candy_taffy_ooze.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_taffy_ooze.py",
#  "items": [
#   {"id": "detail:candy_taffy_ooze", "name": "Taffy Ooze", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/candy_taffy_ooze.jpg", "hp": 45, "armor_class": 8, "challenge": 2.0, "stat_block": "Ochre Jelly (SRD 5.1)", "engraved": "HP 45 (Ochre Jelly)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid", "bludgeoning"],
#     "environment": ["feywild", "swamp"],
#     "features": ["pulled strands", "ropes", "stringing maw"],
#     "gear": ["cart wheel", "helmet", "wrapped sweet"],
#     "immunity": ["lightning", "slashing"],
#     "pose": ["rearing up and folding over its prey"],
#     "race": ["taffy ooze"],
#     "resistance": ["acid"],
#     "role": ["engulfer"],
#     "theme": ["candy"],
#     "weapons": ["sticky pseudopods"]}}
#  ]}
# ///
