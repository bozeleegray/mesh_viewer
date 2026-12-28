"""Humbaba (Huwawa), Large, 50 mm base: the giant whom Enlil set to guard the Cedar Forest, fought by Gilgamesh and Enkidu
in the Epic of Gilgamesh. He comes out of the trees over a felled cedar, one paw raised to strike, one hooked in a trunk.

Detail pass: a body of his own, no longer the human kit (`myth_kit.py`) scaled up with grooves in a human face.
- Face: one coiled gut, as on the Old Babylonian clay masks of him: rows that double back across the brow, a loop round
  each eye, rings round the roaring mouth and coils down the cheeks, with more loops hanging as a beard.
- Body: broad and heavy, covered in overlapping horny scales, larger over the shoulders and back, plates down the belly.
- Forearms and paws of a lion, shaggy, with pads and hooked claws; shanks and talons of a vulture; the horns of a wild
  bull; a tail that ends in a snake's head, reared to strike.
- A short fleece skirt of tufted tiers (the Sumerian kaunakes) under a rolled belt.

Base (earth): the Cedar Forest. A cedar of Lebanon with flat boughs, scored by his claws; the trunk the heroes felled, its
rings showing, with a bronze axe left in it; the stump; a shield torn by three claws; cones and roots.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Humbaba", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 122, 96)}
TAGS = {"category": "monster", "race": "humbaba", "creature_type": "giant", "role": "guardian of the forest",
        "weapons": ["claws", "talons", "horns", "bite"], "gear": ["fleece skirt", "belt"], "armor": "none",
        "features": ["coiled gut face", "bull horns", "lion paws", "vulture talons", "scaled hide", "snake-headed tail", "giant"],
        "pose": "striding over a felled cedar, one paw raised to strike"}
INFO = {}


def build():
    return rustmodel.build("humbaba", INFO)  # dnd-models/src/models/humbaba.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/humbaba.py",
#  "items": [
#   {"id": "detail:humbaba", "name": "Humbaba", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/humbaba.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["forest"],
#     "features": ["bull horns", "coiled gut face", "giant", "lion paws", "scaled hide", "snake-headed tail", "vulture talons"],
#     "gear": ["belt", "fleece skirt"],
#     "origin": ["mesopotamian"],
#     "pose": ["striding over a felled cedar, one paw raised to strike"],
#     "race": ["humbaba"],
#     "role": ["guardian of the forest"],
#     "weapons": ["bite", "claws", "horns", "talons"]}}
#  ]}
# ///
