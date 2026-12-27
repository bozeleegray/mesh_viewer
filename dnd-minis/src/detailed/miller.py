"""Miller (#1687), Medium NPC, 25 mm base: a broad man with a full sack on his left shoulder has stopped to rub a pinch of
flour between finger and thumb. He has not noticed that a mouse has chewed a hole in the sack: the grain runs out behind
him onto a heap, and the mouse watches from the top of the sack while two others eat.

Soft slumped cap, bushy beard and moustache, belted smock with gathers on the chest, leg bands, low shoes; wooden scoop
and dust cloth at the belt. Base: cobbles and a worn millstone with an iron band, dressed furrows and its eye.

Townsfolk NPC of the Watermill (`village:rustic_watermill`); the SRD has no miller, so the base carries the Commoner
stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Miller", "diam": 25.0, "size": "M", "height": 22.6, "color": (186, 170, 140)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "miller", "armor": "none",
        "weapons": [], "gear": ["grain sack", "wooden scoop", "dust cloth", "millstone"],
        "features": ["soft cap", "bushy beard", "belted smock", "leg bands", "leaking sack", "three mice",
                     "dressed millstone"],
        "pose": "sack on the shoulder, rubbing a pinch of flour between finger and thumb"}


def build():
    return rustmodel.build("miller")  # dnd-models/src/models/miller.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/miller.py",
#  "items": [
#   {"id": "detail:miller", "name": "Miller", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.6, "preview": "dnd-minis/previews/detail/miller.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "urban"],
#     "features": ["belted smock", "bushy beard", "dressed millstone", "leaking sack", "leg bands", "soft cap", "three mice"],
#     "gear": ["dust cloth", "grain sack", "millstone", "wooden scoop"],
#     "pose": ["sack on the shoulder, rubbing a pinch of flour between finger and thumb"],
#     "race": ["human"],
#     "role": ["miller"]}}
#  ]}
# ///
