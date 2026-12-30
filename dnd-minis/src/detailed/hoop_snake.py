"""Hoop snake, Medium, 25 mm base: the snake of American, Canadian and Australian folklore that takes its tail in its
jaws and rolls after its prey like a wheel. This one has come to a stop, with a stone before and behind it, and a
mouse gets its breath back inside the hoop, where it had run along as in a treadmill.

- Hoop 19 mm high, thinnest where the tail enters the jaws; rows of scales with raised saddles across the back.
- Flat, stern head with fangs on either side of the tail.

Base: bare earth with the track of the wheel, stones and grass.

FDM: the finest scales are shallower.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hoop snake", "diam": 25.0, "size": "M", "height": 19.1, "color": (150, 120, 70)}
TAGS = {"category": "monster",
        "race": "hoop snake",
        "creature_type": "monstrosity",
        "role": "rolling predator",
        "weapons": ["bite"],
        "gear": [],
        "armor": "none",
        "features": ["hoop", "tail in its jaws", "scales", "mouse", "stone chocks"],
        "pose": "parked upright as a wheel, its tail in its jaws"}
INFO = {}


def build():
    return rustmodel.build("hoop_snake", INFO)  # dnd-models/src/models/hoop_snake.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hoop_snake.py",
#  "items": [
#   {"id": "detail:hoop_snake", "name": "Hoop snake", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.1, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["hoop", "mouse", "scales", "stone chocks", "tail in its jaws"],
#     "origin": ["american", "australian"],
#     "pose": ["parked upright as a wheel, its tail in its jaws"],
#     "race": ["hoop snake"],
#     "role": ["rolling predator"],
#     "weapons": ["bite"]}}
#  ]}
# ///
