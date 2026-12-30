"""Axehandle hound, Medium, 25 mm base: the dog of American folklore from Minnesota and Wisconsin with a head shaped
like the blade of an axe and a body shaped like its handle; it eats the axe handles that are left out at night, but
not those of red oak. It has a chewed handle between its teeth. The axe in the stump has a handle of red oak and is
untouched.

- Slim body that swells toward the head like a helve, short legs, a whip of a tail and long ears.
- Head as an axe blade 1 mm thick at the edge, with the poll behind.

Base: forest soil with a sawn stump, the axe, crumbs of wood and grass.

FDM: thicker edge and tail.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Axehandle hound", "diam": 25.0, "size": "M", "height": 13.0, "color": (140, 92, 54)}
TAGS = {"category": "monster",
        "race": "axehandle hound",
        "creature_type": "monstrosity",
        "role": "scavenger",
        "weapons": ["bite"],
        "gear": ["axe handle"],
        "armor": "none",
        "features": ["axe-blade head", "long ears", "stump with axe", "wood crumbs"],
        "pose": "standing with a chewed axe handle between its teeth"}
INFO = {}


def build():
    return rustmodel.build("axehandle_hound", INFO)  # dnd-models/src/models/axehandle_hound.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/axehandle_hound.py",
#  "items": [
#   {"id": "detail:axehandle_hound", "name": "Axehandle hound", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "grassland"],
#     "features": ["axe-blade head", "long ears", "stump with axe", "wood crumbs"],
#     "gear": ["axe handle"],
#     "origin": ["american"],
#     "pose": ["standing with a chewed axe handle between its teeth"],
#     "race": ["axehandle hound"],
#     "role": ["scavenger"],
#     "weapons": ["bite"]}}
#  ]}
# ///
