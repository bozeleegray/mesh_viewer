"""Gnoll Demoniac (#1058), Medium, 25 mm base: the hunger of Yeenoghu.

It has eaten the enemy down to the boot, which still sticks out of its mouth. The darkness round its legs is no less hungry: one of its
maws gapes at whoever comes next, the other has begun on the demoniac's own tail.

Hyena's head thrown back, a long mane, both claws raised, abyssal fire over the right one; two coils of darkness with wisps, teeth and
empty eyes. Base: trodden earth.

Size, hit points 135, armor class 16 and challenge 8 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD
5.1 or 5.2. Abyssal Strike and Hunger of Yeenoghu, a hungry darkness, are the actions of the stat block; that demoniacs devour other
gnolls is in its description.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gnoll Demoniac", "diam": 25.0, "size": "M", "height": 29.2, "color": (110, 88, 84)}
TAGS = {"category": "monster",
        "race": "gnoll",
        "creature_type": "fiend",
        "role": "berserker",
        "weapons": ["claws", "abyssal fire"],
        "gear": ["boot"],
        "armor": "none",
        "features": ["mane", "fur", "digitigrade", "round ears", "tail", "loincloth", "living darkness", "maws"],
        "pose": "head thrown back with a boot in its jaws, both claws raised"}
INFO = {}


def build():
    return rustmodel.build("gnoll_demoniac", INFO)  # dnd-models/src/models/gnoll_demoniac.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnoll_demoniac.py",
#  "items": [
#   {"id": "detail:gnoll_demoniac", "name": "Gnoll Demoniac", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.2, "hp": 135, "armor_class": 16, "challenge": 8.0, "stat_block": "Gnoll Demoniac (Monster Manual 2024)", "engraved": "HP 135",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["necrotic", "poison"],
#     "environment": ["desert", "forest", "grassland", "hills"],
#     "features": ["digitigrade", "fur", "living darkness", "loincloth", "mane", "maws", "round ears", "tail"],
#     "gear": ["boot"],
#     "pose": ["head thrown back with a boot in its jaws, both claws raised"],
#     "race": ["gnoll"],
#     "role": ["berserker"],
#     "weapons": ["abyssal fire", "claws"]}}
#  ]}
# ///
