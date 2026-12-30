"""Aspidochelone (#2695), Gargantuan, on the 50 mm Large base: the great fish of the Physiologus and the medieval bestiaries, so large
that sailors take its back for an island, moor to it and light a fire.

- Creature: broad head, pleated throat, barnacles, flukes in the air. A raised brow, a lower lip that is pushed out and trembles, steam
  from the blowhole, for it is getting warm. It lifts one flipper, like someone with a question.
- Its back: sand and turf with a ragged edge, a crooked tree, grass, stones.
- The cook, in beard, apron and hat, stirs the soup over the fire. A fish has gone into the pot head first.
- The discoverer has planted the flag, lies down to look over the edge of the new land and meets its eye. The hat floats in the sea.
- The boat is moored to a stake. A gull sits in it and knows.
- Behind the creature swims its calf, with a small island and one toadstool of its own.
- Base: the sea, with foam round whatever swims in it.

FDM: thicker flag, rope, oars, flames and tips, larger pupils and grooves.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up; it lies along X with its head at -X; the flipper, the boat and the eye that is met are on the side of -Y.
"""
from detailkit import rustmodel

META = {"name": "Aspidochelone", "diam": 50.0, "size": "L", "height": 22.9, "color": (92, 122, 134)}
TAGS = {"category": "monster", "race": "aspidochelone", "creature_type": "monstrosity", "role": "patient island", "armor": "none",
        "weapons": ["bite", "tail"], "gear": ["flag", "cooking pot", "boat"],
        "features": ["island on its back", "flukes", "flippers", "barnacles", "steaming blowhole", "sailors", "calf"],
        "pose": "lifting a flipper while sailors cook on its back and one looks it in the eye"}
INFO = {}


def build():
    return rustmodel.build("aspidochelone", INFO)  # dnd-models/src/models/aspidochelone.rs


def measure_height(m):
    """Top of the flagpole above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/aspidochelone.py",
#  "items": [
#   {"id": "detail:aspidochelone", "name": "Aspidochelone", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.9, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["barnacles", "calf", "flippers", "flukes", "island on its back", "sailors", "steaming blowhole"],
#     "gear": ["boat", "cooking pot", "flag"],
#     "origin": ["greek"],
#     "pose": ["lifting a flipper while sailors cook on its back and one looks it in the eye"],
#     "race": ["aspidochelone"],
#     "role": ["patient island"],
#     "weapons": ["bite", "tail"]}}
#  ]}
# ///
