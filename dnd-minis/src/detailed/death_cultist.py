"""Death Cultist (#1052), Medium, 25 mm base: the skull is still answering.

One question was put to the skull, at midnight, and it is still answering. The cultist leans on the dread scythe with eyes
half shut; a spider has had the time to spin a web between the haft and the shoulder. Splint armor, a torn cape. Base: a
headstone, bones, candles burnt down to stumps.

Size, hit points 127, armor class 17 and challenge 8 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Death Cultist", "diam": 25.0, "size": "M", "height": 29.3, "color": (70, 70, 78)}
TAGS = {"category": "monster",
        "race": "human",
        "creature_type": "humanoid",
        "role": "servant of death",
        "weapons": ["scythe"],
        "gear": ["torn cape", "skull", "candles"],
        "armor": "splint",
        "features": ["talking skull", "spider web", "spider", "headstone", "bones"],
        "pose": "leaning on a scythe, bored, a talking skull on the palm"}
INFO = {}


def build():
    return rustmodel.build("death_cultist", INFO)  # dnd-models/src/models/death_cultist.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_cultist.py",
#  "items": [
#   {"id": "detail:death_cultist", "name": "Death Cultist", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.3, "hp": 127, "armor_class": 17, "challenge": 8.0, "stat_block": "Death Cultist (Monster Manual 2024)", "engraved": "HP 127",
#    "tags": {
#     "armor": ["splint"],
#     "creature_type": ["humanoid"],
#     "damage": ["necrotic", "psychic", "slashing"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb", "urban"],
#     "features": ["bones", "headstone", "spider", "spider web", "talking skull"],
#     "gear": ["candles", "skull", "torn cape"],
#     "pose": ["leaning on a scythe, bored, a talking skull on the palm"],
#     "race": ["human"],
#     "role": ["servant of death"],
#     "weapons": ["scythe"]}}
#  ]}
# ///
