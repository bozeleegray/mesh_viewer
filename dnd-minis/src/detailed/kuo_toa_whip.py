"""Kuo-toa Whip (#1062), Medium, 25 mm base: the boot is empty.

The pincer staff has caught a boot. Its owner got away, as the tracks show: a print of a boot, a print of a bare foot,
a print of a boot. The slimy glob on the other hand is ready to be thrown and looks back at its maker with two eyes.
Base: wet rock with a puddle of slime.

Size, hit points 45, armor class 11 and challenge 1 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kuo-toa Whip", "diam": 25.0, "size": "M", "height": 20.6, "color": (86, 128, 120)}
TAGS = {"category": "monster",
        "race": "kuo-toa",
        "creature_type": "aberration",
        "role": "enforcer",
        "weapons": ["pincer staff"],
        "gear": ["boot", "harness", "shell belt"],
        "armor": "none",
        "features": ["fish head", "scales", "fins", "webbed hands", "webbed feet", "slimy glob", "tracks"],
        "pose": "striding, a pincer staff with a boot in it in one hand, a glob of slime on the other"}
INFO = {}


def build():
    return rustmodel.build("kuo_toa_whip", INFO)  # dnd-models/src/models/kuo_toa_whip.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kuo_toa_whip.py",
#  "items": [
#   {"id": "detail:kuo_toa_whip", "name": "Kuo-toa Whip", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.6, "hp": 45, "armor_class": 11, "challenge": 1.0, "stat_block": "Kuo-toa Whip (Monster Manual 2024)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["acid", "piercing"],
#     "environment": ["caves", "coast", "underdark", "water"],
#     "features": ["fins", "fish head", "scales", "slimy glob", "tracks", "webbed feet", "webbed hands"],
#     "gear": ["boot", "harness", "shell belt"],
#     "pose": ["striding, a pincer staff with a boot in it in one hand, a glob of slime on the other"],
#     "race": ["kuo-toa"],
#     "role": ["enforcer"],
#     "weapons": ["pincer staff"]}}
#  ]}
# ///
