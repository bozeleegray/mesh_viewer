"""Mokele-mbembe, Large, 50 mm base: the water animal of Central African folklore from the Congo Basin, as large as
an elephant, with smooth brownish-gray skin, a long bendy neck, a long tail, short legs with three claws, a
single horn and a frill like a cock's comb. It eats plants, lives in caves in the river bank, and canoes that
come near it are doomed; expeditions have looked for it since the 1980s. It stands in the river behind a canoe
with two explorers and looks over their heads to see what they are looking for.

- Heavy body half in the water, neck in an S, the tail rising from the water beside the canoe; strands of
  creeper hang from its mouth.
- The explorers sit in a dugout with a crate and a coil of rope: one searches the far bank with binoculars, the
  other studies a map.

Base: the river with rings, lily pads, reeds and a dead tree.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mokele-mbembe", "diam": 50.0, "size": "L", "height": 27.4, "color": (104, 92, 80)}
TAGS = {"category": "monster",
        "race": "mokele-mbembe",
        "creature_type": "beast",
        "role": "plant-eating river giant",
        "weapons": ["tail", "bulk"],
        "gear": [],
        "armor": "none",
        "features": ["long neck", "single horn", "comb", "long tail", "dugout canoe", "explorers", "binoculars", "map", "lily pads"],
        "pose": "standing in the river, looking over an expedition"}
INFO = {}


def build():
    return rustmodel.build("mokele_mbembe", INFO)  # dnd-models/src/models/mokele_mbembe.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mokele_mbembe.py",
#  "items": [
#   {"id": "detail:mokele_mbembe", "name": "Mokele-mbembe", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.4, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["jungle", "swamp", "water"],
#     "features": ["binoculars", "comb", "dugout canoe", "explorers", "lily pads", "long neck", "long tail", "map", "single horn"],
#     "origin": ["african"],
#     "pose": ["standing in the river, looking over an expedition"],
#     "race": ["mokele-mbembe"],
#     "role": ["plant-eating river giant"],
#     "weapons": ["bulk", "tail"]}}
#  ]}
# ///
