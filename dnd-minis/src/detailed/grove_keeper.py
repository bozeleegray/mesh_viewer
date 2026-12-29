"""Grove Keeper (#1758), firbolg, Medium NPC, 25 mm base: he kneels with both palms over an oak sapling that he is
growing from an acorn; the rabbit on the other side waits politely until it is tall enough to eat.

- Pose: kneeling on his heels, bent forward, the palms down on either side of the crown of the sapling.
- Clothes: robe, cloak of leaves with toadstools on the shoulder, ivy crown, moss beard, long ears, seed pouch; the
  gnarled staff stands in the ground behind him.
- Base: ring stone carved with spirals round the sapling, the rabbit, turf, fallen leaves.

NPC of the Druid Circle (`village:forest_druid_circle`). The SRD has no grove keeper; the base carries the Druid
stand-in named in the issue (HP 27).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Grove Keeper", "diam": 25.0, "size": "M", "height": 15.4, "color": (82, 116, 88)}
TAGS = {"category": "npc", "race": "firbolg", "creature_type": "humanoid", "role": "druid", "armor": "none",
        "weapons": ["staff"],
        "gear": ["seed pouch"],
        "features": ["rabbit", "oak sapling", "spiral ring stone", "leaf cloak", "moss beard", "ivy crown", "toadstools"],
        "pose": "kneeling, palms over a sapling"}
INFO = {}


def build():
    return rustmodel.build("grove_keeper", INFO)  # dnd-models/src/models/grove_keeper.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grove_keeper.py",
#  "items": [
#   {"id": "detail:grove_keeper", "name": "Grove Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 15.4, "hp": 27, "armor_class": 11, "challenge": 2.0, "stat_block": "Druid (SRD 5.1)", "engraved": "HP 27 (Druid)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["ivy crown", "leaf cloak", "moss beard", "oak sapling", "rabbit", "spiral ring stone", "toadstools"],
#     "gear": ["seed pouch"],
#     "pose": ["kneeling, palms over a sapling"],
#     "race": ["firbolg"],
#     "role": ["druid"],
#     "weapons": ["staff"]}}
#  ]}
# ///
