"""Muldjewangk, Large, 50 mm base: the water creature of the Ngarrindjeri in the Aboriginal folklore of the Murray
River and Lake Alexandrina in South Australia: it hides under floating clumps of weed, wrecks fishing nets and
takes hold of boats. A steamboat captain is said to have shot at two great hands that had gripped the hull of
his vessel. It has risen from the river with the steamer in both hands and takes a closer look at it.

- Broad fish's face with barbels, gills on the neck, a mat of wet weed on the head with ribbons down to the
  water; webbed fingers round the keel, thumbs on the deck; fins on the forearms and a fluke behind.
- The paddle steamer, 31 mm long, has paddle boxes, a deckhouse in two stories and a smoking funnel; the captain
  stands on the roof with a raised fist and a gun.

Base: the river with rings, reeds and a torn net with its corks.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Muldjewangk", "diam": 50.0, "size": "L", "height": 32.8, "color": (70, 104, 86)}
TAGS = {"category": "monster",
        "race": "muldjewangk",
        "creature_type": "monstrosity",
        "role": "river giant",
        "weapons": ["grip"],
        "gear": ["paddle steamer"],
        "armor": "none",
        "features": ["webbed hands", "weed over the head", "barbels", "gills", "tail fluke", "torn net", "captain with a gun"],
        "pose": "risen from the water, lifting a steamer with both hands"}
INFO = {}


def build():
    return rustmodel.build("muldjewangk", INFO)  # dnd-models/src/models/muldjewangk.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/muldjewangk.py",
#  "items": [
#   {"id": "detail:muldjewangk", "name": "Muldjewangk", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.8, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["swamp", "water"],
#     "features": ["barbels", "captain with a gun", "gills", "tail fluke", "torn net", "webbed hands", "weed over the head"],
#     "gear": ["paddle steamer"],
#     "origin": ["australian"],
#     "pose": ["risen from the water, lifting a steamer with both hands"],
#     "race": ["muldjewangk"],
#     "role": ["river giant"],
#     "weapons": ["grip"]}}
#  ]}
# ///
