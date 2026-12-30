"""Archmage (#1065), Medium, 25 mm base: someone is shooting at him.

The left hand holds up a Shield, in which the bolts have stuck; the wand in the right one is about to answer. He looks at neither.
He looks down, to see whether the cat behind the Shield is still asleep.

Pointed hat with a wide brim, long beard and hair, a robe with a stole, wide sleeves, a cloak to the floor with a high collar. The
Shield is a part of a sphere made of six-sided plates of force, fed by two streams from the floor; a burst of rays gathers at the
tip of the wand. Base: paving with a seven-pointed star cut into it.

Hit points 170, armor class 17 and challenge 12 from the SRD 5.2 stat block, which is Medium or Small. The Shield is his
Protective Magic, the burst at the wand his Arcane Burst.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Archmage", "diam": 25.0, "size": "M", "height": 29.0, "color": (70, 84, 140)}
TAGS = {"category": "monster",
        "race": "human",
        "creature_type": "humanoid",
        "role": "wizard",
        "weapons": ["wand"],
        "gear": ["hat", "cloak", "stole"],
        "armor": "none",
        "features": ["robe", "beard", "force shield", "stuck bolts", "sleeping cat", "magic circle"],
        "pose": "holding up a shield of force, wand raised, looking down at a cat"}
INFO = {}


def build():
    return rustmodel.build("archmage", INFO)  # dnd-models/src/models/archmage.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/archmage.py",
#  "items": [
#   {"id": "detail:archmage", "name": "Archmage", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "hp": 170, "armor_class": 17, "challenge": 12.0, "stat_block": "Archmage (SRD 5.2)", "engraved": "HP 170",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["force"],
#     "environment": ["ruins", "urban"],
#     "features": ["beard", "force shield", "magic circle", "robe", "sleeping cat", "stuck bolts"],
#     "gear": ["cloak", "hat", "stole"],
#     "immunity": ["psychic"],
#     "pose": ["holding up a shield of force, wand raised, looking down at a cat"],
#     "race": ["human"],
#     "role": ["wizard"],
#     "weapons": ["wand"]}}
#  ]}
# ///
