"""Onyudo, Large, 50 mm base: the great priest of Japanese folklore, a gigantic shaven-headed monk who
appears on mountain roads at night, growing taller the longer one looks up at him; looking down at his feet
makes him shrink away. He towers over a tiny frightened traveller on the road, rising out of a bank of
mist, his robe and stole hanging in heavy folds, a ringed priest's staff (shakujo) in one hand and the other
reaching down, his heavy-browed face leaning over to look at the traveller.

Built directly as one signed-distance field in the 50 mm frame: a mist bank at the giant's feet (merged
lobes), a tall robe (Dress) with a kesa stole draped over one shoulder and its ring, huge sleeves, a reaching
hand with thick fingers, a staff with a ringed finial, a big bald head with a heavy brow, deep eyes, broad
nose, a downturned mouth and long earlobes; a tiny traveller (straw hat, cape, walking stick) cowering on
the road.

Base (rocky): a mountain road.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Onyudo", "diam": 50.0, "size": "L", "height": 40.0, "color": (130, 120, 110)}
TAGS = {"category": "monster", "race": "onyudo", "creature_type": "giant", "role": "omen",
        "weapons": ["shakujo staff"], "gear": ["kesa stole"], "armor": "none",
        "features": ["giant monk", "bald head", "mist", "tiny traveller"],
        "pose": "towering over a traveller, leaning down, staff in hand"}
INFO = {}


def build():
    return rustmodel.build("onyudo", INFO)  # dnd-models/src/models/onyudo.rs


def measure_height(m):
    """Top of the staff finial or the head, whichever is higher, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/onyudo.py",
#  "items": [
#   {"id": "detail:onyudo", "name": "Onyudo", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["mountain"],
#     "features": ["bald head", "giant monk", "mist", "tiny traveller"],
#     "gear": ["kesa stole"],
#     "origin": ["japanese"],
#     "pose": ["towering over a traveller, leaning down, staff in hand"],
#     "race": ["onyudo"],
#     "role": ["omen"],
#     "weapons": ["shakujo staff"]}}
#  ]}
# ///
