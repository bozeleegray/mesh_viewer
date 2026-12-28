"""Town Crier (#1720), Medium NPC, 25 mm base: a stout man in full voice, the bell swung high and the news unrolled.

He leans back behind his belly with his chin up and his mouth wide open. The right hand swings a handbell mouth up, the
clapper thrown against its lip; the left holds out the top roller of a scroll so long that it reaches the street and
runs on over the cobbles. A dog howls along with the bell and the pigeon on the notice post is about to leave.

Clothes: tricorn over a powdered wig with side rolls and a ribboned queue, neckcloth, long frogged coat (`Coat`, an elliptical
profile swept up a leaning centre line) with deep cuffs, breeches, stockings, buckled shoes. The staff of office hangs
across the back from a baldric.

Townsfolk NPC; the SRD has no town crier, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Town Crier", "diam": 25.0, "size": "M", "height": 24.6, "color": (150, 92, 84)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "town crier",
        "weapons": ["none"], "gear": ["handbell", "scroll", "staff of office", "notice post"], "armor": "none",
        "features": ["tricorn hat", "powdered wig", "frogged coat", "howling dog", "pigeon", "cobblestones"],
        "pose": "crying the news, bell swung high, a long scroll unrolled to the ground"}
INFO = {}


def build():
    return rustmodel.build("town_crier", INFO)  # dnd-models/src/models/town_crier.rs


def measure_height(m):
    """Top of the hat's crown above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/town_crier.py",
#  "items": [
#   {"id": "detail:town_crier", "name": "Town Crier", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.6, "preview": "dnd-minis/previews/detail/town_crier.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cobblestones", "frogged coat", "howling dog", "pigeon", "powdered wig", "tricorn hat"],
#     "gear": ["handbell", "notice post", "scroll", "staff of office"],
#     "pose": ["crying the news, bell swung high, a long scroll unrolled to the ground"],
#     "race": ["human"],
#     "role": ["town crier"]}}
#  ]}
# ///
