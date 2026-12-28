"""Dove Keeper (#1751), Medium NPC, 25 mm base: an old man of the desert town letting a message dove go.

Both hands are opened upward and his face follows the bird: it has just left his right hand, wings up, a message tube on its leg.
Moulted feathers are stuck in his turban. Behind him stands a piece of the dovecote wall with nest holes; one dove sits on top,
another looks out of its hole at the seed on the ground.

Clothes: two `Swept` garments from ferryman.py, a long robe and a patched coat that is open in front. Doves: `dove` (folded wings)
and `wing` (a spread wing, feathers fanned in the plane of the wing).

Townsfolk NPC; the SRD has no dove keeper, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Dove Keeper", "diam": 25.0, "size": "M", "height": 28.0, "color": (186, 158, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "dove keeper", "armor": "none",
        "weapons": [], "gear": ["message tubes", "seed pouch", "turban"],
        "features": ["long beard", "patched robe", "feathers in the turban", "doves", "mud-brick nest wall", "scattered seed"],
        "pose": "face raised, both hands opened upward, a message dove just leaving the right one"}
INFO = {}


def build():
    return rustmodel.build("dove_keeper", INFO)  # dnd-models/src/models/dove_keeper.rs


def measure_height(m):
    """Top of the turban above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dove_keeper.py",
#  "items": [
#   {"id": "detail:dove_keeper", "name": "Dove Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/dove_keeper.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["doves", "feathers in the turban", "long beard", "mud-brick nest wall", "patched robe", "scattered seed"],
#     "gear": ["message tubes", "seed pouch", "turban"],
#     "pose": ["face raised, both hands opened upward, a message dove just leaving the right one"],
#     "race": ["human"],
#     "role": ["dove keeper"]}}
#  ]}
# ///
