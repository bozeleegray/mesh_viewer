"""Yamabiko, Small, 25 mm base: the mountain echo of Japanese folklore, a shaggy little ape-like spirit of
the mountains that answers back whenever someone shouts in the valleys; the echo is its voice. It squats on
the lip of a mountain crag, leaning out with both hands cupped round its wide mouth as it hollers back
across the valley, its shaggy coat blowing, long arms and a short tail, a twisted pine clinging to the rock
beside it.

Built directly as one signed-distance field in the 25 mm frame: a stepped crag of rock ledges; a squat
ape-like body with a shaggy coat (locks of fur), long arms bent up to the face, hands cupped round a wide
open mouth, a round face with a broad nose, big round ears and bright eyes under a fringe, short bowed legs
with gripping feet on the ledge, a short tail; a little twisted pine growing from a crack.

Base (rocky): a mountain crag.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yamabiko", "diam": 25.0, "size": "S", "height": 15.0, "color": (150, 120, 90)}
TAGS = {"category": "monster", "race": "yamabiko", "creature_type": "fey", "role": "echo",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["echo spirit", "shaggy coat", "cupped hands", "big ears"],
        "pose": "squatting on a crag, hands cupped to its mouth, hollering"}
INFO = {}


def build():
    return rustmodel.build("yamabiko", INFO)  # dnd-models/src/models/yamabiko.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yamabiko.py",
#  "items": [
#   {"id": "detail:yamabiko", "name": "Yamabiko", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/yamabiko.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["big ears", "cupped hands", "echo spirit", "shaggy coat"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a crag, hands cupped to its mouth, hollering"],
#     "race": ["yamabiko"],
#     "role": ["echo"]}}
#  ]}
# ///
