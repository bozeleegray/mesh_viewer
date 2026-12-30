"""Gnoll Pack Lord (#1058), Medium, 25 mm base: the best piece belongs to the leader.

He cracks his bone whip over the pack and holds up a haunch as his share. A pup on a rock has its teeth in the other end and has never
heard of rank.

Hyena's head with round ears, a mane, digitigrade legs, fur, a brush of a tail; a whip of vertebrae on a tibia that runs behind him down
to the ground, three bone javelins in a hide case, a loincloth. Base: trodden earth with a rock.

Size, hit points 49, armor class 15 and challenge 2 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD 5.1
or 5.2. Bone Whip and Bone Javelin are the weapons of the stat block; claiming the best of the spoils is in its description.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gnoll Pack Lord", "diam": 25.0, "size": "M", "height": 28.5, "color": (156, 128, 88)}
TAGS = {"category": "monster",
        "race": "gnoll",
        "creature_type": "fiend",
        "role": "pack leader",
        "weapons": ["bone whip", "bone javelins"],
        "gear": ["haunch of meat", "hide case", "strap"],
        "armor": "hide",
        "features": ["mane", "fur", "digitigrade", "round ears", "tail", "loincloth", "hyena pup"],
        "pose": "cracking a whip overhead, holding up a haunch that a pup hangs on to"}
INFO = {}


def build():
    return rustmodel.build("gnoll_pack_lord", INFO)  # dnd-models/src/models/gnoll_pack_lord.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnoll_pack_lord.py",
#  "items": [
#   {"id": "detail:gnoll_pack_lord", "name": "Gnoll Pack Lord", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.5, "hp": 49, "armor_class": 15, "challenge": 2.0, "stat_block": "Gnoll Pack Lord (Monster Manual 2024)", "engraved": "HP 49",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["desert", "forest", "grassland", "hills"],
#     "features": ["digitigrade", "fur", "hyena pup", "loincloth", "mane", "round ears", "tail"],
#     "gear": ["haunch of meat", "hide case", "strap"],
#     "pose": ["cracking a whip overhead, holding up a haunch that a pup hangs on to"],
#     "race": ["gnoll"],
#     "role": ["pack leader"],
#     "weapons": ["bone javelins", "bone whip"]}}
#  ]}
# ///
