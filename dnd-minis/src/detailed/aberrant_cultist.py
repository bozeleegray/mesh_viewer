"""Aberrant Cultist (#1052), Medium, 25 mm base: tea with a tentacle.

Something from beyond the stars has moved into the right sleeve. One tentacle lashes out; the other one has taken up the tea
and sticks out its smallest tip while it does. The cultist, a hand at the temple, listens to a voice in the head. A third
eye on the brow, eyes stitched along the hem, more tentacles in the cracks of the floor.

Size, hit points 137, armor class 14 and challenge 8 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Aberrant Cultist", "diam": 25.0, "size": "M", "height": 28.8, "color": (92, 74, 120)}
TAGS = {"category": "monster",
        "race": "human",
        "creature_type": "humanoid",
        "role": "servant of the far realm",
        "weapons": ["tentacles"],
        "gear": ["robe", "teacup"],
        "armor": "none",
        "features": ["tentacles for an arm", "third eye", "eyes on the hem", "cracked floor"],
        "pose": "one tentacle lashing out, another one at tea, a hand at the temple"}
INFO = {}


def build():
    return rustmodel.build("aberrant_cultist", INFO)  # dnd-models/src/models/aberrant_cultist.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/aberrant_cultist.py",
#  "items": [
#   {"id": "detail:aberrant_cultist", "name": "Aberrant Cultist", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.8, "hp": 137, "armor_class": 14, "challenge": 8.0, "stat_block": "Aberrant Cultist (Monster Manual 2024)", "engraved": "HP 137",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["psychic", "slashing"],
#     "environment": ["ruins", "sewer", "temple", "underdark", "urban"],
#     "features": ["cracked floor", "eyes on the hem", "tentacles for an arm", "third eye"],
#     "gear": ["robe", "teacup"],
#     "pose": ["one tentacle lashing out, another one at tea, a hand at the temple"],
#     "race": ["human"],
#     "role": ["servant of the far realm"],
#     "weapons": ["tentacles"]}}
#  ]}
# ///
