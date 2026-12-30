"""Vampire Familiar (#1083), Medium, 25 mm base: dinner is served.

The butler bows with the goblet on the tray, and behind the back waits a dagger that drips with shadow. The shadow on the floor
belongs to someone else: it has a cape, claws and the ears of a bat.

Hair parted with great care, hollow cheeks, a thin smile, two small marks on the neck, a tailcoat with a bow tie and a watch chain,
a covered dish next to the goblet.

Hit points 65, armor class 15 and challenge 3 from SRD 5.2. The Umbral Dagger is in the stat block, and Underdark and urban are its
habitats on aidedd.org; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Vampire Familiar", "diam": 25.0, "size": "M", "height": 28.6, "color": (58, 58, 70)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "servant",
        "weapons": ["dagger"],
        "gear": ["tailcoat", "bow tie", "tray", "goblet", "watch chain"],
        "armor": "none",
        "features": ["bite marks", "shadow of a vampire on the floor", "shadowy blade", "thin smile"],
        "pose": "bowing with a tray, a dagger hidden behind the back"}
INFO = {}


def build():
    return rustmodel.build("vampire_familiar", INFO)  # dnd-models/src/models/vampire_familiar.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vampire_familiar.py",
#  "items": [
#   {"id": "detail:vampire_familiar", "name": "Vampire Familiar", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.6, "hp": 65, "armor_class": 15, "challenge": 3.0, "stat_block": "Vampire Familiar (SRD 5.2)", "engraved": "HP 65",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["necrotic", "piercing"],
#     "environment": ["underdark", "urban"],
#     "features": ["bite marks", "shadow of a vampire on the floor", "shadowy blade", "thin smile"],
#     "gear": ["bow tie", "goblet", "tailcoat", "tray", "watch chain"],
#     "pose": ["bowing with a tray, a dagger hidden behind the back"],
#     "race": ["human"],
#     "resistance": ["necrotic"],
#     "role": ["servant"],
#     "weapons": ["dagger"]}}
#  ]}
# ///
