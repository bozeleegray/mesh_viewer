"""Flying Head (#2583), Large, 50 mm base: the cannibal spirit of Haudenosaunee and Wyandot stories, a head larger
than the tallest man with long dark hair, terrible eyes and a mouth full of fangs; some tell of wings and talons. It
was put to flight by a woman who roasted acorns: it took them for live coals. Here it has landed beside her fire and
stares at the acorns.

Head with sunken eyes, two rows of fangs, strands of hair blown back, short feathered wings and two taloned feet on a
rock. Base: soil, a ring of stones with a fire, acorns on a flat stone.

FDM: fewer fangs, feathers and strands, thicker tips.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used
as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Flying Head", "diam": 50.0, "size": "L", "height": 39.9, "color": (96, 74, 66)}
TAGS = {"category": "monster",
        "race": "flying head",
        "creature_type": "monstrosity",
        "role": "brute",
        "weapons": ["bite", "talons"],
        "gear": [],
        "armor": "none",
        "features": ["giant head", "long black hair", "fangs", "feathered wings", "talons", "acorns at a fire"],
        "pose": "perched on a rock, staring at a fire"}
INFO = {}


def build():
    return rustmodel.build("flying_head", INFO)  # dnd-models/src/models/flying_head.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flying_head.py",
#  "items": [
#   {"id": "detail:flying_head", "name": "Flying Head", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 39.9, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "hills"],
#     "features": ["acorns at a fire", "fangs", "feathered wings", "giant head", "long black hair", "talons"],
#     "origin": ["native american"],
#     "pose": ["perched on a rock, staring at a fire"],
#     "race": ["flying head"],
#     "role": ["brute"],
#     "weapons": ["bite", "talons"]}}
#  ]}
# ///
