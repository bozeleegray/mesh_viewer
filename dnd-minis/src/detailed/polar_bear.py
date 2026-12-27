"""Polar Bear (#1089), Large, 50 mm base: a polar bear waiting at a seal's breathing hole, one forepaw cocked to strike, its nose
almost in the water. The seal has come up through the other hole, right behind it, and is watching the bear with interest.

Built on the Brown Bear's method (one seamless body swept along a spline, directional lock fur from `bodyfur`), with a polar bear's
build: no shoulder hump, the rump higher than the shoulders, a long neck, a narrow wedge of a head with a straight profile, small
round ears set far back, and very broad furred paws with short claws.

Base: a sheet of sea ice with wind-cut snow, two breathing holes with open water, cracks, paw prints and a pressure ridge of slabs.

Engraved HP 42 (SRD 5.1 and 5.2 Polar Bear).

Conventions: millimeters, Z up, the bear faces -Y, x > 0 is its left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Polar Bear", "diam": 50.0, "size": "L", "height": 20.0, "color": (226, 224, 212)}
TAGS = {"category": "monster", "race": "polar bear", "creature_type": "beast", "role": "ambusher", "armor": "none",
        "weapons": ["bite", "claws"], "gear": [],
        "features": ["thick fur", "long neck", "broad paws", "seal", "breathing holes", "sea ice", "pressure ridge", "paw prints"],
        "pose": "waiting over a breathing hole with one forepaw raised to strike, a seal surfacing behind it"}
_INFO = {}


def build():
    return rustmodel.build("polar_bear", _INFO)


def measure_height(m):
    """Top of the rump above the base top."""
    return _INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/polar_bear.py",
#  "items": [
#   {"id": "detail:polar_bear", "name": "Polar Bear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/polar_bear.jpg", "hp": 42, "armor_class": 12, "challenge": 2.0, "stat_block": "Polar Bear (SRD 5.1)", "engraved": "HP 42",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic"],
#     "features": ["breathing holes", "broad paws", "long neck", "paw prints", "pressure ridge", "sea ice", "seal", "thick fur"],
#     "pose": ["waiting over a breathing hole with one forepaw raised to strike, a seal surfacing behind it"],
#     "race": ["polar bear"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
