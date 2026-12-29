"""Inkanyamba, Large, 50 mm base: the great serpent with the head of a horse in Zulu and Xhosa folklore of South
Africa, said to live in the pool below Howick Falls; storms and whirlwinds that take the roofs off houses are
its anger, and a false pool that deceived it makes it angriest. It rises from the water in one and a half coils
round a whirlwind; it has found the washtub, and carries the roof of the house on the tip of its tail.

- Horse's head with open mouth, a mane of fins that runs on as dorsal fins, small slanting scales.
- The roof is a thatched cone with broken rafters; the washtub has a scrubbing board and a wet shirt over its
  rim.

Base: the pool with rings, rocks and reeds, and a whirlwind of water that supports the neck.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Inkanyamba", "diam": 50.0, "size": "L", "height": 38.6, "color": (58, 96, 104)}
TAGS = {"category": "monster",
        "race": "inkanyamba",
        "creature_type": "monstrosity",
        "role": "storm serpent",
        "weapons": ["bite", "whirlwind"],
        "gear": ["thatched roof"],
        "armor": "none",
        "features": ["horse's head", "dorsal fins", "coils", "whirlwind", "washtub"],
        "pose": "rising in coils round a whirlwind, a roof on the tip of the tail"}
INFO = {}


def build():
    return rustmodel.build("inkanyamba", INFO)  # dnd-models/src/models/inkanyamba.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/inkanyamba.py",
#  "items": [
#   {"id": "detail:inkanyamba", "name": "Inkanyamba", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.6, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["hills", "mountain", "water"],
#     "features": ["coils", "dorsal fins", "horse's head", "washtub", "whirlwind"],
#     "gear": ["thatched roof"],
#     "origin": ["african"],
#     "pose": ["rising in coils round a whirlwind, a roof on the tip of the tail"],
#     "race": ["inkanyamba"],
#     "role": ["storm serpent"],
#     "weapons": ["bite", "whirlwind"]}}
#  ]}
# ///
