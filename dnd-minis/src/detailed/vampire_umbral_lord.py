"""Vampire Umbral Lord (#1083), Medium, 25 mm base: the void has excellent manners when it is asked properly.

Over the lord's palm hangs a hole in the world with too many arms. One more has come up through the floor of the crypt, to hold the
glass. The other hand is already pointing at somebody's life.

A crown of thorns, a collar as high as the crown, lace at throat and cuffs, a long coat, and a cape with the ribs of a wing that
ends in points on the slabs.

Hit points 187, armor class 16 and challenge 15 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD
5.1 or 5.2. Hunger of Hadar and Sickening Ray are in the stat block; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Vampire Umbral Lord", "diam": 25.0, "size": "M", "height": 29.7, "color": (74, 34, 60)}
TAGS = {"category": "monster",
        "race": "vampire",
        "creature_type": "undead",
        "role": "lord",
        "weapons": ["claws", "magic"],
        "gear": ["crown", "cape", "high collar", "long coat", "jabot", "goblet"],
        "armor": "none",
        "features": ["void sphere", "tentacles", "tentacle serving a goblet", "cracked crypt floor", "fangs"],
        "pose": "void sphere over the raised palm, the other claw pointing"}
INFO = {}


def build():
    return rustmodel.build("vampire_umbral_lord", INFO)  # dnd-models/src/models/vampire_umbral_lord.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vampire_umbral_lord.py",
#  "items": [
#   {"id": "detail:vampire_umbral_lord", "name": "Vampire Umbral Lord", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.7, "hp": 187, "armor_class": 16, "challenge": 15.0, "stat_block": "Vampire Umbral Lord (Monster Manual 2024)", "engraved": "HP 187",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic", "slashing"],
#     "environment": ["shadowfell", "tomb", "underdark"],
#     "features": ["cracked crypt floor", "fangs", "tentacle serving a goblet", "tentacles", "void sphere"],
#     "gear": ["cape", "crown", "goblet", "high collar", "jabot", "long coat"],
#     "immunity": ["cold", "necrotic"],
#     "pose": ["void sphere over the raised palm, the other claw pointing"],
#     "race": ["vampire"],
#     "role": ["lord"],
#     "weapons": ["claws", "magic"]}}
#  ]}
# ///
