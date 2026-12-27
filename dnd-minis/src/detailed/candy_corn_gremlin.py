"""Candy Corn Gremlin, Small, 25 mm base: a knee-high pest of the candy realm, a living kernel of candy corn with a
grin too wide for it, all elbows and long fingers. It comes bounding over a spill of its own kind, brandishing a
two-tined pastry fork.

Built from the confectionery kit (`candy.py`, #481): a body in three stepped sugar bands, stringy limbs, long pointed
ears, hooked claws and a jagged open grin.

Base: piped frosting with loose candy corn and sprinkles. Original design. Stand-in stat block: Goblin.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Candy Corn Gremlin", "diam": 25.0, "size": "S", "height": 18.5, "color": (226, 148, 62)}
TAGS = {"category": "monster", "race": "candy corn gremlin", "creature_type": "fey", "role": "minion",
        "weapons": ["pastry fork", "claws"], "gear": ["candy corn"], "armor": "none",
        "features": ["candy corn body", "wide grin", "long ears", "sharp teeth"], "pose": "leaping forward, fork raised"}
TOP = 18.6


def build():
    return rustmodel.build("candy_corn_gremlin")  # dnd-models/src/models/candy_corn_gremlin.rs


def measure_height(m):
    """Tip of the kernel above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_corn_gremlin.py",
#  "items": [
#   {"id": "detail:candy_corn_gremlin", "name": "Candy Corn Gremlin", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.5, "preview": "dnd-minis/previews/detail/candy_corn_gremlin.jpg", "hp": 7, "armor_class": 15, "challenge": 0.25, "stat_block": "Goblin (SRD 5.1)", "engraved": "HP 7 (Goblin)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest", "grassland"],
#     "features": ["candy corn body", "long ears", "sharp teeth", "wide grin"],
#     "gear": ["candy corn"],
#     "pose": ["leaping forward, fork raised"],
#     "race": ["candy corn gremlin"],
#     "role": ["minion"],
#     "theme": ["candy"],
#     "weapons": ["claws", "pastry fork"]}}
#  ]}
# ///
