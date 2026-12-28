"""Tomb Guardian (#1779), Medium NPC, 25 mm base: an old dwarf on one knee before the tomb of his kings, both hands on an
upright greathammer. He has knelt there for forty years: his beard has grown down over the hammer and the step to the ground, and
the vigil candles have burned down on his shoulders and his helmet. One eye is still open behind the half mask, on the mouse
that helps itself from the offering bowl.

Antique plate with layered pauldrons and tassets, half mask, ridged helmet, cloak with the sign of a hammer under an arch.
Base: tomb step with runes, candles, offering bowl.

Townsfolk NPC of the Ancestral Tomb Entrance (`village:mtn_tomb`); the SRD has no tomb guardian, so the base carries the
Veteran stand-in (HP 58).
"""
from detailkit import rustmodel

META = {"name": "Tomb Guardian", "diam": 25.0, "size": "M", "height": 31.5, "color": (138, 142, 150)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "tomb guardian", "armor": "plate",
        "weapons": ["greathammer"], "gear": ["vigil candles", "offering bowl", "cloak"],
        "features": ["beard to the ground", "half mask", "candles on helmet and shoulders", "one eye shut", "mouse", "runes"],
        "pose": "kneeling, both hands on an upright greathammer"}


def build():
    return rustmodel.build("tomb_guardian")  # dnd-models/src/models/tomb_guardian.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tomb_guardian.py",
#  "items": [
#   {"id": "detail:tomb_guardian", "name": "Tomb Guardian", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.5, "hp": 58, "armor_class": 17, "challenge": 3.0, "stat_block": "Veteran (SRD 5.1)", "engraved": "HP 58 (Veteran)",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["mountain"],
#     "features": ["beard to the ground", "candles on helmet and shoulders", "half mask", "mouse", "one eye shut", "runes"],
#     "gear": ["cloak", "offering bowl", "vigil candles"],
#     "pose": ["kneeling, both hands on an upright greathammer"],
#     "race": ["dwarf"],
#     "role": ["tomb guardian"],
#     "weapons": ["greathammer"]}}
#  ]}
# ///
