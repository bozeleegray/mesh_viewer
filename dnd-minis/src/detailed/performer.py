"""Performer (#1069), Medium, 25 mm base: a plate spins on the tip of the shortsword, the hat goes round, and the whole
audience, a cat, has fallen asleep.

- Pose: right arm raised, the sword upright, the head back to watch the plate; the left hand holds out the hat.
- Dress: tunic with a pointed hem and a bell on every point, puffed sleeves, belt, tights, soft shoes; hair in a bun.
- Base: cobbles, the cat asleep in a curl, three shards from the rehearsal.

Statistics: Performer from the Monster Manual (2024), as listed on aidedd.org (AC 13, HP 27, CR 1/2); no such stat
block in SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. The scene is an original
design. Conventions: millimeters, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Performer", "diam": 25.0, "size": "M", "height": 27.4, "color": (176, 72, 84)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "entertainer",
        "weapons": ["shortsword"],
        "gear": ["tunic with bells", "belt", "hat full of coins", "plate"],
        "armor": "none",
        "features": ["spinning plate", "hair bun", "puffed sleeves", "sleeping cat", "broken plates"],
        "pose": "shortsword raised with a plate spinning on its tip, a hat held out in the other hand"}
INFO = {}


def build():
    return rustmodel.build("performer", INFO)  # dnd-models/src/models/performer.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/performer.py",
#  "items": [
#   {"id": "detail:performer", "name": "Performer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.4, "hp": 27, "armor_class": 13, "challenge": 0.5, "stat_block": "Performer (Monster Manual 2024)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["broken plates", "hair bun", "puffed sleeves", "sleeping cat", "spinning plate"],
#     "gear": ["belt", "hat full of coins", "plate", "tunic with bells"],
#     "pose": ["shortsword raised with a plate spinning on its tip, a hat held out in the other hand"],
#     "race": ["human"],
#     "role": ["entertainer"],
#     "weapons": ["shortsword"]}}
#  ]}
# ///
