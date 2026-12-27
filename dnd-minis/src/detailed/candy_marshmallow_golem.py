"""Toasted Marshmallow Golem, Large, 50 mm base: campfire leftovers stacked into the shape of a giant and told to
guard the pantry. Its skin is blistered and split where it stood too near the fire. It carries a tree-branch skewer
with a burning marshmallow on the end and wears slabs of chocolate and graham cracker for armor.

Built from the confectionery kit (`candy.py`, #481): soft cylinders pressed together, a crackled toasted crust, melted
strings, segmented chocolate and docked crackers.

Base: piped frosting with a small campfire, crumbs and sprinkles. Original design. Stand-in stat block: Clay Golem.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Toasted Marshmallow Golem", "diam": 50.0, "size": "L", "height": 34.0, "color": (222, 200, 168)}
TAGS = {"category": "monster", "race": "marshmallow golem", "creature_type": "construct", "role": "guardian",
        "weapons": ["burning skewer", "slam"], "gear": ["skewer", "campfire"], "armor": "plate",
        "features": ["stacked marshmallows", "toasted crust", "melted strings", "chocolate and cracker plates"], "pose": "striding, burning skewer raised"}


def build():
    return rustmodel.build("candy_marshmallow_golem")  # dnd-models/src/models/candy_marshmallow_golem.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_marshmallow_golem.py",
#  "items": [
#   {"id": "detail:candy_marshmallow_golem", "name": "Toasted Marshmallow Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/candy_marshmallow_golem.jpg", "hp": 133, "armor_class": 14, "challenge": 9.0, "stat_block": "Clay Golem (SRD 5.1)", "engraved": "HP 133 (Clay Golem)",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "hills"],
#     "features": ["chocolate and cracker plates", "melted strings", "stacked marshmallows", "toasted crust"],
#     "gear": ["campfire", "skewer"],
#     "immunity": ["acid", "bludgeoning", "piercing", "poison", "psychic", "slashing"],
#     "pose": ["striding, burning skewer raised"],
#     "race": ["marshmallow golem"],
#     "role": ["guardian"],
#     "theme": ["candy"],
#     "weapons": ["burning skewer", "slam"]}}
#  ]}
# ///
