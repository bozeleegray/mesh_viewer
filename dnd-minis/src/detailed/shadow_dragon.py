"""Shadow Dragon (#1077), Huge, 50 mm base. Sunlight is the only thing that troubles it, so it has put its foot down on
the sundial, and it stays there. From an empty suit of armor before it rises the shade of the owner.

The neck low and forward, the head over the dial; two pairs of smooth horns swept back like smoke, hollow eye sockets,
a crest and jaw of tatters, holes in the wings, wisps of shadow off the back, the legs and the tail. Body, legs and
wings are those of `kits::great_dragon`. Base: flagstones with the sundial on its baluster, the gnomon broken off, the
armor with its shade, two torches that went out.

Size, hit points 189, armor class 16 and challenge 13 from the Monster Manual (2024), as listed on aidedd.org; the
sundial stands for its Sunlight Sensitivity, the wisps for its Living Shadow, the shade for its Shadow Breath.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shadow Dragon", "diam": 50.0, "size": "L", "height": 24.8, "color": (44, 40, 56)}
TAGS = {"category": "monster",
        "race": "shadow dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["sundial", "empty armor", "shield", "torches"],
        "armor": "none",
        "features": ["smooth swept-back horns", "hollow eyes", "wisps of shadow", "rising shade", "torn wings", "scales", "claws", "tail", "open mouth"],
        "pose": "standing, one forefoot on a sundial"}
INFO = {}


def build():
    return rustmodel.build("shadow_dragon", INFO)  # dnd-models/src/models/shadow_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shadow_dragon.py",
#  "items": [
#   {"id": "detail:shadow_dragon", "name": "Shadow Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.8, "hp": 189, "armor_class": 16, "challenge": 13.0, "stat_block": "Shadow Dragon (Monster Manual 2024)", "engraved": "HP 189",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["necrotic", "slashing"],
#     "environment": ["shadowfell", "underdark"],
#     "features": ["claws", "hollow eyes", "open mouth", "rising shade", "scales", "smooth swept-back horns", "tail", "torn wings", "wisps of shadow"],
#     "gear": ["empty armor", "shield", "sundial", "torches"],
#     "immunity": ["necrotic"],
#     "pose": ["standing, one forefoot on a sundial"],
#     "race": ["shadow dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
