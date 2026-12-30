"""Cynocephalus (#2639), Medium, 25 mm base: the dog-headed people of Ctesias, Pliny and the medieval travel books. The monk
Ratramnus wrote a letter on whether they are people or animals; this one lectures that it is no dog.

- Cynocephalus: scholar's gown with folds, girdle and purse, shoulder cape, square cap with a tassel, and a dog collar with its tag.
  Nose in the air, one brow raised, the eyes sliding to its left.
- The right hand raises a finger. The left one hides a bone behind its back, and the tail wags out of the gown.
- A small dog sits behind it, nose up to the bone.
- The audience is one cat, which sits with its back to the viewer and raises a paw: it has a question.
- Lectern with an open book, a paw print carved on its front.
- Base: stone floor, two books of which the upper one is chewed, a ball.

FDM: larger pupils and grooves, thicker tips and tails, three lines a page instead of four.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cynocephalus", "diam": 25.0, "size": "M", "height": 24.4, "color": (150, 112, 78)}
TAGS = {"category": "monster", "race": "cynocephalus", "creature_type": "humanoid", "role": "scholar", "armor": "none",
        "weapons": ["bite"], "gear": ["gown", "square cap", "lectern", "book", "bone", "dog collar", "purse", "ball"],
        "features": ["dog head", "wagging tail", "dog", "cat"],
        "pose": "lecturing with a raised finger that it is no dog, a bone hidden behind its back"}
INFO = {}


def build():
    return rustmodel.build("cynocephalus", INFO)  # dnd-models/src/models/cynocephalus.rs


def measure_height(m):
    """Top of the square cap above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cynocephalus.py",
#  "items": [
#   {"id": "detail:cynocephalus", "name": "Cynocephalus", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.4, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["hills", "mountain", "urban"],
#     "features": ["cat", "dog", "dog head", "wagging tail"],
#     "gear": ["ball", "bone", "book", "dog collar", "gown", "lectern", "purse", "square cap"],
#     "origin": ["greek", "roman"],
#     "pose": ["lecturing with a raised finger that it is no dog, a bone hidden behind its back"],
#     "race": ["cynocephalus"],
#     "role": ["scholar"],
#     "weapons": ["bite"]}}
#  ]}
# ///
