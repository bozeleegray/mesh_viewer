"""Jackalope, Small, 25 mm base: the jackrabbit with the horns of an antelope from the tall tales of American folklore,
at home in Wyoming, often shown with antlers; the town of Douglas issues licenses to hunt it. It has taken a
hunter's license and hat, and shows the paper to whoever asks.

- Upright hare with a coat of fur locks, long ears, two-tined antlers and long hind feet.
- The license has a heading, a rabbit's head, lines and a seal.

Base: prairie soil with the hunter's hat, grass and a stone.

FDM: thicker antlers and teeth, fewer locks, no ears on the picture.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jackalope", "diam": 25.0, "size": "S", "height": 12.0, "color": (170, 140, 100)}
TAGS = {"category": "monster",
        "race": "jackalope",
        "creature_type": "monstrosity",
        "role": "trickster",
        "weapons": ["antlers"],
        "gear": ["hunting license"],
        "armor": "none",
        "features": ["antlers", "long ears", "fur", "hunter's hat"],
        "pose": "sitting upright, holding up a hunting license"}
INFO = {}


def build():
    return rustmodel.build("jackalope", INFO)  # dnd-models/src/models/jackalope.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jackalope.py",
#  "items": [
#   {"id": "detail:jackalope", "name": "Jackalope", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["grassland", "hills"],
#     "features": ["antlers", "fur", "hunter's hat", "long ears"],
#     "gear": ["hunting license"],
#     "origin": ["american"],
#     "pose": ["sitting upright, holding up a hunting license"],
#     "race": ["jackalope"],
#     "role": ["trickster"],
#     "weapons": ["antlers"]}}
#  ]}
# ///
