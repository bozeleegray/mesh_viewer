"""Spy (#2192), Medium, 25 mm base: a hooded agent standing at ease, a dagger held low in the right hand and a hand
crossbow held level in the left.

The model is Rust: dnd-models/src/models/spy.rs. Its hood and cloth mask are the bandits' (kits::bandit); a long cloak,
open at the front, hangs to the calves over a dark jerkin and belt.

Conventions: millimetres, Z up, the spy faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Spy", "diam": 25.0, "size": "M", "height": 31.0, "color": (92, 98, 110)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "spy",
        "weapons": ["dagger", "hand crossbow"], "gear": ["cloak", "belt"], "armor": "leather",
        "features": ["hood", "mask"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("spy", INFO)  # dnd-models/src/models/spy.rs


def measure_height(m):
    """Crown of the skull above the base top (the hood's peak rises a little above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spy.py",
#  "items": [
#   {"id": "detail:spy", "name": "Spy", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 27, "armor_class": 12, "challenge": 1.0, "stat_block": "Spy (SRD 5.1)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["hood", "mask"],
#     "gear": ["belt", "cloak"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["spy"],
#     "weapons": ["dagger", "hand crossbow"]}}
#  ]}
# ///
