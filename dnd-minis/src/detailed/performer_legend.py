"""Performer Legend (#1069), Medium, 25 mm base: she has sung before kings. Tonight she conducts three frogs with her
jeweled baton, and they have never been so good.

- Pose: on a low podium, the baton up in the right hand, the left asking the middle frog for a little more.
- Dress: gown with stars down to the floor, wide sleeves, a standing collar like a fan set with pearls, two strings of
  pearls; hair piled up in three storeys with a star on top.
- Base: boards, the podium, three frogs that sing, each on a book.

Statistics: Performer Legend from the Monster Manual (2024), as listed on aidedd.org (AC 20, HP 162, CR 10); no such
stat block in SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. The scene is an
original design. Conventions: millimeters, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Performer Legend", "diam": 25.0, "size": "M", "height": 29.2, "color": (158, 120, 48)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "entertainer",
        "weapons": ["bejeweled baton"],
        "gear": ["gown with stars", "standing collar", "pearls", "podium", "books"],
        "armor": "none",
        "features": ["choir of frogs", "piled-up hair", "star in the hair", "lowered eyes"],
        "pose": "on a podium, baton raised, the other hand asking for more"}
INFO = {}


def build():
    return rustmodel.build("performer_legend", INFO)  # dnd-models/src/models/performer_legend.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/performer_legend.py",
#  "items": [
#   {"id": "detail:performer_legend", "name": "Performer Legend", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.2, "hp": 162, "armor_class": 20, "challenge": 10.0, "stat_block": "Performer Legend (Monster Manual 2024)", "engraved": "HP 162",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "psychic"],
#     "environment": ["urban"],
#     "features": ["choir of frogs", "lowered eyes", "piled-up hair", "star in the hair"],
#     "gear": ["books", "gown with stars", "pearls", "podium", "standing collar"],
#     "pose": ["on a podium, baton raised, the other hand asking for more"],
#     "race": ["human"],
#     "role": ["entertainer"],
#     "weapons": ["bejeweled baton"]}}
#  ]}
# ///
