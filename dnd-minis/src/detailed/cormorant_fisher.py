"""Cormorant Fisher (#1815), Medium NPC, 25 mm base: a night fisher in his punt, calling in a cormorant with its throat full.

He stands braced in the boat with his left foot up on the foredeck, the leashes held high in his left fist, and leans out over
the side to take the bird by the neck: it has landed on the gunwale, wings still up, with a fish too big for the ring round its
throat. A second cormorant swims in with its own catch on the other side; the iron fire basket burns on its pole over the bow.

Boat: one distance function (`Hull`) in a frame along the keel. Straw skirt: a radius table (`Skirt`) thrown over the legs, so
the straw drapes on the raised thigh. Birds: `bird` builds both from the neck path and the wing points.

Townsfolk NPC; the SRD has no cormorant fisher, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Cormorant Fisher", "diam": 25.0, "size": "M", "height": 26.0, "color": (92, 104, 118)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "cormorant fisher", "armor": "none",
        "weapons": ["knife"], "gear": ["leashes", "fire basket", "fish basket", "boat"],
        "features": ["cormorants", "straw skirt", "headcloth", "goatee", "straw sandals", "fish", "flames"],
        "pose": "foot up on the bow of a punt, leashes held high, reaching over the side for a cormorant with a full throat"}
INFO = {}


def build():
    return rustmodel.build("cormorant_fisher", INFO)  # dnd-models/src/models/cormorant_fisher.rs


def measure_height(m):
    """Top of the headcloth above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cormorant_fisher.py",
#  "items": [
#   {"id": "detail:cormorant_fisher", "name": "Cormorant Fisher", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/cormorant_fisher.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cormorants", "fish", "flames", "goatee", "headcloth", "straw sandals", "straw skirt"],
#     "gear": ["boat", "fire basket", "fish basket", "leashes"],
#     "pose": ["foot up on the bow of a punt, leashes held high, reaching over the side for a cormorant with a full throat"],
#     "race": ["human"],
#     "role": ["cormorant fisher"],
#     "weapons": ["knife"]}}
#  ]}
# ///
