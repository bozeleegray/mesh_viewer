"""Inn Hostess (#1813), Medium NPC, 25 mm base: she bows a guest in out of the rain and holds the umbrella over
what looks like nobody. The guest is a frog with its bundle on a stick; its slippers are ready on the step.

- Pose: bowing from the hips, the umbrella held far out in the left hand, the right one flat on her thigh.
- Clothes: robe with blossoms, wide sash with a drum knot, long sleeves, slippers; comb and two pins with beads in the hair.
- Base: entry step of boards with the guests' sandals in a row before it, a standing paper lantern, wet flagstones with rain
  rings. The step adds 1.5 mm to her height.

Townsfolk NPC of the Inn (`village:jp_inn`); the SRD has no inn hostess, so the base carries the Commoner
stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Inn Hostess", "diam": 25.0, "size": "M", "height": 19.6, "color": (150, 86, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "inn hostess", "armor": "none",
        "weapons": [],
        "gear": ["oiled-paper umbrella", "slippers", "row of sandals", "paper lantern", "bundle on a stick"],
        "features": ["blossom-patterned robe", "wide sash", "combs in the hair", "frog guest", "rain rings"],
        "pose": "bowing, holding an umbrella over a frog"}
INFO = {}


def build():
    return rustmodel.build("inn_hostess", INFO)  # dnd-models/src/models/inn_hostess.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/inn_hostess.py",
#  "items": [
#   {"id": "detail:inn_hostess", "name": "Inn Hostess", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.6, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["blossom-patterned robe", "combs in the hair", "frog guest", "rain rings", "wide sash"],
#     "gear": ["bundle on a stick", "oiled-paper umbrella", "paper lantern", "row of sandals", "slippers"],
#     "pose": ["bowing, holding an umbrella over a frog"],
#     "race": ["human"],
#     "role": ["inn hostess"]}}
#  ]}
# ///
