"""Adze, Medium, 25 mm base: the vampire of Ewe folklore in Togo and Ghana, West Africa, which flies as a firefly,
slips through keyholes and sucks the blood of sleepers, and turns into a human when it is caught. It is half
through the keyhole and half through the change: the end of the firefly's body is still in the lock while the
human in front of it tiptoes over the threshold with a finger on the lips.

- Human body on the posing kit with a hip cloth; faceted eyes, antennae, lifted wing cases, two veined wings and
  the ringed abdomen of a firefly.
- The sleeper's sandals and an oil lamp stand by the door.

Base: the front of a plank door with carved lozenges, a lock plate and a threshold.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adze", "diam": 25.0, "size": "M", "height": 27.0, "color": (96, 66, 48)}
TAGS = {"category": "monster",
        "race": "adze",
        "creature_type": "undead",
        "role": "vampire in the shape of a firefly",
        "weapons": ["bite"],
        "gear": ["hip cloth"],
        "armor": "none",
        "features": ["firefly wings", "wing cases", "antennae", "faceted eyes", "ringed abdomen", "door with a keyhole", "oil lamp", "sandals"],
        "pose": "tiptoeing through a keyhole, a finger on the lips"}
INFO = {}


def build():
    return rustmodel.build("adze", INFO)  # dnd-models/src/models/adze.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adze.py",
#  "items": [
#   {"id": "detail:adze", "name": "Adze", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["forest", "grassland", "urban"],
#     "features": ["antennae", "door with a keyhole", "faceted eyes", "firefly wings", "oil lamp", "ringed abdomen", "sandals", "wing cases"],
#     "gear": ["hip cloth"],
#     "origin": ["african"],
#     "pose": ["tiptoeing through a keyhole, a finger on the lips"],
#     "race": ["adze"],
#     "role": ["vampire in the shape of a firefly"],
#     "weapons": ["bite"]}}
#  ]}
# ///
