"""Midwife (#1715), Medium NPC, 25 mm base: a middle-aged woman hurrying out at night with a lantern held out in front of her,
a folded blanket over one arm and a satchel on the hip. Cloak swinging with the stride, sleeves pinned up, a kerchief
knotted under the chin. Base: garden path flagstones and a low gate post.

Townsfolk NPC of the Healer's Cottage (`village:rustic_apothecary`); the SRD has no midwife, so the base carries the
Commoner stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Midwife", "diam": 25.0, "size": "M", "height": 26.6, "color": (138, 112, 120)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "midwife", "armor": "none",
        "weapons": [], "gear": ["lantern", "satchel", "folded blanket", "gate post"],
        "features": ["kerchief", "cloak", "pinned sleeves", "satchel strap"],
        "pose": "hurrying out at night with a lantern held out in front"}


def build():
    return rustmodel.build("midwife")  # dnd-models/src/models/midwife.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/midwife.py",
#  "items": [
#   {"id": "detail:midwife", "name": "Midwife", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.6, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cloak", "kerchief", "pinned sleeves", "satchel strap"],
#     "gear": ["folded blanket", "gate post", "lantern", "satchel"],
#     "pose": ["hurrying out at night with a lantern held out in front"],
#     "race": ["human"],
#     "role": ["midwife"]}}
#  ]}
# ///
