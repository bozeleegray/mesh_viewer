"""Tiddalik, Large, 50 mm base: the frog of Australian Aboriginal mythology, from the Gunaikurnai people of South
Gippsland, that drank all the fresh water; the other animals had to make him laugh to get it back. He sits
swollen on the dried-out ground and tries not to laugh, one hand on his belly, the other raised to his mouth,
while the first water runs from the corners of his mouth.

- Body like a full water skin with warts, folded hind legs and padded toes; cheeks blown up, one eye squeezed
  shut, the other on the eel.
- Before him stands the eel Nabunum, tied in a knot; the wise owl watches from a dead stump.

Base: ground cracked into plates, a puddle, a withered shrub and stones.

FDM: thicker tips, cords and teeth; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, he faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tiddalik", "diam": 50.0, "size": "L", "height": 31.2, "color": (96, 136, 72)}
TAGS = {"category": "monster",
        "race": "tiddalik",
        "creature_type": "beast",
        "role": "frog that drank all water",
        "weapons": ["flood"],
        "gear": [],
        "armor": "none",
        "features": ["bloated body", "warts", "puffed cheeks", "knotted eel", "owl on a stump", "cracked ground", "withered shrub"],
        "pose": "squatting, one hand on the belly, holding back a laugh"}
INFO = {}


def build():
    return rustmodel.build("tiddalik", INFO)  # dnd-models/src/models/tiddalik.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tiddalik.py",
#  "items": [
#   {"id": "detail:tiddalik", "name": "Tiddalik", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 31.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["desert", "grassland", "water"],
#     "features": ["bloated body", "cracked ground", "knotted eel", "owl on a stump", "puffed cheeks", "warts", "withered shrub"],
#     "origin": ["australian"],
#     "pose": ["squatting, one hand on the belly, holding back a laugh"],
#     "race": ["tiddalik"],
#     "role": ["frog that drank all water"],
#     "weapons": ["flood"]}}
#  ]}
# ///
