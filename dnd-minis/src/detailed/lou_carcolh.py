"""Lou Carcolh (#2860), Large, 50 mm base: the serpent with a snail's shell of Gascon folklore, which lives in a cave under
Hastingues in the Landes and drags in whoever comes near with its long, hairy tentacles.

- Cook: came to the cave for escargots and stands in the cook's own pan with butter and garlic, hands in the air, a tentacle
  round the waist. Tall hat, curled moustache, apron.
- Carcolh: a napkin round its neck, the two-tined snail fork in one tentacle, a sprig of parsley in another. Eyes on stalks,
  a wide smile, the tongue at the upper lip.
- Small snails: creep out of the pail that has fallen over, and away.
- Base: cave floor with dripstone and stones.

FDM: thicker hair, tips, fingers and cloth, fewer hairs, folds and plates.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up; the cook looks to the front (-Y), the shell stands at the right back (+X, +Y), the neck rises at the
left (-X).
"""
from detailkit import rustmodel

META = {"name": "Lou Carcolh", "diam": 50.0, "size": "L", "height": 32.6, "color": (126, 112, 78)}
TAGS = {"category": "monster", "race": "carcolh", "creature_type": "monstrosity", "role": "ambusher", "armor": "none",
        "weapons": ["tentacles", "bite"], "gear": ["napkin", "snail fork", "parsley", "frying pan", "pail"],
        "features": ["snail shell", "serpent body", "hairy tentacles", "eyes on stalks", "cook in a pan", "small snails", "dripstone"],
        "pose": "holding a cook in a pan, fork ready"}
INFO = {}


def build():
    return rustmodel.build("lou_carcolh", INFO)  # dnd-models/src/models/lou_carcolh.rs


def measure_height(m):
    """Top of the eyes above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lou_carcolh.py",
#  "items": [
#   {"id": "detail:lou_carcolh", "name": "Lou Carcolh", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.6, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "hills", "underdark"],
#     "features": ["cook in a pan", "dripstone", "eyes on stalks", "hairy tentacles", "serpent body", "small snails", "snail shell"],
#     "gear": ["frying pan", "napkin", "pail", "parsley", "snail fork"],
#     "origin": ["french"],
#     "pose": ["holding a cook in a pan, fork ready"],
#     "race": ["carcolh"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "tentacles"]}}
#  ]}
# ///
