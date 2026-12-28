"""Coachman (#1729), half-orc, Medium NPC, 25 mm base: one boot on the carriage step, whip up, he bellows for the road to
clear. The road is a duck with three ducklings, and she is not in a hurry.

- Pose: right boot on the cobbles, left boot on the step; whip raised in the right hand with its lash caught up in the fist,
  the coach horn held on the raised thigh; mouth wide open over the tusks.
- Clothes: greatcoat with three capes and a turned-up collar, belt, driving gloves, boots, tall hat with a buckled band; side
  whiskers, an earring in each long ear.
- Base: cobbles, a coach wheel with the step on its irons, a travel trunk with a blanket roll, the ducks.

Townsfolk NPC of the Royal Stables (`village:capital_royal_stables`); the SRD has no coachman, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Coachman", "diam": 25.0, "size": "M", "height": 24.1, "color": (84, 74, 96)}
TAGS = {"category": "npc", "race": "half-orc", "creature_type": "humanoid", "role": "coachman", "armor": "none",
        "weapons": [], "gear": ["coach whip", "coach horn", "blanket roll", "travel trunk", "driving gloves", "tall hat"],
        "features": ["caped greatcoat", "tusks", "side whiskers", "coach wheel", "carriage step", "duck with ducklings", "cobbles"],
        "pose": "one boot on the carriage step, whip raised, bellowing at the ducks in the road"}
INFO = {}


def build():
    return rustmodel.build("coachman", INFO)  # dnd-models/src/models/coachman.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/coachman.py",
#  "items": [
#   {"id": "detail:coachman", "name": "Coachman", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.1, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["caped greatcoat", "carriage step", "coach wheel", "cobbles", "duck with ducklings", "side whiskers", "tusks"],
#     "gear": ["blanket roll", "coach horn", "coach whip", "driving gloves", "tall hat", "travel trunk"],
#     "pose": ["one boot on the carriage step, whip raised, bellowing at the ducks in the road"],
#     "race": ["half-orc"],
#     "role": ["coachman"]}}
#  ]}
# ///
