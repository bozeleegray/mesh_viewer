"""Wrestler (#1846), Medium NPC, 25 mm base: a steppe champion dancing the eagle dance after his win.

He balances on the right leg with the left knee hauled up, banking like a bird: right wing high, left wing low, fingers
spread as pinions. The prize scarf hangs across his back from forearm to forearm; the prize ram, lying beside him,
has the loose end in its mouth and is eating it.

Wrestler: an elliptical torso profile in a leaning frame (`Torso`), once for the bare chest and belly and once, grown and
cut open in front, for the wrestling jacket, which is only back and sleeves, tied over the belly with a cord. The scarf is
one `Ribbon` (a flat strip along a spline whose width direction turns with it).

Base: trampled grass, the corner post of the ring with its rope let down.

Townsfolk NPC; the SRD has no wrestler, so the base carries the Tribal Warrior stand-in (HP 11).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Wrestler", "diam": 25.0, "size": "M", "height": 29.6, "color": (150, 108, 84)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "wrestler", "armor": "none",
        "weapons": ["unarmed"], "gear": ["prize belt", "prize scarf", "ring rope"],
        "features": ["pointed hat", "open wrestling jacket", "tall boots", "moustache", "prize ram", "grass"],
        "pose": "eagle dance on one leg, arms spread like wings, the prize ram eating his scarf"}
INFO = {}


def build():
    return rustmodel.build("wrestler", INFO)  # dnd-models/src/models/wrestler.rs


def measure_height(m):
    """Top of the hat's knot above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wrestler.py",
#  "items": [
#   {"id": "detail:wrestler", "name": "Wrestler", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.6, "preview": "dnd-minis/previews/detail/wrestler.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Tribal Warrior (SRD 5.1)", "engraved": "HP 11 (Tribal Warrior)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["grassland"],
#     "features": ["grass", "moustache", "open wrestling jacket", "pointed hat", "prize ram", "tall boots"],
#     "gear": ["prize belt", "prize scarf", "ring rope"],
#     "pose": ["eagle dance on one leg, arms spread like wings, the prize ram eating his scarf"],
#     "race": ["human"],
#     "role": ["wrestler"],
#     "weapons": ["unarmed"]}}
#  ]}
# ///
