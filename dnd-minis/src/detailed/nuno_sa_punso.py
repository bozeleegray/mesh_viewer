"""Nuno sa punso, Small, 25 mm base: the old man of the mound of Philippine folklore, a dwarf-like spirit who lives
in an ant or termite mound and curses those who disturb it, often by spitting at them. Somebody has kicked his
mound. He sits on its top with the evidence, a slipper, in his right hand, a staff in his left, his lips pursed
to spit.

- Small, bony body with a large bald head, large ears, bushy brows and a beard down to his lap.
- An offering of bananas lies at his door; it will not be enough.

Base: the termite mound with its passages, a door and the dent of the kick, on trodden earth.

FDM: thicker tips, cords and teeth; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nuno sa punso", "diam": 25.0, "size": "S", "height": 19.4, "color": (150, 112, 74)}
TAGS = {"category": "monster",
        "race": "nuno sa punso",
        "creature_type": "fey",
        "role": "old man of the mound",
        "weapons": ["curse", "staff"],
        "gear": ["slipper", "staff", "loincloth"],
        "armor": "none",
        "features": ["long beard", "large ears", "termite mound", "kicked dent", "banana offering", "ants"],
        "pose": "seated on his mound, a slipper raised, about to spit"}
INFO = {}


def build():
    return rustmodel.build("nuno_sa_punso", INFO)  # dnd-models/src/models/nuno_sa_punso.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nuno_sa_punso.py",
#  "items": [
#   {"id": "detail:nuno_sa_punso", "name": "Nuno sa punso", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.4, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["ants", "banana offering", "kicked dent", "large ears", "long beard", "termite mound"],
#     "gear": ["loincloth", "slipper", "staff"],
#     "origin": ["philippine"],
#     "pose": ["seated on his mound, a slipper raised, about to spit"],
#     "race": ["nuno sa punso"],
#     "role": ["old man of the mound"],
#     "weapons": ["curse", "staff"]}}
#  ]}
# ///
