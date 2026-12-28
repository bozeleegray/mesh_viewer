"""Horse Line Guard (#1854), Medium, 25 mm base: a guard of the steppe horse lines, asleep on his feet.
Chin on the chest under a fur cap pulled down to the brows; the right hand on a lance whose butt is
grounded beside the right boot; the left hand on the back of a round shield held out from the arm;
a bow case on the back; a tether stake in the base.

The figure is modelled in Rust (`dnd-models/src/models/horse_line_guard.rs`); this file holds the
description, the tags and the builder. Stat block: no Horse Line Guard in SRD 5.1 or 5.2, so the
figure stands in for the SRD 5.1 Guard (HP 11, AC 16, CR 1/8).

Conventions: millimetres, Z up, the guard faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Horse Line Guard", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 124, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "guard",
        "weapons": ["lance", "bow"], "gear": ["round shield", "bow case", "belt"], "armor": "padded",
        "features": ["fur cap", "boots"], "pose": "asleep on his feet"}
INFO = {}


def build():
    return rustmodel.build("horse_line_guard", INFO)  # dnd-models/src/models/horse_line_guard.rs


def measure_height(m):
    """Crown of the skull above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/horse_line_guard.py",
#  "items": [
#   {"id": "detail:horse_line_guard", "name": "Horse Line Guard", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["grassland"],
#     "features": ["boots", "fur cap"],
#     "gear": ["belt", "bow case", "round shield"],
#     "pose": ["asleep on his feet"],
#     "race": ["human"],
#     "role": ["guard"],
#     "weapons": ["bow", "lance"]}}
#  ]}
# ///
