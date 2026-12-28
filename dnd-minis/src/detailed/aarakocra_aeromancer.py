"""Aarakocra Aeromancer, Medium, 25 mm base: a bird-folk of the high places standing on a rock, her staff raised in the
right hand and its wind-ring turning at the top, the left hand open, palm up. Eagle head with a strong hooked beak
and a crest of feathers swept back from the crown; a feathered breast and back, a folded pair of wings lying over the
shoulders and back; bare arms with three-fingered hands; scaled legs ending in talons.

Base (earth): a rock on the peak. Original design; the SRD has no aeromancer, so the base carries the Aarakocra
stand-in (SRD 5.1, HP 13).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Aarakocra Aeromancer", "diam": 25.0, "size": "M", "height": 24.0, "color": (150, 140, 120)}
TAGS = {"category": "monster", "race": "aarakocra", "creature_type": "humanoid", "role": "aeromancer",
        "armor": "none", "weapons": ["staff"], "gear": ["wind staff", "feathers"],
        "features": ["beak", "crest", "wings", "feathers", "talons"],
        "pose": "standing, staff raised in the wind"}
INFO = {}


def build():
    return rustmodel.build("aarakocra_aeromancer", INFO)  # dnd-models/src/models/aarakocra_aeromancer.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/aarakocra_aeromancer.py",
#  "items": [
#   {"id": "detail:aarakocra_aeromancer", "name": "Aarakocra Aeromancer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "hp": 13, "armor_class": 12, "challenge": 0.25, "stat_block": "Aarakocra (Monster Manual 2014)", "engraved": "HP 13 (Aarakocra)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["coast", "hills", "mountain"],
#     "features": ["beak", "crest", "feathers", "talons", "wings"],
#     "gear": ["feathers", "wind staff"],
#     "pose": ["standing, staff raised in the wind"],
#     "race": ["aarakocra"],
#     "role": ["aeromancer"],
#     "weapons": ["staff"]}}
#  ]}
# ///
