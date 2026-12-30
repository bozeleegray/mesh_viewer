"""Cultist Fanatic (#1052), Medium, 25 mm base: preaching to a cat.

A street preacher of the end of all things stands on a crate, thrusts the sign of the patron at the sky, an eye in a ring of
seven flames, and shouts. The congregation, one cat, has gone to sleep on the leaflets. The offering bowl holds one coin.
Laced leather jerkin over a robe, wild hair and beard, a wavy pact blade in the other hand.

Size, hit points 44, armor class 13 and challenge 2 from SRD 5.2 (CC-BY-4.0). Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cultist Fanatic", "diam": 25.0, "size": "M", "height": 32.9, "color": (112, 72, 60)}
TAGS = {"category": "monster",
        "race": "human",
        "creature_type": "humanoid",
        "role": "cult preacher",
        "weapons": ["pact blade"],
        "gear": ["sign on a staff", "robe", "offering bowl", "crate", "leaflets"],
        "armor": "leather",
        "features": ["open mouth", "wild hair", "beard", "cat", "wavy blade"],
        "pose": "standing on a crate, thrusting a sign at the sky and shouting"}
INFO = {}


def build():
    return rustmodel.build("cultist_fanatic", INFO)  # dnd-models/src/models/cultist_fanatic.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cultist_fanatic.py",
#  "items": [
#   {"id": "detail:cultist_fanatic", "name": "Cultist Fanatic", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 32.9, "hp": 44, "armor_class": 13, "challenge": 2.0, "stat_block": "Cultist Fanatic (SRD 5.2)", "engraved": "HP 44",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["necrotic", "slashing"],
#     "environment": ["desert", "forest", "hills", "jungle", "ruins", "sewer", "temple", "urban"],
#     "features": ["beard", "cat", "open mouth", "wavy blade", "wild hair"],
#     "gear": ["crate", "leaflets", "offering bowl", "robe", "sign on a staff"],
#     "pose": ["standing on a crate, thrusting a sign at the sky and shouting"],
#     "race": ["human"],
#     "role": ["cult preacher"],
#     "weapons": ["pact blade"]}}
#  ]}
# ///
