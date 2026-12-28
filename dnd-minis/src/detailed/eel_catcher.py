"""Eel Catcher (#1795), Medium NPC, 25 mm base: a swamp villager losing the fight with his catch.

His left boot has come down on the bucket and rolled it over; he topples backward on a bent right leg, left arm flung
out for balance. A big eel has wound itself round his right arm: its tail lies across his shoulders behind the neck, the
body coils down the sleeve, and he has it by the throat, but the head arches back over his fist and gapes at his face.

Torso: an elliptical profile in a frame leaning back (`Torso`), once for the shirt and once, grown, for the bib of the
waders. Eels: `eel_ops` sweeps a body along a spline with a dorsal fin on a given side and a head with gaping jaws.

Base: rippled shallow water, a wattle fence of woven withies between stakes (the eel pen), a frog on one stake, an eel
going over the top, a wicker eel trap leaning on the fence, two more eels leaving the bucket with the spill, reedmace.

Townsfolk NPC; the SRD has no eel catcher, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Eel Catcher", "diam": 25.0, "size": "M", "height": 27.1, "color": (104, 116, 88)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "eel catcher", "armor": "none",
        "gear": ["bucket", "eel trap", "knife"],
        "features": ["eels", "waders", "slouch hat", "beard", "slime", "wattle fence", "frog", "shallow water"],
        "pose": "slipping on a bucket, an eel wound round one arm"}
INFO = {}


def build():
    return rustmodel.build("eel_catcher", INFO)  # dnd-models/src/models/eel_catcher.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/eel_catcher.py",
#  "items": [
#   {"id": "detail:eel_catcher", "name": "Eel Catcher", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.1, "preview": "dnd-minis/previews/detail/eel_catcher.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["beard", "eels", "frog", "shallow water", "slime", "slouch hat", "waders", "wattle fence"],
#     "gear": ["bucket", "eel trap", "knife"],
#     "pose": ["slipping on a bucket, an eel wound round one arm"],
#     "race": ["human"],
#     "role": ["eel catcher"]}}
#  ]}
# ///
