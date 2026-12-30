"""Archpriest (#1072), Medium, 25 mm base: morning at the end of a crozier.

Three suns rise from the raised hand on a ribbon of light, one for each radiant burst. A breastplate with rays over
the robe, a stole, a cope embroidered with rays, a circlet and a glory behind the white hair. On the train of the
cope a cat sleeps; nobody has dared to move it since matins. Base: paving with a sun laid into it.

Size, hit points 240, armor class 16 and challenge 12 from the Monster Manual (2024), as listed on aidedd.org; no
such stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Archpriest", "diam": 25.0, "size": "M", "height": 29.8, "color": (214, 190, 120)}
TAGS = {"category": "monster",
        "race": "human",
        "creature_type": "humanoid",
        "role": "priest",
        "weapons": ["crozier"],
        "gear": ["robe", "cope", "stole", "circlet"],
        "armor": "plate",
        "features": ["halo", "three suns", "cat"],
        "pose": "one hand raised to a chain of three suns, crozier planted"}
INFO = {}


def build():
    return rustmodel.build("archpriest", INFO)  # dnd-models/src/models/archpriest.rs


def measure_height(m):
    """Crown of the head above the base top, without the glory and the suns."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/archpriest.py",
#  "items": [
#   {"id": "detail:archpriest", "name": "Archpriest", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.8, "hp": 240, "armor_class": 16, "challenge": 12.0, "stat_block": "Archpriest (Monster Manual 2024)", "engraved": "HP 240",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "damage": ["radiant"],
#     "environment": ["temple", "urban"],
#     "features": ["cat", "halo", "three suns"],
#     "gear": ["circlet", "cope", "robe", "stole"],
#     "pose": ["one hand raised to a chain of three suns, crozier planted"],
#     "race": ["human"],
#     "role": ["priest"],
#     "weapons": ["crozier"]}}
#  ]}
# ///
