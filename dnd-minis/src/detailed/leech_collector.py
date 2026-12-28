"""Leech Collector (#1799), Medium NPC, 25 mm base: a gaunt man on one leg in a bog pool, picking the catch off his other shin.

He uses himself as bait. The left leg is pulled up across him, bare and hung with leeches; bent over it with the tip of his tongue
out, he has one by the tail in his tweezers, stretched long and not letting go. The other hand holds the jar ready under the knee.
A leech he has not noticed is climbing his hat.

Collector: `Coat` is one distance function in the torso frame, a short tail coat hanging open over the thighs. `leech` is a
tapering tube with ring grooves and a sucker at each end. Base: `Bog` is one height field, a muddy bank round still water with
ripple rings about the leg.

Townsfolk NPC; the SRD has no leech collector, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Leech Collector", "diam": 25.0, "size": "M", "height": 29.0, "color": (96, 112, 92)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "leech collector", "armor": "none",
        "weapons": [], "gear": ["tweezers", "leech jar", "satchel"],
        "features": ["tall hat", "tail coat", "rolled trousers", "bare feet", "leeches", "long hair", "bog pool", "water lilies", "reeds",
                     "frog", "heron track"],
        "pose": "on one leg in the water, pulling a leech off the raised shin"}
INFO = {}


def build():
    return rustmodel.build("leech_collector", INFO)  # dnd-models/src/models/leech_collector.rs


def measure_height(m):
    """Front rim of the hat's crown above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/leech_collector.py",
#  "items": [
#   {"id": "detail:leech_collector", "name": "Leech Collector", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/leech_collector.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["bare feet", "bog pool", "frog", "heron track", "leeches", "long hair", "reeds", "rolled trousers", "tail coat", "tall hat", "water lilies"],
#     "gear": ["leech jar", "satchel", "tweezers"],
#     "pose": ["on one leg in the water, pulling a leech off the raised shin"],
#     "race": ["human"],
#     "role": ["leech collector"]}}
#  ]}
# ///
