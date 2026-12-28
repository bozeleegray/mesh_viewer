"""Tanner (#1713), Medium NPC, 25 mm base: a half-orc leans back against the weight of a dripping hide that he lifts out of the
pit on a hooked pole. A cloth over his nose is not enough: there is a clothes-peg on top of it.

- Pose: left foot forward, both gloves on the pole, the head turned away from the smell, the eyes watering.
- Clothes: long oiled apron with crossed straps, long gloves with stiff cuffs, boots with turned tops; two-handed fleshing
  knife through the belt. Tusks that push the cloth out, pointed ears, hair in a knot.
- Base: earth; tanning pit with a stone rim and bark floating on the liquor, a small hide laced into a frame, a basket of
  oak bark.

Townsfolk NPC of the Tannery (`village:rustic_tannery`); the SRD has no tanner, so the base carries the Commoner
stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Tanner", "diam": 25.0, "size": "M", "height": 24.0, "color": (132, 104, 78)}
TAGS = {"category": "npc", "race": "half-orc", "creature_type": "humanoid", "role": "tanner", "armor": "none",
        "weapons": [],
        "gear": ["hooked pole", "wet hide", "fleshing knife", "oiled apron", "long gloves", "tanning pit",
                 "stretching frame", "bark basket"],
        "features": ["cloth over the nose", "clothes-peg on the nose", "tusks", "topknot"],
        "pose": "leaning back to haul a dripping hide out of the pit on a hooked pole"}
INFO = {}


def build():
    return rustmodel.build("tanner", INFO)  # dnd-models/src/models/tanner.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tanner.py",
#  "items": [
#   {"id": "detail:tanner", "name": "Tanner", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cloth over the nose", "clothes-peg on the nose", "topknot", "tusks"],
#     "gear": ["bark basket", "fleshing knife", "hooked pole", "long gloves", "oiled apron", "stretching frame", "tanning pit", "wet hide"],
#     "pose": ["leaning back to haul a dripping hide out of the pit on a hooked pole"],
#     "race": ["half-orc"],
#     "role": ["tanner"]}}
#  ]}
# ///
