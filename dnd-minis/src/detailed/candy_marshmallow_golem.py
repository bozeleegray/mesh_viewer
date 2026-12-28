"""Toasted Marshmallow Golem, Large, 50 mm base: campfire leftovers stacked into the shape of a giant and told to guard
the pantry. It is about to eat. It presses a gingerbread man between two crackers, chocolate in front of him and molten
marshmallow behind, holds him over the campfire and opens its mouth, strings and candy-corn teeth, for the first bite. He
throws up his arms and screams. The golem's own head is on fire; it does not mind. A little marshmallow, two high, brings
the next cracker.

Skin: a toasted crust, wrinkled and blistered, that has split and lifted off the smooth molten core, with drips under the
arms. Armor: a chocolate breastplate that is melting, cracker shoulders with gumdrop studs, belt and bandolier of licorice
rope. In its back: its burning skewer and the forks of campers who thought it was done.

Base: piped frosting, a campfire with stones and logs, a bar of chocolate in torn foil, a stack of crackers, the
gingerbread man's candy cane and mint shield, gumdrops and sprinkles. Original design. Stand-in stat block: Clay Golem.

Print: supports under the s'more and its drips, the forearms, the shoulder crackers, the skewer and the little one's
cracker.
"""
from detailkit import rustmodel

META = {"name": "Toasted Marshmallow Golem", "diam": 50.0, "size": "L", "height": 38.0, "color": (222, 200, 168)}
TAGS = {"category": "monster", "race": "marshmallow golem", "creature_type": "construct", "role": "guardian",
        "weapons": ["burning skewer", "slam"], "gear": ["skewer", "s'more", "campfire", "roasting forks"], "armor": "plate",
        "features": ["stacked marshmallows", "toasted crust", "melted strings", "burning head", "gingerbread captive",
                     "little marshmallow helper", "chocolate and cracker plates"],
        "pose": "pressing a gingerbread man into a s'more over a campfire"}


def build():
    return rustmodel.build("candy_marshmallow_golem")  # dnd-models/src/models/candy_marshmallow_golem.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_marshmallow_golem.py",
#  "items": [
#   {"id": "detail:candy_marshmallow_golem", "name": "Toasted Marshmallow Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "hp": 133, "armor_class": 14, "challenge": 9.0, "stat_block": "Clay Golem (SRD 5.1)", "engraved": "HP 133 (Clay Golem)",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "hills"],
#     "features": ["burning head", "chocolate and cracker plates", "gingerbread captive", "little marshmallow helper", "melted strings", "stacked marshmallows", "toasted crust"],
#     "gear": ["campfire", "roasting forks", "s'more", "skewer"],
#     "immunity": ["acid", "bludgeoning", "piercing", "poison", "psychic", "slashing"],
#     "pose": ["pressing a gingerbread man into a s'more over a campfire"],
#     "race": ["marshmallow golem"],
#     "role": ["guardian"],
#     "theme": ["candy"],
#     "weapons": ["burning skewer", "slam"]}}
#  ]}
# ///
