"""Hippogriff, Large, 50 mm base: an eagle-fronted, horse-bodied beast rearing up on a windy hilltop,
great feathered wings raised half open, the left foreleg lifted with its talons spread, the hooked beak
open in a scream. Behind the feathered shoulders it is a horse: a deep barrel, rounded hindquarters,
hind legs ending in hooves and a long, flowing horse tail.

Front half on the Griffon kit: the eagle head with crest feathers and a ruff of hackles, the eagle
forefeet (the right planted, the left raised) and the feathered wings. Hindquarters: the Lion / Wolf
hind legs (`wolf.hindleg_ops`) thickened for a horse, ending in the Horse kit's hooves
(`horse.hoof_ops`); a heavier barrel and rump; a flowing horse tail of many strands. Everything is built
in the 25 mm frame and scaled x1.9 onto the 50 mm base.

Base (rocky): a windy hilltop with grass tufts, a weathered boulder, a broken fence post and pebbles.

Engraved HP 19 (SRD 5.1 Hippogriff).

Conventions: millimetres, Z up, the hippogriff faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hippogriff", "diam": 50.0, "size": "L", "height": 34.0, "color": (176, 150, 112)}
TAGS = {"category": "monster", "race": "hippogriff", "creature_type": "monstrosity", "role": "flying mount",
        "weapons": ["beak", "talons"], "gear": ["fence post"], "armor": "none",
        "features": ["feathered wings", "eagle head", "hooked beak", "talons", "horse hindquarters", "hooves", "horse tail"],
        "pose": "rearing, wings raised"}
INFO = {}


def build():
    return rustmodel.build("hippogriff", INFO)  # dnd-models/src/models/hippogriff.rs


def measure_height(m):
    """Top of the shoulder blades above the base top (wings, head and tail excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hippogriff.py",
#  "items": [
#   {"id": "detail:hippogriff", "name": "Hippogriff", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/hippogriff.jpg", "hp": 19, "armor_class": 11, "challenge": 1.0, "stat_block": "Hippogriff (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "grassland", "hills", "mountain", "plane-of-air"],
#     "features": ["eagle head", "feathered wings", "hooked beak", "hooves", "horse hindquarters", "horse tail", "talons"],
#     "gear": ["fence post"],
#     "pose": ["rearing, wings raised"],
#     "race": ["hippogriff"],
#     "role": ["flying mount"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
