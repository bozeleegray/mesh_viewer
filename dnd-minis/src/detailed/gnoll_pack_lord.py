"""Gnoll Pack Lord (#1058), Medium, 25 mm base: his whip is somebody's backbone, and the smallest of the pack thinks it is a game.

- Pose: left foot on a heap of bones, the right fist high behind the whip, looking down over his left shoulder at the
  cub.
- Whip: a thighbone for a handle, vertebrae for the lash. It runs behind his back and down to the cub, which has its
  teeth in the end and leans back.
- Left hand: a haunch with a bite out of it, held by the bone where the cub cannot get at it.
- Dress: loincloth on a belt of cord with scalps, torc and fangs, a skull on the left shoulder, three bone javelins in
  a quiver.
- Base: soil with skulls, long bones and the ribs of something large.

Statistics: Gnoll Pack Lord from the Monster Manual (2024), as listed on aidedd.org (AC 15, HP 49, CR 2); no such stat
block in SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. Conventions: millimeters, Z
up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Gnoll Pack Lord", "diam": 25.0, "size": "M", "height": 27.8, "color": (150, 122, 84)}
TAGS = {"category": "monster", "race": "gnoll", "creature_type": "fiend", "role": "pack leader",
        "weapons": ["bone whip", "bone javelin"], "gear": ["quiver", "torc", "belt", "haunch of meat", "skull trophies"], "armor": "hide",
        "features": ["hyena head", "fur", "spots", "mane", "tail", "claws", "digitigrade", "fang necklace", "skull pauldron", "hyena cub", "bones"],
        "pose": "one foot on a heap of bones, cracking a whip, holding a haunch out of reach of a cub"}
INFO = {}


def build():
    return rustmodel.build("gnoll_pack_lord", INFO)  # dnd-models/src/models/gnoll_pack_lord.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnoll_pack_lord.py",
#  "items": [
#   {"id": "detail:gnoll_pack_lord", "name": "Gnoll Pack Lord", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.8, "hp": 49, "armor_class": 15, "challenge": 2.0, "stat_block": "Gnoll Pack Lord (Monster Manual 2024)", "engraved": "HP 49",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss", "desert", "forest", "grassland", "hills", "jungle", "mountain", "urban"],
#     "features": ["bones", "claws", "digitigrade", "fang necklace", "fur", "hyena cub", "hyena head", "mane", "skull pauldron", "spots", "tail"],
#     "gear": ["belt", "haunch of meat", "quiver", "skull trophies", "torc"],
#     "pose": ["one foot on a heap of bones, cracking a whip, holding a haunch out of reach of a cub"],
#     "race": ["gnoll"],
#     "role": ["pack leader"],
#     "weapons": ["bone javelin", "bone whip"]}}
#  ]}
# ///
