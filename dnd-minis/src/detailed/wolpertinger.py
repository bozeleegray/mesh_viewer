"""Wolpertinger, Small, 25 mm base: the chimeric hare of Bavarian folklore, a hare with roe-deer antlers, a
bird's wings and little fangs, caught sitting up on a forest stump beside a beer stein it has knocked over
(the traditional bait), wings going up to be off.

Detail pass:
- Body: a hare's build with a deep chest, arched back, folded haunches, long hind feet with toes, and forepaws held
  up (it was a pile of smooth balls), in lock fur that follows the body, with a thick ruff and a flagged tail.
- Head: turned to its left, with a long cheeked face, split lip, whisker pads, lidded eyes and two fangs.
- Ears: long, broad and cupped, swept back out of the way of the antlers, one of them half cocked.
- Antlers: forked roe antlers with pearled burrs, standing clear in front of the ears.
- Wings: raised and half spread, with two layers of coverts over fanned primaries (they were flat combs).
- Base (earth): a stump with bark, growth rings and roots; an overturned, studded stein with beer foaming out,
  toadstools and leaves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Wolpertinger", "diam": 25.0, "size": "S", "height": 18.0, "color": (150, 120, 92)}
TAGS = {"category": "monster", "race": "wolpertinger", "creature_type": "monstrosity", "role": "trickster",
        "weapons": ["fangs", "antlers"], "gear": ["beer stein"], "armor": "none",
        "features": ["long ears", "antlers", "wings", "fangs", "fur"], "pose": "sitting up on a stump, wings rising"}
INFO = {}


def build():
    return rustmodel.build("wolpertinger", INFO)  # dnd-models/src/models/wolpertinger.rs


def measure_height(m):
    """Top of the head above the base top (ears and antlers excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wolpertinger.py",
#  "items": [
#   {"id": "detail:wolpertinger", "name": "Wolpertinger", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/wolpertinger.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["antlers", "fangs", "fur", "long ears", "wings"],
#     "gear": ["beer stein"],
#     "origin": ["germanic"],
#     "pose": ["sitting up on a stump, wings rising"],
#     "race": ["wolpertinger"],
#     "region": ["bavarian"],
#     "role": ["trickster"],
#     "weapons": ["antlers", "fangs"]}}
#  ]}
# ///
