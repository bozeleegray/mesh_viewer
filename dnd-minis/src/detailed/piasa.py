"""Piasa (#2583), Large, 50 mm base: the creature of the paintings on a bluff above the Mississippi near Alton,
Illinois, which Marquette recorded in 1673: horned and covered with scales. Sketches of 1678 show four legs, a body
half that of a cat and an antlered head; the wings came later and are left out. It sits on its bluff above the river
with the tail wound about it. An original design, not a copy of a mural.

Seated body with overlapping scales and belly plates, cat-like head with antlers, fangs and a beard, scaled tail that
runs round the whole figure. Base: layers of limestone in water, loose rocks.

FDM: larger scales, thicker antlers, fangs and fins.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used
as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Piasa", "diam": 50.0, "size": "L", "height": 43.5, "color": (150, 72, 54)}
TAGS = {"category": "monster",
        "race": "piasa",
        "creature_type": "monstrosity",
        "role": "guardian",
        "weapons": ["claws", "bite", "antlers"],
        "gear": [],
        "armor": "none",
        "features": ["antlers", "scales", "very long tail", "limestone bluff"],
        "pose": "sitting on a bluff above the river, its tail wound about it"}
INFO = {}


def build():
    return rustmodel.build("piasa", INFO)  # dnd-models/src/models/piasa.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/piasa.py",
#  "items": [
#   {"id": "detail:piasa", "name": "Piasa", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 43.5, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["hills", "water"],
#     "features": ["antlers", "limestone bluff", "scales", "very long tail"],
#     "origin": ["native american"],
#     "pose": ["sitting on a bluff above the river, its tail wound about it"],
#     "race": ["piasa"],
#     "role": ["guardian"],
#     "weapons": ["antlers", "bite", "claws"]}}
#  ]}
# ///
