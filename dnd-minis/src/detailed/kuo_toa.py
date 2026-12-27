"""Kuo-toa (#1062), Medium, 25 mm base: a fish-folk zealot with the god it has made.

The god is a driftwood post with an upturned cooking pot for a head, scallop shells with pearls for eyes and crab claws
for arms. The kuo-toa lays a webbed hand on its crown and keeps the other on a barbed bone spear, in case anyone doubts.
A fish, coins and lit candles lie before the idol; it seems to be working.

No SRD stat block, so no hit points are engraved.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kuo-toa", "diam": 25.0, "size": "M", "height": 26.9, "color": (92, 134, 138)}
TAGS = {"category": "monster", "race": "kuo-toa", "creature_type": "aberration", "role": "zealot", "armor": "none",
        "weapons": ["spear", "bite"], "gear": ["idol", "candles", "harness", "shell belt", "coins"],
        "features": ["fish head", "bulging eyes", "scales", "fins", "webbed hands", "webbed feet", "barbels"],
        "pose": "standing, one hand on the crown of a homemade idol, spear planted"}


def build():
    return rustmodel.build("kuo_toa")  # dnd-models/src/models/kuo_toa.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kuo_toa.py",
#  "items": [
#   {"id": "detail:kuo_toa", "name": "Kuo-toa", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.9, "preview": "dnd-minis/previews/detail/kuo_toa.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark", "water"],
#     "features": ["barbels", "bulging eyes", "fins", "fish head", "scales", "webbed feet", "webbed hands"],
#     "gear": ["candles", "coins", "harness", "idol", "shell belt"],
#     "pose": ["standing, one hand on the crown of a homemade idol, spear planted"],
#     "race": ["kuo-toa"],
#     "role": ["zealot"],
#     "weapons": ["bite", "spear"]}}
#  ]}
# ///
