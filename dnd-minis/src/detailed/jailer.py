"""Jailer (#1690), Medium NPC, 25 mm base: a thickset half-orc on the night round, robbed while he looks for the right key.

Lantern up beside his head, he squints down at the key ring in his other fist, one key pushed up for a closer look. Behind him a
starved prisoner kneels at the cell door, face pressed between the bars, one arm through them and round the spare key on his belt.

Clothes: `Body` is one distance function of elliptical rows: a leather jerkin over a mail shirt, whose rings are relief on the
skirt, the open neck and the sleeves (`MailCone`). `key` is used for every key. Base: cell flagstones, a barred door hung on a
broken stone jamb, a bowl of gruel and a rat.

Townsfolk NPC; the SRD has no jailer, so the base carries the Guard stand-in (HP 11).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Jailer", "diam": 25.0, "size": "M", "height": 22.0, "color": (118, 112, 124)}
TAGS = {"category": "npc", "race": "half-orc", "creature_type": "humanoid", "role": "jailer",
        "weapons": ["club"], "gear": ["key ring", "lantern", "cudgel", "spare key"], "armor": "mail",
        "features": ["tusks", "torn ear", "sideburns", "topknot", "leather jerkin", "cell door", "prisoner", "shackle", "rat", "bowl"],
        "pose": "lantern raised, choosing a key, while a prisoner takes the spare one off his belt"}
INFO = {}


def build():
    return rustmodel.build("jailer", INFO)  # dnd-models/src/models/jailer.rs


def measure_height(m):
    """Crown of the shaved head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jailer.py",
#  "items": [
#   {"id": "detail:jailer", "name": "Jailer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/jailer.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["bowl", "cell door", "leather jerkin", "prisoner", "rat", "shackle", "sideburns", "topknot", "torn ear", "tusks"],
#     "gear": ["cudgel", "key ring", "lantern", "spare key"],
#     "pose": ["lantern raised, choosing a key, while a prisoner takes the spare one off his belt"],
#     "race": ["half-orc"],
#     "role": ["jailer"],
#     "weapons": ["club"]}}
#  ]}
# ///
