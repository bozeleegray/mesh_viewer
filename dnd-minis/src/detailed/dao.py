"""Dao, Large, 50 mm base: a greedy genie of the elemental plane of earth, bursting out of the floor of a mine and
winding up a stone maul in both fists.

Body: a heavy, big-bellied torso with fissured stone skin, broad shoulders set with crystals. Below the belt there are
no legs but a leaning column of tumbling, faceted boulders that widens into the hole it broke.
Head: a scowling, heavy-browed face with tusks, a crest of crystals growing from the bald scalp, hoop earrings, a gem
in the forehead and a square beard in three braids held by metal rings.
Jewelry: a jeweled collar, arm rings and bracers, and a plated belt with a great cut gem.
Maul: a squared block of dressed stone, banded with iron, a gem set in each striking face.

Base (earth): heaved-up slabs round the hole, crystals bursting up behind, and what the miners left: a tipped ore cart
spilling cut gems, and a pickaxe.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, the dao faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Dao", "diam": 50.0, "size": "L", "height": 45.0, "color": (168, 128, 84)}
TAGS = {"category": "monster", "race": "dao", "creature_type": "elemental", "role": "slaver noble",
        "weapons": ["maul"], "gear": ["maul", "jeweled collar", "gem belt", "earrings", "ore cart", "pickaxe"],
        "armor": "none", "features": ["boulder column body", "crystal crest", "fissured skin", "tusks", "braided beard", "crystals"],
        "pose": "bursting from the ground, maul drawn back in both fists"}
INFO = {}


def build():
    return rustmodel.build("dao", INFO)  # dnd-models/src/models/dao.rs


def measure_height(m):
    """Top of the skull, without the crystal crest or the maul, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dao.py",
#  "items": [
#   {"id": "detail:dao", "name": "Dao", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "preview": "dnd-minis/previews/detail/dao.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["caves", "mountain", "plane-of-earth", "underdark"],
#     "features": ["boulder column body", "braided beard", "crystal crest", "crystals", "fissured skin", "tusks"],
#     "gear": ["earrings", "gem belt", "jeweled collar", "maul", "ore cart", "pickaxe"],
#     "pose": ["bursting from the ground, maul drawn back in both fists"],
#     "race": ["dao"],
#     "role": ["slaver noble"],
#     "weapons": ["maul"]}}
#  ]}
# ///
