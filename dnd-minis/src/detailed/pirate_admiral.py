"""Pirate Admiral (#1070), Medium, 25 mm base: a boot on the bow chaser, scimitar and pistol out, and the hats of the
last three captains who disagreed in a neat pile.

- Pose: left boot on the barrel of the gun, the scimitar upright in the right hand, the pistol up in the left.
- Dress: long coat with braid and epaulets, neckcloth, sash with an order, boots over the calf, bicorne with a plume;
  patch over the right eye, a long plait.
- Parrot: on the left shoulder, in a bicorne of its own. It is the vice admiral.
- Base: deck planks, the gun on its carriage, round shot, the three hats.

Statistics: Pirate Admiral from the Monster Manual (2024), as listed on aidedd.org (AC 20, HP 182, CR 12); no such
stat block in SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. The scene is an
original design. Conventions: millimeters, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Pirate Admiral", "diam": 25.0, "size": "M", "height": 27.4, "color": (124, 40, 48)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "commander",
        "weapons": ["scimitar", "pistol"],
        "gear": ["bicorne", "long coat", "epaulets", "sash", "eye patch", "boots", "cannon"],
        "armor": "none",
        "features": ["parrot in a bicorne", "plait", "plume", "poisoned blade", "pile of hats", "round shot"],
        "pose": "a boot on a cannon, scimitar upright, pistol leveled"}
INFO = {}


def build():
    return rustmodel.build("pirate_admiral", INFO)  # dnd-models/src/models/pirate_admiral.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pirate_admiral.py",
#  "items": [
#   {"id": "detail:pirate_admiral", "name": "Pirate Admiral", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.4, "hp": 182, "armor_class": 20, "challenge": 12.0, "stat_block": "Pirate Admiral (Monster Manual 2024)", "engraved": "HP 182",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["coast", "urban", "water"],
#     "features": ["parrot in a bicorne", "pile of hats", "plait", "plume", "poisoned blade", "round shot"],
#     "gear": ["bicorne", "boots", "cannon", "epaulets", "eye patch", "long coat", "sash"],
#     "pose": ["a boot on a cannon, scimitar upright, pistol leveled"],
#     "race": ["human"],
#     "role": ["commander"],
#     "weapons": ["pistol", "scimitar"]}}
#  ]}
# ///
