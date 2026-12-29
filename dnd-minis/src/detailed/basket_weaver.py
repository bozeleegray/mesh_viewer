"""Basket Weaver (#1770), satyr, Medium NPC, 25 mm base: she has worked so hard at the large basket that she has woven
herself into it, and bends the next withy over her head all the same, the tip of her tongue between her lips.

- Pose: sitting in the unfinished basket, the hooves over its rim, both hands on the withy overhead.
- Clothes: curled horns, wool shawl, bodice, a bodkin through her hair.
- Base: the woven basket with its open stakes, a bundle of withies with the knife, two small baskets with hazelnuts, a
  dormouse asleep, turf.

NPC of the Pod Dwelling (`village:forest_pod_dwelling`). The SRD has no basket weaver; the base carries the Commoner
stand-in named in the issue (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Basket Weaver", "diam": 25.0, "size": "M", "height": 17.0, "color": (158, 120, 72)}
TAGS = {"category": "npc", "race": "satyr", "creature_type": "fey", "role": "basket weaver", "armor": "none",
        "weapons": ["knife"],
        "gear": ["basket", "withies", "bodkin", "hazelnuts"],
        "features": ["sleeping dormouse", "curled horns", "hooves", "wool shawl"],
        "pose": "sitting in a half-woven basket, bending a withy overhead"}
INFO = {}


def build():
    return rustmodel.build("basket_weaver", INFO)  # dnd-models/src/models/basket_weaver.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/basket_weaver.py",
#  "items": [
#   {"id": "detail:basket_weaver", "name": "Basket Weaver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["curled horns", "hooves", "sleeping dormouse", "wool shawl"],
#     "gear": ["basket", "bodkin", "hazelnuts", "withies"],
#     "pose": ["sitting in a half-woven basket, bending a withy overhead"],
#     "race": ["satyr"],
#     "role": ["basket weaver"],
#     "weapons": ["knife"]}}
#  ]}
# ///
