"""Constrictor Snake, Large, 50 mm base: it has caught a crocodile at the water's edge. The coils close round the
crocodile's trunk, the snake's head rears over it with the jaws wide open, and the plover on the crocodile's snout goes
on picking its teeth.

Snake: one body swept along a line that starts at the tail in the water, winds two and a half times round the crocodile
and rises behind its neck into an arch. Rows of scales, blotches in two staggered rows down the back, broad plates under
the belly. Head: curved teeth in both jaws, forked tongue, eyes with slit pupils under brows, a stripe behind the eye,
heat pits in the lip, skin stretched at the corners of the mouth.
Crocodile: jaws agape with big and small teeth in turn, wavy lips, eyes and nostrils on their bumps, keeled plates on
the back that run into the crest of the tail, square scales on the flanks, all four feet clawing at the mud.

Base: mud bank and shallow water with rings round everything that stands in it, lily pads and a water lily, cattails,
grass, a hollow drifted log with shelf fungus.

Engraved HP 13 (SRD 5.1 Constrictor Snake).

Conventions: millimetres, Z up, the scene faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Constrictor Snake", "diam": 50.0, "size": "L", "height": 23.6, "color": (128, 120, 88)}
TAGS = {"category": "monster", "race": "constrictor snake", "creature_type": "beast", "role": "grappler",
        "weapons": ["bite", "constrict"], "armor": "none",
        "features": ["coils", "fangs", "forked tongue", "scales", "belly scutes", "saddle pattern", "crocodile",
                     "plover", "water lilies", "cattails", "swamp base"],
        "pose": "coiled round a crocodile, head reared"}
INFO = {}


def build():
    return rustmodel.build("constrictor_snake", INFO)  # dnd-models/src/models/constrictor_snake.rs


def measure_height(m):
    """Crown of the snake's head above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/constrictor_snake.py",
#  "items": [
#   {"id": "detail:constrictor_snake", "name": "Constrictor Snake", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 23.6, "hp": 13, "armor_class": 12, "challenge": 0.25, "stat_block": "Constrictor Snake (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["forest", "jungle", "swamp", "water"],
#     "features": ["belly scutes", "cattails", "coils", "crocodile", "fangs", "forked tongue", "plover", "saddle pattern", "scales", "swamp base", "water lilies"],
#     "pose": ["coiled round a crocodile, head reared"],
#     "race": ["constrictor snake"],
#     "role": ["grappler"],
#     "weapons": ["bite", "constrict"]}}
#  ]}
# ///
