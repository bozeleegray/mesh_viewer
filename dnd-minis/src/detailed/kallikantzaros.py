"""Kallikantzaros (#2730), Medium, 25 mm base: the Christmas goblin of Greek folklore. All year these goblins saw at the World Tree that
carries the earth; for the twelve days of Christmas they leave it to play pranks, and the tree heals. A colander on the doorstep stops
them: they have to count its holes, and cannot say "three", a holy number.

- Goblin: black and shaggy, with donkey's ears, goat's hooves, tusks and a long tail, on a log with the colander upside down on its lap.
  One claw is on a hole, two fingers of the other hand are up, and the third will not follow. It squints at that finger, tongue out.
- Slate in front: one, two, crossed out; one, two, crossed out; one, two.
- World Tree behind it, sawed halfway through. The saw is stuck, and a shoot with leaves has grown round the blade.
- On the tree the earth: a clod with turf, cypresses and a tiled house. A cousin is stuck head first in the chimney.
- Base: soil and sawdust.

FDM: thicker fingers, tusks, blade, shoot and leaves, fewer holes, teeth and tufts, larger pupils and grooves.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y; the goblin sits at -X, the tree stands behind it at +X.
"""
from detailkit import rustmodel

META = {"name": "Kallikantzaros", "diam": 25.0, "size": "M", "height": 32.0, "color": (92, 74, 64)}
TAGS = {"category": "monster", "race": "kallikantzaros", "creature_type": "fey", "role": "prankster", "armor": "none",
        "weapons": ["saw", "claws", "tusks"], "gear": ["colander", "saw", "slate"],
        "features": ["donkey's ears", "goat's hooves", "long tail", "tusks", "shaggy fur", "world tree", "house", "cousin in the chimney"],
        "pose": "sitting on a log, counting the holes of a colander on two fingers"}
INFO = {}


def build():
    return rustmodel.build("kallikantzaros", INFO)  # dnd-models/src/models/kallikantzaros.rs


def measure_height(m):
    """Hoof of the cousin in the chimney above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kallikantzaros.py",
#  "items": [
#   {"id": "detail:kallikantzaros", "name": "Kallikantzaros", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["caves", "forest", "underdark", "urban"],
#     "features": ["cousin in the chimney", "donkey's ears", "goat's hooves", "house", "long tail", "shaggy fur", "tusks", "world tree"],
#     "gear": ["colander", "saw", "slate"],
#     "origin": ["greek"],
#     "pose": ["sitting on a log, counting the holes of a colander on two fingers"],
#     "race": ["kallikantzaros"],
#     "role": ["prankster"],
#     "weapons": ["claws", "saw", "tusks"]}}
#  ]}
# ///
