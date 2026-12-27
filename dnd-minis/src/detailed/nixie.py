"""Nixie, Medium, 25 mm base: the water spirit of Norse and Germanic folklore (Nix, Nøkken, Näcken), who sits by
brooks and waterfalls and plays the fiddle so sweetly that his listeners walk into the water and drown. He sits
on a boulder in midstream, bare to the waist, head bent over the fiddle, the bow drawn across the strings and
his feet in the current.

Body on the human kit (`human.py`), trousers rolled to the knee, bare feet under water. Built here:
- Fiddle: waisted body, neck, scroll and strings, held at the left shoulder; the bow in the right fist.
- Hair and beard: long wet strands down the back and over the shoulders, a chin beard, a water-lily.

Base (earth): a brook with ripples round his shins, boulders, lily pads and reeds.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Nixie", "diam": 25.0, "size": "M", "height": 20.0, "color": (96, 128, 124)}
TAGS = {"category": "monster", "race": "nixie", "creature_type": "fey", "role": "lure",
        "weapons": ["enchanted music"], "gear": ["fiddle", "bow", "trousers"], "armor": "none",
        "features": ["long wet hair", "beard", "water lily", "brook", "reeds"], "pose": "seated on a boulder, playing the fiddle"}
INFO = {}


def build():
    return rustmodel.build("nixie", INFO)  # dnd-models/src/models/nixie.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nixie.py",
#  "items": [
#   {"id": "detail:nixie", "name": "Nixie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/nixie.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "water"],
#     "features": ["beard", "brook", "long wet hair", "reeds", "water lily"],
#     "gear": ["bow", "fiddle", "trousers"],
#     "origin": ["germanic", "norse"],
#     "pose": ["seated on a boulder, playing the fiddle"],
#     "race": ["nixie"],
#     "role": ["lure"],
#     "weapons": ["enchanted music"]}}
#  ]}
# ///
