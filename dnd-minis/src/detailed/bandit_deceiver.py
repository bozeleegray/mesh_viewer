"""Bandit Deceiver (#1046), Medium, 25 mm base: a robber who works with flashes and phantoms.

A burst of light at the tip of the raised wand draws every eye, a smiling mask on a stick does the talking, and behind the back a
hand of smoke makes off with your purse.

Half mask and grin under a hood, a cape that flies out behind, a short robe with a sash, laced bracers, soft boots. Six daggers, as in
the stat block: five in the bandolier, the sixth pins a coin to the pavement. The flash is Blinding Flash, the hand is Mage Hand.

Size, hit points 130, armor class 16 and challenge 7 from the Monster Manual (2024), as listed on aidedd.org and Roll20; no such
stat block in SRD 5.1 or 5.2. Six daggers and a wand are the gear in the stat block; the scene is an original design.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bandit Deceiver", "diam": 25.0, "size": "M", "height": 29.0, "color": (84, 74, 112)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "trickster",
        "weapons": ["daggers", "wand"],
        "gear": ["mask on a stick", "half mask", "hood", "cape", "bandolier", "sash", "purse"],
        "armor": "none",
        "features": ["burst of light", "phantom hand", "smoke", "grin", "thin mustache"],
        "pose": "wand raised with a flash at its tip, a mask held up in the other hand"}
INFO = {}


def build():
    return rustmodel.build("bandit_deceiver", INFO)  # dnd-models/src/models/bandit_deceiver.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bandit_deceiver.py",
#  "items": [
#   {"id": "detail:bandit_deceiver", "name": "Bandit Deceiver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "hp": 130, "armor_class": 16, "challenge": 7.0, "stat_block": "Bandit Deceiver (Monster Manual 2024)", "engraved": "HP 130",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "poison", "radiant"],
#     "environment": ["urban"],
#     "features": ["burst of light", "grin", "phantom hand", "smoke", "thin mustache"],
#     "gear": ["bandolier", "cape", "half mask", "hood", "mask on a stick", "purse", "sash"],
#     "pose": ["wand raised with a flash at its tip, a mask held up in the other hand"],
#     "race": ["human"],
#     "role": ["trickster"],
#     "weapons": ["daggers", "wand"]}}
#  ]}
# ///
