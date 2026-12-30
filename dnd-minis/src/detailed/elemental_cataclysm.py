"""Elemental Cataclysm (#1125), Gargantuan, 50 mm base: every kind of bad weather at once.

A storm with four heads on long necks: earth, low on the right, of boulders with crystal horns; fire, front left, with a mane of flame;
water, back right, of three twisted strands with a breaking wave for a crest and icicles under its neck; air, the highest, a thunderhead
with bolts for horns, that spits lightning down into its own clouds. The wind has taken the roof and the chimney of a cottage, a cart
wheel, a tree, planks, stones and a cow, which takes it calmly. Under the roof stands the rest of the cottage, with the bed still in it.
In front a weather prophet with an umbrella turned inside out holds up the forecast: sun.

Base: rocky ground with ridges of dust; boulders and crystals on the right, flames on the left, a breaking wave at the back right.

Hit points 370, armor class 20 and challenge 22 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD 5.1
or 5.2. The four heads are this sculpt's own idea. It stands on the 50 mm Large base, like the other Gargantuan figures here.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Elemental Cataclysm", "diam": 50.0, "size": "L", "height": 62.0, "color": (150, 170, 190)}
TAGS = {"category": "monster",
        "race": "elemental",
        "creature_type": "elemental",
        "role": "disaster",
        "weapons": ["bite", "lightning"],
        "gear": [],
        "armor": "none",
        "features": ["four heads", "whirlwind", "crystals", "flames", "wave", "lightning", "cottage", "cow", "weather prophet"],
        "pose": "whirling, four heads raised on long necks"}
INFO = {}


def build():
    return rustmodel.build("elemental_cataclysm", INFO)  # dnd-models/src/models/elemental_cataclysm.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elemental_cataclysm.py",
#  "items": [
#   {"id": "detail:elemental_cataclysm", "name": "Elemental Cataclysm", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 62.0, "hp": 370, "armor_class": 20, "challenge": 22.0, "stat_block": "Elemental Cataclysm (Monster Manual 2024)", "engraved": "HP 370",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["acid", "cold", "fire", "lightning", "thunder"],
#     "environment": ["plane-of-air", "plane-of-earth", "plane-of-fire", "plane-of-water"],
#     "features": ["cottage", "cow", "crystals", "flames", "four heads", "lightning", "wave", "weather prophet", "whirlwind"],
#     "immunity": ["acid", "cold", "fire", "lightning", "poison", "thunder"],
#     "pose": ["whirling, four heads raised on long necks"],
#     "race": ["elemental"],
#     "role": ["disaster"],
#     "weapons": ["bite", "lightning"]}}
#  ]}
# ///
