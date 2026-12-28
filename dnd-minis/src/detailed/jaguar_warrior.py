"""Jaguar Warrior (#1827), Medium NPC, 25 mm base: a temple gate guard in a full jaguar suit, his face looking out through its jaws.

He lunges with his left foot up on a fallen gate stone, the feather-fringed shield thrust forward and the obsidian-edged
club drawn back over the right shoulder. The suit is one skin (torso profile in a leaning frame, legs, sleeves, hood)
that takes the rosettes before anything is worn over it; the hood's jaws are then cut open and the face set inside.

Base: flagstones, the gate stone carved with a fanged mask, broad leaves, a snapped arrow.

Townsfolk NPC; the SRD has no jaguar warrior, so the base carries the Tribal Warrior stand-in (HP 11).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Jaguar Warrior", "diam": 25.0, "size": "M", "height": 25.5, "color": (150, 118, 70)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "jaguar warrior", "armor": "hide",
        "weapons": ["obsidian-edged club"], "gear": ["feather-fringed shield", "snapped arrow"],
        "features": ["jaguar suit", "jaguar-head helm", "feather crest", "loincloth", "wrist bands", "carved stone", "leaves"],
        "pose": "lunging from a carved stone, shield forward, club drawn back"}
INFO = {}


def build():
    return rustmodel.build("jaguar_warrior", INFO)  # dnd-models/src/models/jaguar_warrior.rs


def measure_height(m):
    """Top of the jaguar's skull above the base top, without the plumes."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jaguar_warrior.py",
#  "items": [
#   {"id": "detail:jaguar_warrior", "name": "Jaguar Warrior", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.5, "preview": "dnd-minis/previews/detail/jaguar_warrior.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Tribal Warrior (SRD 5.1)", "engraved": "HP 11 (Tribal Warrior)",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["jungle", "urban"],
#     "features": ["carved stone", "feather crest", "jaguar suit", "jaguar-head helm", "leaves", "loincloth", "wrist bands"],
#     "gear": ["feather-fringed shield", "snapped arrow"],
#     "pose": ["lunging from a carved stone, shield forward, club drawn back"],
#     "race": ["human"],
#     "role": ["jaguar warrior"],
#     "weapons": ["obsidian-edged club"]}}
#  ]}
# ///
