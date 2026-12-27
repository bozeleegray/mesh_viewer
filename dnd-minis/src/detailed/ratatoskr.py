"""Ratatoskr, Small, 25 mm base: the squirrel of Norse mythology that runs up and down the world tree Yggdrasil, carrying messages between the eagle at its top and the dragon Níðhöggr beneath its roots. It dashes head-first down a stretch of the great trunk, bushy tail raised, with a small horn on its snout as in a 17th-century Icelandic manuscript drawing.

Built here:
- Trunk: a stretch of Yggdrasil broken off in jagged splinters, deeply furrowed bark, buttress roots.
- Squirrel: a seamless spline-swept body (the technique of `giant_weasel.py`) wrapped to the curve of the bark,
  all four feet gripping; round hips, long hind feet, small hands; rounded head with a short snout, big eyes,
  tufted pointed ears and the little snout horn; a broad, flat, grooved S-curved plume of a tail whose tip
  rests on the broken top.
- The eagle's message: one of its feathers lying at the foot of the trunk.

Base (earth): forest floor with a few fallen leaves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ratatoskr", "diam": 25.0, "size": "S", "height": 21.0, "color": (168, 96, 58)}
TAGS = {"category": "monster", "race": "ratatoskr", "creature_type": "beast", "role": "messenger of the world tree",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["squirrel", "bushy tail", "ear tufts", "small horn", "world tree trunk", "roots", "eagle feather"],
        "pose": "running head-first down the trunk of yggdrasil"}
INFO = {}


def build():
    return rustmodel.build("ratatoskr", INFO)  # dnd-models/src/models/ratatoskr.rs


def measure_height(m):
    """Top of the trunk above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ratatoskr.py",
#  "items": [
#   {"id": "detail:ratatoskr", "name": "Ratatoskr", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/ratatoskr.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["forest"],
#     "features": ["bushy tail", "eagle feather", "ear tufts", "roots", "small horn", "squirrel", "world tree trunk"],
#     "origin": ["norse"],
#     "pose": ["running head-first down the trunk of yggdrasil"],
#     "race": ["ratatoskr"],
#     "role": ["messenger of the world tree"],
#     "weapons": ["bite"]}}
#  ]}
# ///
