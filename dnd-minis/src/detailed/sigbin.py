"""Sigbin, Medium, 25 mm base: the creature of Philippine folklore that comes out at night to suck the blood of its
victims from their shadows; it walks backwards with its head lowered between its hind legs, claps its very large
ears like a pair of hands and has a tail like a whip. It stalks forward rump first, the head looking out from
between the hind legs, the ears spread like two hands about to clap, the whip of its tail curling over its back.

- Goat-like, hornless body on cloven hooves with a short coat, bare ribs and a knobbed spine; long face with
  fangs outside the lips.
- Behind it stands the clay jar that its owners keep it in, with the lid knocked off and a heart-shaped charm on
  a cord.

Base: bare earth with hoof prints that lead the wrong way, and stones.

FDM: thicker tips, cords and teeth; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it walks toward -Y, rump first.
"""
from detailkit import rustmodel

META = {"name": "Sigbin", "diam": 25.0, "size": "M", "height": 14.5, "color": (104, 84, 72)}
TAGS = {"category": "monster",
        "race": "sigbin",
        "creature_type": "monstrosity",
        "role": "nocturnal bloodsucker",
        "weapons": ["bite"],
        "gear": [],
        "armor": "none",
        "features": ["huge ears", "whip tail", "backward gait", "fangs", "cloven hooves", "clay jar", "heart amulet"],
        "pose": "walking backwards, the head lowered between the hind legs"}
INFO = {}


def build():
    return rustmodel.build("sigbin", INFO)  # dnd-models/src/models/sigbin.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sigbin.py",
#  "items": [
#   {"id": "detail:sigbin", "name": "Sigbin", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.5, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "jungle", "swamp"],
#     "features": ["backward gait", "clay jar", "cloven hooves", "fangs", "heart amulet", "huge ears", "whip tail"],
#     "origin": ["philippine"],
#     "pose": ["walking backwards, the head lowered between the hind legs"],
#     "race": ["sigbin"],
#     "role": ["nocturnal bloodsucker"],
#     "weapons": ["bite"]}}
#  ]}
# ///
