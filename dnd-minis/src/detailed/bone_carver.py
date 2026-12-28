"""Bone Carver (#1788), Medium NPC, 25 mm base: an old man sits on a whale vertebra and drills the eye of a whale no bigger
than a thumb. The bearing of the drill is between his teeth; a lemming has moved into the shavings.

- Pose: seated, bent over a board on his knees. The mouthpiece of the drill is clenched in his teeth, as with the bow drills of
  the Inuit, so that the right hand can draw the bow while the left one holds the carving. The ring and the little finger of
  the left hand are stumps.
- Clothes: parka with a fur-trimmed hood, stitched band across the back, belt with a sheathed knife, fur boots. Thin forked
  beard, one eye nearly shut.
- Base: snow; the vertebra; a jawbone set upright with animals scratched into it; a slab with the finished bear, seal and
  whale; a leather roll with three files; curls of bone with the lemming.

Townsfolk NPC of the Whalebone Hut (`village:arctic_bone_hut`); the SRD has no bone carver, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Bone Carver", "diam": 25.0, "size": "M", "height": 19.5, "color": (176, 160, 134)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "bone carver", "armor": "none",
        "weapons": [], "gear": ["bow drill", "whale carving", "files", "sheathed knife", "parka", "fur boots"],
        "features": ["mouthpiece in the teeth", "two missing fingers", "squint", "fur hood", "whale vertebra", "upright jawbone",
                     "row of small carvings", "lemming"],
        "pose": "seated on a whale vertebra and drilling a small carving on a board across the knees"}
INFO = {}


def build():
    return rustmodel.build("bone_carver", INFO)  # dnd-models/src/models/bone_carver.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bone_carver.py",
#  "items": [
#   {"id": "detail:bone_carver", "name": "Bone Carver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["arctic"],
#     "features": ["fur hood", "lemming", "mouthpiece in the teeth", "row of small carvings", "squint", "two missing fingers", "upright jawbone", "whale vertebra"],
#     "gear": ["bow drill", "files", "fur boots", "parka", "sheathed knife", "whale carving"],
#     "pose": ["seated on a whale vertebra and drilling a small carving on a board across the knees"],
#     "race": ["human"],
#     "role": ["bone carver"]}}
#  ]}
# ///
