"""Graveyard Revenant (#1074), Huge, 50 mm base: the whole churchyard has a grievance.

The dead of a mass grave have risen as one: a giant of earth and corpses with headstones down its back, three skulls
that look three ways, and hands whose fingers are arms. Skulls, rib cages and more arms look out of the earth, roots
hold it together. A stone still stands beside it, and the spade of the sexton; the sexton has left.

Size, hit points 161, armor class 14 and challenge 7 from the Monster Manual (2024), as listed on aidedd.org; no
such stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Graveyard Revenant", "diam": 50.0, "size": "H", "height": 38.2, "color": (128, 118, 98)}
TAGS = {"category": "monster",
        "race": "revenant",
        "creature_type": "undead",
        "role": "brute",
        "weapons": ["fists"],
        "gear": ["headstones", "spade", "graveclothes"],
        "armor": "none",
        "features": ["three skulls", "corpses", "rib cages", "roots", "headstones"],
        "pose": "rising from a grave mound, one hand reaching down, one raised"}
INFO = {}


def build():
    return rustmodel.build("graveyard_revenant", INFO)  # dnd-models/src/models/graveyard_revenant.rs


def measure_height(m):
    """Crown of the middle skull above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/graveyard_revenant.py",
#  "items": [
#   {"id": "detail:graveyard_revenant", "name": "Graveyard Revenant", "kind": "monster", "size": "H", "base_mm": 50.0, "height_mm": 38.2, "hp": 161, "armor_class": 14, "challenge": 7.0, "stat_block": "Graveyard Revenant (Monster Manual 2024)", "engraved": "HP 161",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning", "necrotic"],
#     "environment": ["forest", "swamp", "urban"],
#     "features": ["corpses", "headstones", "rib cages", "roots", "three skulls"],
#     "gear": ["graveclothes", "headstones", "spade"],
#     "immunity": ["poison"],
#     "pose": ["rising from a grave mound, one hand reaching down, one raised"],
#     "race": ["revenant"],
#     "resistance": ["necrotic", "psychic"],
#     "role": ["brute"],
#     "weapons": ["fists"]}}
#  ]}
# ///
