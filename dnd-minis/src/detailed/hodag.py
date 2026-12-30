"""Hodag, Large, 50 mm base: the horned beast of American folklore from Rhinelander, Wisconsin, described in the
newspapers of 1893 with the head of a frog, the grinning face of a giant elephant, thick short legs with huge claws,
the back of a dinosaur and a long tail with spears at the end; it was a hoax. It holds still, grinning, before a
plate camera on a tripod. Of the photographer only a hat and a boot are left.

- Low, broad body with an uneven hide, a row of spines along the back and three spears at the end of the tail.
- Wide head with a bull's horns, tusks, two rows of teeth and bulging eyes.

Base: forest soil with a sawn stump, grass, the hat and the boot.

FDM: fewer teeth and spines, thicker tips, no folds in the bellows.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hodag", "diam": 50.0, "size": "L", "height": 18.2, "color": (84, 110, 62)}
TAGS = {"category": "monster",
        "race": "hodag",
        "creature_type": "monstrosity",
        "role": "horned brute",
        "weapons": ["horns", "claws", "bite", "tail"],
        "gear": [],
        "armor": "none",
        "features": ["horns", "tusks", "grin", "spined back", "speared tail", "plate camera"],
        "pose": "standing still for its photograph"}
INFO = {}


def build():
    return rustmodel.build("hodag", INFO)  # dnd-models/src/models/hodag.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hodag.py",
#  "items": [
#   {"id": "detail:hodag", "name": "Hodag", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 18.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "swamp"],
#     "features": ["grin", "horns", "plate camera", "speared tail", "spined back", "tusks"],
#     "origin": ["american"],
#     "pose": ["standing still for its photograph"],
#     "race": ["hodag"],
#     "role": ["horned brute"],
#     "weapons": ["bite", "claws", "horns", "tail"]}}
#  ]}
# ///
