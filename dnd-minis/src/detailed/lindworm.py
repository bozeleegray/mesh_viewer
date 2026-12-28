"""Lindworm, Large, 50 mm base: the wingless serpent-dragon of Norse and Germanic folklore, which lives deep in
the forest and broods over a treasure that grows as it grows. Swedish accounts give it a mane down the neck, eyes
like saucers, a forked tongue and a mouth full of white teeth. It lies in a ring round its hoard, climbs the back of
an old runestone and leans out over the top, its only two feet hooked over the stone's shoulders.

Detail pass (modelled from scratch; it was a Young Dragon's head and claws on a thin tube):
- Body: one form (`Hide`) from the skull over the stone and once round the base to a raised tail, with lapped scales
  that follow it, broad belly scutes, a mane of locks down the neck and hooked spines from there to the tail.
- Head: long jaws open on two full rows of teeth, ringed saucer eyes with slit pupils under heavy brows, a curled
  nose, short ringed horns, jowl spines and a forked tongue.
- Runestone: a rune serpent like those on the Swedish stones, its head and tail knotted in the middle. The band reads
  "raistu stain þinsi" ("raised this stone") in younger futhark.
- Hoard: a mound of coins with an iron-bound chest, a sword driven into it, a goblet, a crown, arm rings, a round
  shield and the helmeted skull of the last man who came for it.

Base (earth): forest floor with mossy stones and toadstools.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Lindworm", "diam": 50.0, "size": "L", "height": 36.0, "color": (86, 104, 70)}
TAGS = {"category": "monster", "race": "lindworm", "creature_type": "dragon", "role": "hoard guardian",
        "weapons": ["bite", "claws"], "gear": ["treasure hoard", "runestone"], "armor": "scale",
        "features": ["two legs", "wingless", "serpent body", "mane", "saucer eyes", "forked tongue", "horns", "back spines",
                     "runestone", "coins", "treasure chest", "goblet", "crown"],
        "pose": "coiled round its hoard and leaning out over a runestone, jaws open"}
INFO = {}


def build():
    return rustmodel.build("lindworm", INFO)  # dnd-models/src/models/lindworm.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and mane excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lindworm.py",
#  "items": [
#   {"id": "detail:lindworm", "name": "Lindworm", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/lindworm.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["forest"],
#     "features": ["back spines", "coins", "crown", "forked tongue", "goblet", "horns", "mane", "runestone", "saucer eyes", "serpent body", "treasure chest", "two legs", "wingless"],
#     "gear": ["runestone", "treasure hoard"],
#     "origin": ["germanic", "norse"],
#     "pose": ["coiled round its hoard and leaning out over a runestone, jaws open"],
#     "race": ["lindworm"],
#     "role": ["hoard guardian"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
