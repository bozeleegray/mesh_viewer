"""Tokoloshe, Small, 25 mm base: the dwarf-like water spirit of Nguni mythology in South African folklore, said to
bite off the toes of sleepers, so that people raise their beds on bricks; it becomes invisible by drinking water
or swallowing a stone. With a finger to its lips it stands before a bed raised on bricks and reaches up behind
itself for the feet that stick out over the edge.

- Hip-high, hairy body with long arms, a large head with pierced, empty eye sockets and tousled hair, and a belt
  of hide.
- The bed has three bricks under each leg, a stuffed mattress, and a blanket that is too short for the sleeper.

Base: a swept earth floor with the calabash and the pebbles that make it invisible.

FDM: thicker tips, cords and teeth; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tokoloshe", "diam": 25.0, "size": "S", "height": 15.3, "color": (92, 70, 58)}
TAGS = {"category": "monster",
        "race": "tokoloshe",
        "creature_type": "fey",
        "role": "sleep-haunting water spirit",
        "weapons": ["bite", "claws"],
        "gear": ["hide belt", "calabash"],
        "armor": "none",
        "features": ["hairy body", "empty eye sockets", "bed on bricks", "sleeper's feet", "pebbles"],
        "pose": "standing under a bed, a finger to its lips, reaching up for the sleeper's toes"}
INFO = {}


def build():
    return rustmodel.build("tokoloshe", INFO)  # dnd-models/src/models/tokoloshe.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tokoloshe.py",
#  "items": [
#   {"id": "detail:tokoloshe", "name": "Tokoloshe", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.3, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "urban", "water"],
#     "features": ["bed on bricks", "empty eye sockets", "hairy body", "pebbles", "sleeper's feet"],
#     "gear": ["calabash", "hide belt"],
#     "origin": ["african"],
#     "pose": ["standing under a bed, a finger to its lips, reaching up for the sleeper's toes"],
#     "race": ["tokoloshe"],
#     "region": ["south african"],
#     "role": ["sleep-haunting water spirit"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
