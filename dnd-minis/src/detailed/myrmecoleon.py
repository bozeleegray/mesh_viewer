"""Myrmecoleon (#2643), Large, 50 mm base: the ant-lion of the Physiologus and the medieval bestiaries, a lion in front and an ant
behind. It starves: the lion's mouth will not eat grain, and the ant's stomach cannot digest meat.

- Lion's half: a mane of limp locks, big eyes cast down, brows drawn up in the middle, the corners of the mouth hanging, an
  ant's two feelers. Ribs and spine show on the flank; the fur ends in tufts at the waist.
- Ant's half: a knotted waist, a plated abdomen, four jointed legs with spurs and hooks.
- Table manners: a checked napkin, the left paw propping up the cheek, a spoon upright in the right fist.
- Dinner on a tree stump: a steak with one bite out of it, and a bowl of grain with an ear of wheat.
- Three real ants pass with a drumstick on their heads; the third goes ahead and beckons to its cousin.
- Base: trodden grass, the ants' hill, stones.

FDM: thicker feelers, legs of the ants, tips and grooves, fewer locks, grains and crumbs.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Myrmecoleon", "diam": 50.0, "size": "L", "height": 23.9, "color": (186, 138, 74)}
TAGS = {"category": "monster", "race": "myrmecoleon", "creature_type": "monstrosity", "role": "starving diner", "armor": "natural",
        "weapons": ["claws"], "gear": ["napkin", "spoon"],
        "features": ["lion foreparts", "ant abdomen", "ant legs", "feelers", "mane", "visible ribs", "tree stump table", "steak",
                     "bowl of grain", "ants", "anthill"],
        "pose": "moping over a dinner it cannot eat, its cheek on its paw, while ants carry theirs past"}
INFO = {}


def build():
    return rustmodel.build("myrmecoleon", INFO)  # dnd-models/src/models/myrmecoleon.rs


def measure_height(m):
    """Top of the feelers above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/myrmecoleon.py",
#  "items": [
#   {"id": "detail:myrmecoleon", "name": "Myrmecoleon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 23.9, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["natural"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "grassland", "hills"],
#     "features": ["ant abdomen", "ant legs", "anthill", "ants", "bowl of grain", "feelers", "lion foreparts", "mane", "steak", "tree stump table", "visible ribs"],
#     "gear": ["napkin", "spoon"],
#     "origin": ["greek"],
#     "pose": ["moping over a dinner it cannot eat, its cheek on its paw, while ants carry theirs past"],
#     "race": ["myrmecoleon"],
#     "role": ["starving diner"],
#     "weapons": ["claws"]}}
#  ]}
# ///
