"""Hidebehind, Large, 50 mm base: the night creature of American folklore that loggers blamed when one of them did not
come back to camp; it hides behind a tree or behind whoever looks for it, so nobody has seen it, and the smell of
alcohol keeps it away. It bends over a logger who looks for it with his lantern, in the wrong direction. The bottle
in his coat pocket is why it holds its nose.

- Tall, thin body with shaggy fur, one long-clawed hand above the logger's hat, thumb and finger of the other on its
  snout, one eye pressed shut.
- Logger with hat, suspenders and lantern, a bottle in his pocket.

Base: forest soil with the thin tree it stood behind before, a sawn stump and grass.

FDM: fewer locks of fur, thicker claws and lantern bars.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hidebehind", "diam": 50.0, "size": "L", "height": 43.8, "color": (70, 58, 48)}
TAGS = {"category": "monster",
        "race": "hidebehind",
        "creature_type": "monstrosity",
        "role": "stalker",
        "weapons": ["claws", "bite"],
        "gear": [],
        "armor": "none",
        "features": ["shaggy fur", "long claws", "logger with lantern", "bottle", "thin tree"],
        "pose": "bent over a logger from behind, holding its nose"}
INFO = {}


def build():
    return rustmodel.build("hidebehind", INFO)  # dnd-models/src/models/hidebehind.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hidebehind.py",
#  "items": [
#   {"id": "detail:hidebehind", "name": "Hidebehind", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 43.8, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["bottle", "logger with lantern", "long claws", "shaggy fur", "thin tree"],
#     "origin": ["american"],
#     "pose": ["bent over a logger from behind, holding its nose"],
#     "race": ["hidebehind"],
#     "role": ["stalker"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
