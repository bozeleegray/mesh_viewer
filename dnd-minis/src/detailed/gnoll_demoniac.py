"""Gnoll Demoniac (#1058), Medium, 25 mm base: the hunger has got a mouth of its own, and it is busy with an adventurer.

- Pose: feet apart, arms flung out with fire standing in the palms, head thrown back in a roar.
- Belly: a second mouth with crooked teeth. One leg of an adventurer still sticks out, sole first; the sole has a hole
  and the big toe looks through it.
- Corruption: ringed horns behind the ears, three more eyes on each side of the head, spines down the back and out of
  shoulders and elbows, snapped shackles.
- Base: cracked ground with the other boot, still standing, the broken shield and the sword.

Statistics: Gnoll Demoniac from the Monster Manual (2024), as listed on aidedd.org (AC 16, HP 135, CR 8); no such stat
block in SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. Conventions: millimeters, Z
up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Gnoll Demoniac", "diam": 25.0, "size": "M", "height": 28.6, "color": (112, 74, 68)}
TAGS = {"category": "monster", "race": "gnoll", "creature_type": "fiend", "role": "demon-touched",
        "weapons": ["claws", "abyssal fire"], "gear": ["broken shackles", "belt"], "armor": "none",
        "features": ["hyena head", "horns", "extra eyes", "spines", "second mouth", "fur", "tail", "claws", "digitigrade", "swallowed adventurer", "empty boot", "broken shield"],
        "pose": "roaring, arms flung out, fire in both hands"}
INFO = {}


def build():
    return rustmodel.build("gnoll_demoniac", INFO)  # dnd-models/src/models/gnoll_demoniac.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnoll_demoniac.py",
#  "items": [
#   {"id": "detail:gnoll_demoniac", "name": "Gnoll Demoniac", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.6, "hp": 135, "armor_class": 16, "challenge": 8.0, "stat_block": "Gnoll Demoniac (Monster Manual 2024)", "engraved": "HP 135",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["necrotic", "poison"],
#     "environment": ["abyss", "desert", "forest", "grassland", "hills", "jungle", "mountain", "urban"],
#     "features": ["broken shield", "claws", "digitigrade", "empty boot", "extra eyes", "fur", "horns", "hyena head", "second mouth", "spines", "swallowed adventurer", "tail"],
#     "gear": ["belt", "broken shackles"],
#     "pose": ["roaring, arms flung out, fire in both hands"],
#     "race": ["gnoll"],
#     "role": ["demon-touched"],
#     "weapons": ["abyssal fire", "claws"]}}
#  ]}
# ///
