"""Smelter Worker (#1773), dwarf, Medium NPC, 25 mm base: he drives the bar into the taphole and turns his face from the heat,
what is left of his beard in a leather bag. The iron runs into the molds, except the last: a newt has taken it for a bathtub.

- Pose: braced with the left foot toward the furnace, both hands over the tap bar, the head turned away.
- Clothes: leather cap with a hinged visor of dark glass, gauntlets to the elbow, a long apron with burn holes, spats. The beard
  bag has burned through at the bottom, and frizzy ends stick out.
- Gear: tap bar with a cross handle, tongs, a gourd of water at the hip.
- Base: corner of the furnace with its arch and fire, the channel of molten iron, three ingot molds, two stamped ingots, slag.

Townsfolk NPC of the Ore Smelter (`village:mtn_smelter`); the SRD has no smelter worker, so the base carries the Commoner
stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y; the figure has its own axes, turned on the base (`scene`, `trunk`).
"""
from detailkit import rustmodel

META = {"name": "Smelter Worker", "diam": 25.0, "size": "M", "height": 18.4, "color": (120, 92, 72)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "smelter worker", "armor": "none",
        "weapons": [], "gear": ["tap bar", "tongs", "water flask", "visor", "gauntlets", "leather apron", "ingot molds"],
        "features": ["beard in a leather bag", "singed mustache", "newt in a mold", "furnace mouth", "molten iron", "slag"],
        "pose": "driving a tap bar into the furnace, face turned away"}
INFO = {}


def build():
    return rustmodel.build("smelter_worker", INFO)  # dnd-models/src/models/smelter_worker.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/smelter_worker.py",
#  "items": [
#   {"id": "detail:smelter_worker", "name": "Smelter Worker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 18.4, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["mountain"],
#     "features": ["beard in a leather bag", "furnace mouth", "molten iron", "newt in a mold", "singed mustache", "slag"],
#     "gear": ["gauntlets", "ingot molds", "leather apron", "tap bar", "tongs", "visor", "water flask"],
#     "pose": ["driving a tap bar into the furnace, face turned away"],
#     "race": ["dwarf"],
#     "role": ["smelter worker"]}}
#  ]}
# ///
