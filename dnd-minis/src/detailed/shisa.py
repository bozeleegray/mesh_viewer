"""Shisa, Medium, 25 mm base: the guardian lion-dogs of Okinawan folklore, set in pairs on gateposts and
roofs to ward off evil: one with its mouth open to frighten evil away, one with its mouth closed to keep good
fortune in. A traditional Okinawan gateway of coral limestone: two block gateposts on either side of a path,
a low stone wall running off each side, and a shisa sitting on top of each post, the left one roaring
open-mouthed with a paw on a ball, the right one with its mouth shut and its tail curled, both with curly
manes and bushy brows.

Built directly as one signed-distance field in the 25 mm frame: two coral-stone gateposts (blocks with
pitted noise, a capstone each) and wall stubs of stacked blocks; two seated shisa (haunches, chest, front
legs, curled-flame tail, a big head with bulging eyes, heavy brows, a broad nose, a curly mane of spiral
knobs, ears and either an open mouth with fangs and tongue or a closed mouth), one with a ball under a paw;
a coral-sand path between the posts with a hibiscus shrub.

Base (cobblestone): a coral-stone path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shisa", "diam": 25.0, "size": "M", "height": 17.0, "color": (196, 120, 90)}
TAGS = {"category": "monster", "race": "shisa", "creature_type": "celestial", "role": "guardian",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["guardian pair", "open and closed mouths", "curly mane", "gateposts"],
        "pose": "seated on gateposts, one roaring, one silent"}
INFO = {}


def build():
    return rustmodel.build("shisa", INFO)  # dnd-models/src/models/shisa.rs


def measure_height(m):
    """Top of the taller shisa's head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shisa.py",
#  "items": [
#   {"id": "detail:shisa", "name": "Shisa", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["coast", "urban"],
#     "features": ["curly mane", "gateposts", "guardian pair", "open and closed mouths"],
#     "origin": ["japanese"],
#     "pose": ["seated on gateposts, one roaring, one silent"],
#     "race": ["shisa"],
#     "region": ["okinawan"],
#     "role": ["guardian"]}}
#  ]}
# ///
