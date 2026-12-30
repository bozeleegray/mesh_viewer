"""Sciapod (#2600), Medium, 25 mm base: the one-legged people of Greek and Roman writers (Pliny) and the medieval bestiaries,
who lie on their backs and shade themselves with their one huge foot. This one has held still so long that a bird has nested on it.

- Sciapod: on its back in a belted tunic with a ragged hem, hands behind the head, elbows on the ground, a stone for a pillow.
  A mop of hair and a short beard, one eye shut, the other looking up at the nest, a crooked mouth.
- One leg straight up from the middle of the hips; the foot level over chest and face, sole to the sky, five toes with nails.
- A nest of twigs on the sole, a plump bird sitting in it, two eggs.
- A frog sits in the shade on the belly.
- Base: short grass worn flat, the one sandal, tufts and stones.

FDM: thicker twigs, tips and grooves, larger pupils.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sciapod", "diam": 25.0, "size": "M", "height": 19.7, "color": (176, 132, 100)}
TAGS = {"category": "monster", "race": "sciapod", "creature_type": "fey", "role": "one-legged idler", "armor": "none",
        "weapons": ["kick"], "gear": ["sandal", "stone pillow"],
        "features": ["one leg", "giant foot", "bird nest", "eggs", "bird", "frog", "beard", "hands behind head"],
        "pose": "lying on its back in the shade of its own foot, watching the bird that nested on it"}
INFO = {}


def build():
    return rustmodel.build("sciapod", INFO)  # dnd-models/src/models/sciapod.rs


def measure_height(m):
    """Top of the bird's head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sciapod.py",
#  "items": [
#   {"id": "detail:sciapod", "name": "Sciapod", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.7, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["desert", "grassland"],
#     "features": ["beard", "bird", "bird nest", "eggs", "frog", "giant foot", "hands behind head", "one leg"],
#     "gear": ["sandal", "stone pillow"],
#     "origin": ["greek", "roman"],
#     "pose": ["lying on its back in the shade of its own foot, watching the bird that nested on it"],
#     "race": ["sciapod"],
#     "role": ["one-legged idler"],
#     "weapons": ["kick"]}}
#  ]}
# ///
