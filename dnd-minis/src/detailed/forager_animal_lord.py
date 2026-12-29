"""Forager Animal Lord (#1044), Medium, 25 mm base: the stag among the lords of the beasts, who keeps open house.

A stag's head on a bare-chested man with hooves; the sun stands between his antlers. A wren sits on his finger, another one
has built its nest in the antlers, and he holds out a palm of berries to a rabbit. The rabbit would rather have his skirt of leaves
and has the hem between its teeth.

Mane on the neck, shaggy shanks, a mantle and a skirt of leaves on a girdle of vines, a torc, a ring on either upper arm.
Meadow base: grass and two mushrooms.

Size, hit points 323, armor class 19 and challenge 20 from the Monster Manual (2024), as listed on aidedd.org and Roll20; no such
stat block in SRD 5.1 or 5.2. The stag is one of the forms that the book lists for the forager (as read on Roll20).

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Forager Animal Lord", "diam": 25.0, "size": "M", "height": 30.0, "color": (150, 112, 78)}
TAGS = {"category": "monster",
        "race": "animal lord",
        "creature_type": "celestial",
        "role": "lord of the foragers",
        "weapons": ["hooves"],
        "gear": ["skirt of leaves", "torc", "arm rings"],
        "armor": "none",
        "features": ["stag head", "antlers", "sun disc", "hooves", "bare chest", "wren", "nest", "rabbit", "berries"],
        "pose": "standing, a palm of berries held out, a wren on the other hand"}
INFO = {}


def build():
    return rustmodel.build("forager_animal_lord", INFO)  # dnd-models/src/models/forager_animal_lord.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/forager_animal_lord.py",
#  "items": [
#   {"id": "detail:forager_animal_lord", "name": "Forager Animal Lord", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "hp": 323, "armor_class": 19, "challenge": 20.0, "stat_block": "Forager Animal Lord (Monster Manual 2024)", "engraved": "HP 323",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["force", "radiant", "slashing"],
#     "environment": ["astral-plane", "feywild", "forest", "grassland"],
#     "features": ["antlers", "bare chest", "berries", "hooves", "nest", "rabbit", "stag head", "sun disc", "wren"],
#     "gear": ["arm rings", "skirt of leaves", "torc"],
#     "pose": ["standing, a palm of berries held out, a wren on the other hand"],
#     "race": ["animal lord"],
#     "resistance": ["cold", "fire", "necrotic", "psychic", "radiant"],
#     "role": ["lord of the foragers"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
