"""Spun-Sugar Wraith, Medium, 25 mm base: what is left when a fairground closes in the wrong season. A hooded specter
of cotton candy boils up out of its paper cone, with nothing in the hood but two burnt-sugar embers and a small
round mouth. Raccoons wash their food, and cotton candy dissolves in water: one has caught the wraith's sleeve and
washes it in a goldfish bowl from the fair, looking the other way. The goldfish comes up for the sugar; the wraith bends
down and snatches at the thief.

Built from the confectionery kit (`candy.py`, #481): billows of floss with fibers drawn along the flow, long wisps, a
rolled and printed paper cone standing in a mound of frosting. Detail pass: #2211.

Base: piped frosting with sprinkles, a strip of tickets, a pennant on a candy cane. Original design. Stand-in stat
block: Wraith.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Spun-Sugar Wraith", "diam": 25.0, "size": "M", "height": 31.0, "color": (206, 158, 200)}
TAGS = {"category": "monster", "race": "spun-sugar wraith", "creature_type": "undead", "role": "life drainer",
        "weapons": ["draining touch"], "gear": ["paper cone", "goldfish bowl", "tickets", "pennant"], "armor": "none",
        "features": ["cotton candy body", "empty hood", "ember eyes", "wisps", "clawed hands", "raccoon", "goldfish"],
        "pose": "bending down to snatch at the raccoon that washes its sleeve"}


def build():
    return rustmodel.build("candy_spun_sugar_wraith")  # dnd-models/src/models/candy_spun_sugar_wraith.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_spun_sugar_wraith.py",
#  "items": [
#   {"id": "detail:candy_spun_sugar_wraith", "name": "Spun-Sugar Wraith", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 67, "armor_class": 13, "challenge": 5.0, "stat_block": "Wraith (SRD 5.1)", "engraved": "HP 67 (Wraith)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["feywild", "ruins"],
#     "features": ["clawed hands", "cotton candy body", "ember eyes", "empty hood", "goldfish", "raccoon", "wisps"],
#     "gear": ["goldfish bowl", "paper cone", "pennant", "tickets"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["bending down to snatch at the raccoon that washes its sleeve"],
#     "race": ["spun-sugar wraith"],
#     "resistance": ["acid", "bludgeoning", "cold", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["life drainer"],
#     "theme": ["candy"],
#     "weapons": ["draining touch"]}}
#  ]}
# ///
