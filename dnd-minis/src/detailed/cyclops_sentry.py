"""Cyclops Sentry, Huge, on the 50 mm Large base (#1053): a one-eyed giant on guard, its weight on a knobbed club planted
at its right side, the left hand open at its hip.

Body on the human kit (`pose.torso`, `arm`, `leg`, `boot_ops`, `head`), heavy in the trunk with a full belly. The head
keeps the human kit's cranium, cheeks and jaw, with a heavy brow ridge across the forehead and a single large eye in
its socket in place of the two eyes. The club is gripped by the ogre's hand (`ogre.grip`): a haft tapering to a
knobbed head with four iron spikes. A leather belt with three iron rings hangs a hide loincloth in three flaps.

Base (earth): textured as the other giants'.

Name, size and hit points from the Monster Manual (2024), stat block: Huge giant, CR 6, AC 14, 138 hit points.
Original sculpt.

Conventions: millimetres, Z up, the cyclops faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cyclops Sentry", "diam": 50.0, "size": "L", "height": 45.0, "color": (150, 140, 120)}
TAGS = {"category": "monster", "race": "cyclops", "creature_type": "giant", "role": "sentry",
        "weapons": ["stone club"], "gear": ["belt", "iron rings", "hide loincloth"], "armor": "none",
        "features": ["one eye", "brow ridge", "iron spikes", "muscular"],
        "pose": "on guard, weight on a club planted at his right side"}
INFO = {}


def build():
    return rustmodel.build("cyclops_sentry", INFO)  # dnd-models/src/models/cyclops_sentry.rs


def measure_height(m):
    """Top of the head above the base top (the club head is lower)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cyclops_sentry.py",
#  "items": [
#   {"id": "detail:cyclops_sentry", "name": "Cyclops Sentry", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "hp": 138, "armor_class": 14, "challenge": 6.0, "stat_block": "Cyclops Sentry (Monster Manual 2024)", "engraved": "HP 138",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning"],
#     "environment": ["hills", "mountain", "ruins"],
#     "features": ["brow ridge", "iron spikes", "muscular", "one eye"],
#     "gear": ["belt", "hide loincloth", "iron rings"],
#     "pose": ["on guard, weight on a club planted at his right side"],
#     "race": ["cyclops"],
#     "role": ["sentry"],
#     "weapons": ["stone club"]}}
#  ]}
# ///
