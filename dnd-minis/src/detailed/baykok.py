"""Baykok (#2583), Medium, 25 mm base: the malevolent spirit of Ojibwe stories, starved to skin and bones with glowing
eyes, who flies shrieking through the forests of the Great Lakes and hunts warriors with invisible arrows or with a
club. It comes down on a fallen birch with the club raised. Its quiver is full, as far as anyone can tell.

Ribs, spine and hip bones under tight skin, skull-like face with an open mouth, long hair, breechcloth, ball-headed
club, quiver on a strap. Base: soil with a fallen birch.

FDM: fewer ribs and teeth, thicker bones, fingers and strands.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used
as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Baykok", "diam": 25.0, "size": "M", "height": 40.0, "color": (196, 188, 160)}
TAGS = {"category": "monster",
        "race": "baykok",
        "creature_type": "undead",
        "role": "stalker",
        "weapons": ["war club", "claws"],
        "gear": ["quiver"],
        "armor": "none",
        "features": ["skin and bones", "glowing eyes", "long hair", "quiver with invisible arrows", "fallen birch"],
        "pose": "landing on a log, club raised"}
INFO = {}


def build():
    return rustmodel.build("baykok", INFO)  # dnd-models/src/models/baykok.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/baykok.py",
#  "items": [
#   {"id": "detail:baykok", "name": "Baykok", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 40.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["coast", "forest"],
#     "features": ["fallen birch", "glowing eyes", "long hair", "quiver with invisible arrows", "skin and bones"],
#     "gear": ["quiver"],
#     "origin": ["native american"],
#     "pose": ["landing on a log, club raised"],
#     "race": ["baykok"],
#     "role": ["stalker"],
#     "weapons": ["claws", "war club"]}}
#  ]}
# ///
