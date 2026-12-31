"""Dahu (#2761), Medium, 25 mm base: the mountain goat of the French and Swiss Alps whose legs are shorter on one side. It stands level on
a steep slope and can walk round its mountain one way only. The hunter calls from behind; it turns round, its long legs are uphill, and it
rolls down into the sack.

- Dahu: level on the slope, the two right legs short, the two left ones long, each hoof on its ledge. It wears the hunter's hat, the hooked
  horns out through the brim, chews an edelweiss and looks down at the boots.
- Marmot on the crest, both paws at its mouth: it called from behind, and the one who turned round was the hunter.
- Hunter: head first in the sack marked DAHU at the foot of the slope. Hobnailed boots, ribbed socks and patched breeches are in the air,
  the fingers of one hand on the rim.
- Base: a mountain of layered rock, stones, grass, a walking stick, an edelweiss.

FDM: no letters, laces and rings on the horns, fewer tufts, petals and fingers, thicker ears, feather, stems and stick.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y; the mountain rises toward -X, the hunter is at +X.
"""
from detailkit import rustmodel

META = {"name": "Dahu", "diam": 25.0, "size": "M", "height": 30.7, "color": (142, 112, 82)}
TAGS = {"category": "monster", "race": "dahu", "creature_type": "beast", "role": "hunted animal", "armor": "none",
        "weapons": ["horns", "hooves"], "gear": ["hat", "edelweiss", "sack", "walking stick"],
        "features": ["legs shorter on one side", "hooked horns", "goatee", "steep slope", "marmot", "hunter head first in a sack"],
        "pose": "standing level across a steep slope, looking down at the hunter in the sack"}
INFO = {}


def build():
    return rustmodel.build("dahu", INFO)  # dnd-models/src/models/dahu.rs


def measure_height(m):
    """Top of the horns above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dahu.py",
#  "items": [
#   {"id": "detail:dahu", "name": "Dahu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.7, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["grassland", "hills", "mountain"],
#     "features": ["goatee", "hooked horns", "hunter head first in a sack", "legs shorter on one side", "marmot", "steep slope"],
#     "gear": ["edelweiss", "hat", "sack", "walking stick"],
#     "origin": ["french"],
#     "pose": ["standing level across a steep slope, looking down at the hunter in the sack"],
#     "race": ["dahu"],
#     "role": ["hunted animal"],
#     "weapons": ["hooves", "horns"]}}
#  ]}
# ///
