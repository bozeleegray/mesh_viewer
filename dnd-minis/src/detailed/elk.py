"""Elk (#1088), Large, 50 mm base: a bull elk bugling in the rut, too taken with its own voice to notice that it has walked through
somebody's washing line. The line is strung between its antlers with a pair of drawers and a sock still pegged to it, the loose
end trails down its flank to the ground, and a wren on the highest tine sings back.

Six points a side, burrs and pearled beams, a shaggy mane from throat to breast over a short coat, ears laid back, cloven hooves
with dewclaws. Base: forest floor with the tipped laundry basket, the snapped clothes prop, a mossy log, mushrooms, grass and leaves.

Engraved HP 13 (SRD 5.1 Elk; SRD 5.2 gives 11).

Conventions: millimeters, Z up, the elk faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Elk", "diam": 50.0, "size": "L", "height": 21.0, "color": (150, 108, 72)}
TAGS = {"category": "monster", "race": "elk", "creature_type": "beast", "role": "brute", "armor": "none",
        "weapons": ["antlers", "hooves"], "gear": ["washing line", "laundry basket", "clothes prop"],
        "features": ["six-point antlers", "shaggy mane", "cloven hooves", "drawers on the line", "wren", "mossy log",
                     "mushrooms"],
        "pose": "striding out with its head thrown up to bugle, a washing line strung between its antlers"}
_INFO = {}


def build():
    return rustmodel.build("elk", _INFO)  # dnd-models/src/models/elk.rs


def measure_height(m):
    """Top of the withers above the base top."""
    return _INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elk.py",
#  "items": [
#   {"id": "detail:elk", "name": "Elk", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 21.0, "hp": 13, "armor_class": 10, "challenge": 0.25, "stat_block": "Elk (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["cloven hooves", "drawers on the line", "mossy log", "mushrooms", "shaggy mane", "six-point antlers", "wren"],
#     "gear": ["clothes prop", "laundry basket", "washing line"],
#     "pose": ["striding out with its head thrown up to bugle, a washing line strung between its antlers"],
#     "race": ["elk"],
#     "role": ["brute"],
#     "weapons": ["antlers", "hooves"]}}
#  ]}
# ///
