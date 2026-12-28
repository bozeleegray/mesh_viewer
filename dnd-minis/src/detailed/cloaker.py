"""Cloaker, Large, 50 mm base: a lurker of the deep caves that hangs like a discarded cloak until someone walks
beneath it. It has just dropped open: reared upright, its mantle spread and curling forward to wrap its prey, the
fanged face glaring out of the lining, over the bones of the last traveller who mistook it for a cloak.

The creature is one continuous sheet of hide (`Mantle`), a parametric surface sampled densely and thickened on each
side separately, so body, wings and hem are a single form:
- plan: an arc curling forward at both sides; the crown leans out over the prey and the hem billows back;
- outline: hooked peaks at the top, scalloped hem points below, two of them resting on the cave floor;
- folds of drapery fan out from the shoulders and deepen towards the hem;
- finger rays run from the shoulders to every point of the outline, ending in claws;
- lining (front): a muscular belly crossed by plates; back: a knobbed spine between rows of round eye-spots that
  pass for a cloak's buttons.
Face: slanted eyes with slit pupils under heavy brows, slit nostrils, a wide lipped maw with interlocking fangs and a
curling tongue, and a manta ray's paired head lobes. A segmented whip tail sweeps round the base and lifts a barbed sting.

Base (rocky): flowstone stalagmites, rubble, a skeleton on its back with one arm stretched towards its sword, and
its dropped lantern.

Engraved HP 78 (SRD 5.1 Cloaker).

Conventions: millimetres, Z up, the cloaker faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cloaker", "diam": 50.0, "size": "L", "height": 34.0, "color": (132, 122, 146)}
TAGS = {"category": "monster", "race": "cloaker", "creature_type": "aberration", "role": "ambusher",
        "weapons": ["bite", "tail"], "gear": ["lantern", "sword"], "armor": "none",
        "features": ["cloak body", "whip tail", "eye-spots", "fangs", "claws", "head lobes", "skeleton", "stalagmites"],
        "pose": "rearing with its mantle spread to engulf"}
INFO = {}


def build():
    return rustmodel.build("cloaker", INFO)  # dnd-models/src/models/cloaker.rs


def measure_height(m):
    """Top of the head between the wing peaks, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cloaker.py",
#  "items": [
#   {"id": "detail:cloaker", "name": "Cloaker", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "hp": 78, "armor_class": 14, "challenge": 8.0, "stat_block": "Cloaker (SRD 5.1)", "engraved": "HP 78",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["caves", "laboratory", "sewer", "underdark"],
#     "features": ["claws", "cloak body", "eye-spots", "fangs", "head lobes", "skeleton", "stalagmites", "whip tail"],
#     "gear": ["lantern", "sword"],
#     "pose": ["rearing with its mantle spread to engulf"],
#     "race": ["cloaker"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "tail"]}}
#  ]}
# ///
