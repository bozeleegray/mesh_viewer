"""Gulthias Blight (#1048), Gargantuan, on the 50 mm Large base: the stake took root.

A vampire was put to rest here with a stake through the heart. The stake was green wood. It took root, and it is thirsty.
The skeleton, fangs and all, lies in a stone coffin, both hands on the stake; out of its split head grows the stem that
became the tree behind. Four roots carry the tree, two come over the sides of the coffin and drink. A trunk of three stems
wound round one another, a maw under two slanted eyes, thorns, a bare hooked crown. Seed pods hang from the boughs, and out
of one that has fallen a twig blight stretches its arms. The broken lid lies beside the coffin. It shares bark, branches and
maw with the Tree Blight (dnd-models/src/kits/blight.rs).

Size, hit points 264, armor class 20 and challenge 16 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gulthias Blight", "diam": 50.0, "size": "L", "height": 52.0, "color": (96, 78, 74)}
TAGS = {"category": "monster",
        "race": "blight",
        "creature_type": "plant",
        "role": "devourer",
        "weapons": ["roots", "thorns"],
        "gear": [],
        "armor": "none",
        "features": ["maw", "six roots", "thorns", "seed pods", "bare hooked crown", "vampire skeleton", "coffin", "twig blight"],
        "pose": "rooted in a vampire's coffin, one bough raised to strike"}
INFO = {}


def build():
    return rustmodel.build("gulthias_blight", INFO)  # dnd-models/src/models/gulthias_blight.rs


def measure_height(m):
    """Highest branch above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gulthias_blight.py",
#  "items": [
#   {"id": "detail:gulthias_blight", "name": "Gulthias Blight", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 52.0, "hp": 264, "armor_class": 20, "challenge": 16.0, "stat_block": "Gulthias Blight (Monster Manual 2024)", "engraved": "HP 264",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning", "necrotic", "piercing"],
#     "environment": ["forest"],
#     "features": ["bare hooked crown", "coffin", "maw", "seed pods", "six roots", "thorns", "twig blight", "vampire skeleton"],
#     "pose": ["rooted in a vampire's coffin, one bough raised to strike"],
#     "race": ["blight"],
#     "resistance": ["fire", "necrotic"],
#     "role": ["devourer"],
#     "weapons": ["roots", "thorns"]}}
#  ]}
# ///
