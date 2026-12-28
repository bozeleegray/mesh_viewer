"""Darkmantle, Small, 25 mm base: a cave hunter flung open like an umbrella, beak and suckers towards its prey, clinging
to a broken stone spire. Folded up, its mantle passes for a stalactite.

Detail pass:
- Pose: the webbed arms spread round a mouth that faces the viewer, the upper ones curling in, the lower ones wound
  down the spire. It was a plain cone squatting on a smooth boulder.
- Mantle (`Swept`): ribs of flowstone, growth bands and a drip-stone point, with a pair of side fins.
- Arms: two rows of dished suckers that shrink towards the tips.
- Webbing (`Sheet`): billowed skin with folds, veins, a hem and a scalloped edge.
- Face: heavy-lidded eyes with bar pupils over the rim, a hooked beak in a ring of folded lips.
- Base: the spire, stalagmites with lapped drip rings, a pool rippling under a falling drop, a dropped torch still
  burning, mushrooms and stones.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Darkmantle", "diam": 25.0, "size": "S", "height": 23.3, "color": (96, 92, 112)}
TAGS = {"category": "monster", "race": "darkmantle", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["beak", "tentacles"], "gear": ["stone spire", "stalagmites", "torch", "mushrooms"], "armor": "none",
        "features": ["beak", "webbed tentacles", "suckers", "stalactite mantle"], "pose": "flared open, clinging to a spire"}
INFO = {}


def build():
    return rustmodel.build("darkmantle", INFO)  # dnd-models/src/models/darkmantle.rs


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/darkmantle.py",
#  "items": [
#   {"id": "detail:darkmantle", "name": "Darkmantle", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.3, "hp": 22, "armor_class": 11, "challenge": 0.5, "stat_block": "Darkmantle (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "shadowfell", "underdark"],
#     "features": ["beak", "stalactite mantle", "suckers", "webbed tentacles"],
#     "gear": ["mushrooms", "stalagmites", "stone spire", "torch"],
#     "pose": ["flared open, clinging to a spire"],
#     "race": ["darkmantle"],
#     "role": ["ambusher"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///
