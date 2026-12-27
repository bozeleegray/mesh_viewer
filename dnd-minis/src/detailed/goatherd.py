"""Goatherd (#1771), Medium NPC, 25 mm base: a girl sits on a rock and plays her reed pipe with her eyes shut, lost in the
tune. The nanny goat behind her has lifted the straw hat off her head and is eating it, brim first. The kid at her feet is
the only one who listens, and it has fallen asleep.

Two plaits and the hair that stood up when the hat went, sheepskin vest with the fleece at its edges, full linen sleeves,
tunic over her lap, leggings wound with thongs, the crook across her knees. Base: rocky ledge, a satchel with a cheese that
has been started, edelweiss, grass.

Townsfolk NPC of the Goat Byre (`village:mtn_goat_byre`); the SRD has no goatherd, so the base carries the Commoner
stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Goatherd", "diam": 25.0, "size": "M", "height": 23.0, "color": (166, 150, 124)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "goatherd", "armor": "none",
        "weapons": [], "gear": ["reed pipe", "shepherd's crook", "satchel", "cheese", "straw hat"],
        "features": ["plaits", "sheepskin vest", "wound leggings", "goat eating her hat", "sleeping kid", "edelweiss"],
        "pose": "seated on a rock, playing a pipe with her eyes shut"}


def build():
    return rustmodel.build("goatherd")  # dnd-models/src/models/goatherd.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goatherd.py",
#  "items": [
#   {"id": "detail:goatherd", "name": "Goatherd", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["mountain"],
#     "features": ["edelweiss", "goat eating her hat", "plaits", "sheepskin vest", "sleeping kid", "wound leggings"],
#     "gear": ["cheese", "reed pipe", "satchel", "shepherd's crook", "straw hat"],
#     "pose": ["seated on a rock, playing a pipe with her eyes shut"],
#     "race": ["human"],
#     "role": ["goatherd"]}}
#  ]}
# ///
