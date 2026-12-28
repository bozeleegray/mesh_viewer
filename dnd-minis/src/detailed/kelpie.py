"""Kelpie, Large, 50 mm base: the shape-shifting water-horse of Scottish folklore stepping out of a dark loch
onto the shingle, neck arched and head turned to its left, jaws open, the left foreleg raised. Its mane and tail are
wet water-weed. It wears the bridle of the tales (whoever takes a kelpie's bridle commands it) with the reins
torn, and its hooves point backwards, the mark by which a kelpie is known.

Built here (detail pass; the Horse kit is no longer used):
- Body: trunk and neck are lofted skins (`Loft`), with separate shoulder, triceps, breast, rib, flank, croup, thigh
  and gaskin masses; the head is the Hippocampus's (`hippocampus.head_ops`).
- Legs: forearm, knee, cannon with its tendon, fetlock, pastern and reversed hoof (`leg`), with wet feathering.
- Weed: `drape` lets every strand fall under gravity over the skin, so mane, forelock, tail and reins lie on the
  body and hang free where the body ends. The tail trails into the loch and fans out on the surface.
- Base: one height field: a pebbled bank sloping under the water, ripples spreading from each leg and from the tail.
- Props: a Pictish stone (crescent and V-rod, mirror and comb), bulrushes, lily pads, a lost boot.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kelpie", "diam": 50.0, "size": "L", "height": 33.0, "color": (62, 84, 88)}
TAGS = {"category": "monster", "race": "kelpie", "creature_type": "fey", "role": "lure",
        "weapons": ["bite", "hooves"], "gear": ["bridle"], "armor": "none",
        "features": ["weed mane", "weed tail", "reversed hooves", "torn bridle", "pictish stone"],
        "pose": "stepping out of a loch, foreleg raised"}
INFO = {}


def build():
    return rustmodel.build("kelpie", INFO)  # dnd-models/src/models/kelpie.rs


def measure_height(m):
    """Top of the poll above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kelpie.py",
#  "items": [
#   {"id": "detail:kelpie", "name": "Kelpie", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/kelpie.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["water"],
#     "features": ["pictish stone", "reversed hooves", "torn bridle", "weed mane", "weed tail"],
#     "gear": ["bridle"],
#     "origin": ["irish", "scottish"],
#     "pose": ["stepping out of a loch, foreleg raised"],
#     "race": ["kelpie"],
#     "role": ["lure"],
#     "weapons": ["bite", "hooves"]}}
#  ]}
# ///
