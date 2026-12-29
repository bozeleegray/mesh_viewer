"""Lightning bird, Medium, 25 mm base: the impundulu of Zulu folklore in South Africa, a black and white bird of
prey the size of a person that calls thunder and lightning, the familiar of a witch and a drinker of blood;
weapons do not harm it, only fire destroys it. It stands on the tree it has just struck, wings raised, lightning
running down the trunk from its talons.

- Feathers in rows on the body and the neck, wings with primaries, secondaries and coverts, a fanned tail, a
  swept crest; a collar of beads from its mistress.
- Two spears that were thrown at it lie below, their blades bent at a right angle.

Base: a split and charred trunk with splinters, on trodden earth with grass and a stone.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Lightning bird", "diam": 25.0, "size": "M", "height": 28.0, "color": (52, 54, 64)}
TAGS = {"category": "monster",
        "race": "lightning bird",
        "creature_type": "monstrosity",
        "role": "familiar that calls storms",
        "weapons": ["talons", "beak", "lightning"],
        "gear": ["bead collar"],
        "armor": "none",
        "features": ["raised wings", "crest", "lightning bolts", "split trunk", "bent spears"],
        "pose": "standing on a struck tree, wings raised"}
INFO = {}


def build():
    return rustmodel.build("lightning_bird", INFO)  # dnd-models/src/models/lightning_bird.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lightning_bird.py",
#  "items": [
#   {"id": "detail:lightning_bird", "name": "Lightning bird", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["bent spears", "crest", "lightning bolts", "raised wings", "split trunk"],
#     "gear": ["bead collar"],
#     "origin": ["african"],
#     "pose": ["standing on a struck tree, wings raised"],
#     "race": ["lightning bird"],
#     "role": ["familiar that calls storms"],
#     "weapons": ["beak", "lightning", "talons"]}}
#  ]}
# ///
