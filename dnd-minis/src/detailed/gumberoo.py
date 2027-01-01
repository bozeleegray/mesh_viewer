"""Gumberoo (#2833), Large, 50 mm base: a creature of American lumberjack folklore, larger than a bear, round and almost hairless, with a
shiny black hide so tough that whatever is shot at it bounces off. Only fire harms it.

A goblin has fired a cannon at it from close by, and the ball is about to come back.

- Gumberoo: sits with its legs stretched out, both paws on its belly beside the hollow with the ball. Rings run through the hide from there.
  Small round ears, bristles for brows and on the chin, a faint smile, the eyes on the ball.
- Cannon: stubby, on two spoked wheels, smoke at the muzzle.
- Goblin: wide-eyed, knees together, pulls a dented cooking pot over its head with both hands.
- Tree behind them: broken off, an earlier ball stuck in it.
- Base: forest floor with spare balls, a chipped axe, a crumpled arrow, the burning linstock, stones, grass.

FDM: thicker bristles, claws, fingers and spokes, fewer bristles, deeper rings, wider grooves.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y and -X, toward the cannon; the goblin is at -X.
"""
from detailkit import rustmodel

META = {"name": "Gumberoo", "diam": 50.0, "size": "L", "height": 27.2, "color": (52, 52, 58)}
TAGS = {"category": "monster", "race": "gumberoo", "creature_type": "monstrosity", "role": "bouncer of bullets", "armor": "none",
        "weapons": ["claws", "bite"], "gear": ["cannon", "cannonballs", "cooking pot", "axe", "linstock"],
        "features": ["rubbery hide", "cannonball in the belly", "bristly brows", "goblin under a pot", "broken tree"],
        "pose": "sitting, looking down at the cannonball sunk in its belly"}
INFO = {}


def build():
    return rustmodel.build("gumberoo", INFO)  # dnd-models/src/models/gumberoo.rs


def measure_height(m):
    """Top of the ears above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gumberoo.py",
#  "items": [
#   {"id": "detail:gumberoo", "name": "Gumberoo", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "hills"],
#     "features": ["bristly brows", "broken tree", "cannonball in the belly", "goblin under a pot", "rubbery hide"],
#     "gear": ["axe", "cannon", "cannonballs", "cooking pot", "linstock"],
#     "origin": ["american"],
#     "pose": ["sitting, looking down at the cannonball sunk in its belly"],
#     "race": ["gumberoo"],
#     "role": ["bouncer of bullets"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
