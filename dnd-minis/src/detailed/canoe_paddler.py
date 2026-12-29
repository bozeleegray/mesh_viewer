"""Canoe Paddler (#1825), grung, Small NPC, 25 mm base: on tiptoe on the bow, pulled up by his own paddle, he still cannot see over
the reeds. The kingfisher on top of the paddle can. Behind his back a caiman has begun on his string of fish.

- Paddler: huge eyes turned up, mouth pressed shut, heels high, toes with round pads; blotches of the bright skin in relief on the
  back, the head and the limbs, the belly plain. Cape of leaves tied under the throat, flap of bark cloth, hook knife.
- Gear: paddle about twice his height with a cross handle and a painted blade; three fish on a string.
- Base: river with rings, the front half of a dugout with a carved band and painted eyes, thwart and bailing gourd; reeds and
  bulrushes before the bow; lily pads, a water lily; head and back plates of the caiman.

He belongs to the River Canoe Landing (`village:jungle_canoe_landing`). Engraved HP 4 (Commoner), the stand-in named in the issue:
SRD 5.1 has no canoe paddler.

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Canoe Paddler", "diam": 25.0, "size": "S", "height": 16.7, "color": (58, 142, 150)}
TAGS = {"category": "npc", "race": "grung", "creature_type": "humanoid", "role": "boatman", "armor": "none",
        "weapons": ["none"], "gear": ["paddle", "fish string", "hook knife", "bailing gourd"],
        "features": ["patterned skin", "leaf cape", "dugout canoe", "caiman", "kingfisher", "reeds", "lily pads"],
        "pose": "on tiptoe on the bow, holding on to the paddle"}
INFO = {}


def build():
    return rustmodel.build("canoe_paddler", INFO)  # dnd-models/src/models/canoe_paddler.rs


def measure_height(m):
    """Top of the eyes above the base top; he stands on the bow of his canoe."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/canoe_paddler.py",
#  "items": [
#   {"id": "detail:canoe_paddler", "name": "Canoe Paddler", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 16.7, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "urban"],
#     "features": ["caiman", "dugout canoe", "kingfisher", "leaf cape", "lily pads", "patterned skin", "reeds"],
#     "gear": ["bailing gourd", "fish string", "hook knife", "paddle"],
#     "pose": ["on tiptoe on the bow, holding on to the paddle"],
#     "race": ["grung"],
#     "role": ["boatman"]}}
#  ]}
# ///
