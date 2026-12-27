"""Grimlock, Medium, 25 mm base: a hunched, eyeless cave brute stalking over a stony Underdark floor,
its head cocked and its wide nostrils flared as it hunts by smell and sound, a heavy club studded with
bone spikes raised in the right hand and the left hand clawing forward. Its gray skin is ridged and
scarred, it wears a ragged loincloth and a cord of teeth round its neck, and its face is a blank brow
of smooth skin over where eyes should be, above a mouth of jagged teeth.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), muscular and
stooped, with long arms. Hands: long clawed fingers (`ghoul._hand`). Head: a heavy, eyeless brow
smoothed over the sockets, flared nostrils, small ears, a wide jaw with jagged teeth. Skin: ridged,
scarred noise with scar seams. Club: a gnarled wooden club with bone spikes. Gear: a ragged loincloth and
a cord of teeth.

Base (rocky): a cave floor with stalagmite stumps, scattered bones and a gnawed skull.

Engraved HP 11 (SRD 5.1 Grimlock).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Grimlock", "diam": 25.0, "size": "M", "height": 20.0, "color": (126, 124, 120)}
TAGS = {"category": "monster", "race": "grimlock", "creature_type": "humanoid", "role": "brute",
        "weapons": ["spiked bone club"], "gear": ["loincloth", "tooth necklace"], "armor": "none",
        "features": ["eyeless", "flared nostrils", "jagged teeth", "gray skin", "claws"], "pose": "hunched stalk, club raised"}
INFO = {}


def build():
    return rustmodel.build("grimlock", INFO)  # dnd-models/src/models/grimlock.rs


def measure_height(m):
    """Top of the head above the base top (club excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grimlock.py",
#  "items": [
#   {"id": "detail:grimlock", "name": "Grimlock", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/grimlock.jpg", "hp": 11, "armor_class": 11, "challenge": 0.25, "stat_block": "Grimlock (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["caves", "plane-of-earth", "ruins", "sewer", "shadowfell", "tomb", "underdark"],
#     "features": ["claws", "eyeless", "flared nostrils", "gray skin", "jagged teeth"],
#     "gear": ["loincloth", "tooth necklace"],
#     "pose": ["hunched stalk, club raised"],
#     "race": ["grimlock"],
#     "role": ["brute"],
#     "weapons": ["spiked bone club"]}}
#  ]}
# ///
