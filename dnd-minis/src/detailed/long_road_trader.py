"""Long-Road Trader (#1855), Medium NPC, 25 mm base: a human trader on the caravan road, unrolling a map.

He kneels on his right knee, the shin lying back along the ground, and props his left foot forward. The left knee
is raised, and a map lies spread over that thigh, weighted by his left hand on one corner while his right hand holds
the opposite corner. He wears a long foreign coat (a fitted torso, a back tail falling to the ground behind the
kneeling leg, a sash-belt), a conical felt hat with a turned-up brim, a long forked beard and a moustache.

Gear: the map (a flat sheet with road grooves, resin only), a leather purse on the belt at his right hip, and a small
perfume bottle hung at his left hip on a cord.

Base: packed earth with a carpet edge (a striped rug corner), a porcelain jar standing in straw, and a lute lying on
the ground.

Starting point: merchant.py (human kit). The SRD has no Long-Road Trader, so the base carries the Commoner stand-in
(HP 4, SRD 5.1 Commoner).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. Heights are above the base top, which is at H.
"""
from detailkit import rustmodel

META = {"name": "Long-Road Trader", "diam": 25.0, "size": "M", "height": 26.0, "color": (150, 122, 86)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "trader", "armor": "none",
        "gear": ["map", "purse", "perfume bottle", "lute", "porcelain jar", "carpet"],
        "features": ["conical felt hat", "long beard", "moustache", "foreign coat", "sash"],
        "pose": "one knee down, map spread over the other"}
INFO = {}


def build():
    return rustmodel.build("long_road_trader", INFO)  # dnd-models/src/models/long_road_trader.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/long_road_trader.py",
#  "items": [
#   {"id": "detail:long_road_trader", "name": "Long-Road Trader", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/long_road_trader.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["conical felt hat", "foreign coat", "long beard", "moustache", "sash"],
#     "gear": ["carpet", "lute", "map", "perfume bottle", "porcelain jar", "purse"],
#     "pose": ["one knee down, map spread over the other"],
#     "race": ["human"],
#     "role": ["trader"]}}
#  ]}
# ///
