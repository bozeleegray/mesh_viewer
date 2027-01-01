"""Gaasyendietha (#2583), Large, 50 mm base: the giant serpent of Haudenosaunee stories that lives in the deep water
of rivers and lakes, above all of Lake Ontario, flies on a trail of fire and spews flames. It bursts out of the lake,
coil over coil, and the fire it rides on carries it; two fish have no wish to stay.

Long body with rows of scales, belly plates and a crest of fins, head with open jaws and a tongue of flame, fluke at
the end of the tail. Base: water with rings, flames and two leaping fish.

FDM: fewer teeth, thicker fins and flames.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used
as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gaasyendietha", "diam": 50.0, "size": "L", "height": 44.2, "color": (70, 104, 98)}
TAGS = {"category": "monster",
        "race": "gaasyendietha",
        "creature_type": "dragon",
        "role": "predator",
        "weapons": ["bite", "fire breath"],
        "gear": [],
        "armor": "none",
        "features": ["giant serpent", "scales", "crest of fins", "trail of fire", "fire breath", "leaping fish"],
        "pose": "rising from a lake on flames, coil over coil"}
INFO = {}


def build():
    return rustmodel.build("gaasyendietha", INFO)  # dnd-models/src/models/gaasyendietha.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gaasyendietha.py",
#  "items": [
#   {"id": "detail:gaasyendietha", "name": "Gaasyendietha", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "environment": ["coast", "water"],
#     "features": ["crest of fins", "fire breath", "giant serpent", "leaping fish", "scales", "trail of fire"],
#     "origin": ["native american"],
#     "pose": ["rising from a lake on flames, coil over coil"],
#     "race": ["gaasyendietha"],
#     "role": ["predator"],
#     "weapons": ["bite", "fire breath"]}}
#  ]}
# ///
