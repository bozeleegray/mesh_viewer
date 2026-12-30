"""Queensland tiger, Medium, 25 mm base: the yarri of Aboriginal folklore in Queensland, Australia, and a cryptid of
later sightings: a cat as large as a dog, with stripes, a long tail, prominent front teeth and a savage temper;
modern sightings turned out to be feral cats. It holds a smiling mask of a house cat on a stick before its face,
with a saucer of milk to go with it.

- Sitting striped cat with a long ringed tail, round ears, a low brow and two front teeth over the lip.
- The mask is a flat board with eyeholes, whiskers and ears.

Base: forest soil with the saucer and gum leaves.

FDM: wider stripes, thicker mask, no whiskers.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Queensland tiger", "diam": 25.0, "size": "M", "height": 12.5, "color": (170, 130, 84)}
TAGS = {"category": "monster",
        "race": "queensland tiger",
        "creature_type": "monstrosity",
        "role": "ambush predator",
        "weapons": ["claws", "bite"],
        "gear": ["mask on a stick", "saucer"],
        "armor": "none",
        "features": ["stripes", "ringed tail", "prominent front teeth", "cat mask"],
        "pose": "sitting behind the mask of a house cat"}
INFO = {}


def build():
    return rustmodel.build("queensland_tiger", INFO)  # dnd-models/src/models/queensland_tiger.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/queensland_tiger.py",
#  "items": [
#   {"id": "detail:queensland_tiger", "name": "Queensland tiger", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.5, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "jungle"],
#     "features": ["cat mask", "prominent front teeth", "ringed tail", "stripes"],
#     "gear": ["mask on a stick", "saucer"],
#     "origin": ["australian"],
#     "pose": ["sitting behind the mask of a house cat"],
#     "race": ["queensland tiger"],
#     "role": ["ambush predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
