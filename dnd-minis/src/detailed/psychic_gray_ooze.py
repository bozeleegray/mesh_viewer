"""Psychic Gray Ooze, Medium, 25 mm base: the Gray Ooze's stone-gray slime sheet welling out of a split in the
cobbles, rearing a pseudopod whose tip has swollen into a knot of lobes, with rings of psionic force
rippling up the column. Its victims are the same: a corroded breastplate and a skull half dissolved in the slick.

Variant of the Gray Ooze sculpt (detailed/gray_ooze.py), with the psionic changes below:
- Pseudopod tip: a brain-like knot of two lobes and a groove, in place of the plain hooked bulb.
- Psionic rings: two flat rings clamped round the column, the ripples of a Psychic Crush.
- Slick, body, blisters, craters, breastplate, skull, sword and cobblestone base as the Gray Ooze.

Engraved HP 37 (2024 Monster Manual Psychic Gray Ooze, Medium, CR 1, Psychic Crush 3d8 psychic).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Psychic Gray Ooze", "diam": 25.0, "size": "M", "height": 12.0, "color": (128, 130, 132)}
TAGS = {"category": "monster", "race": "psychic gray ooze", "creature_type": "ooze", "role": "lurker",
        "weapons": ["pseudopod", "acid", "psychic crush"], "gear": ["corroded breastplate", "corroded sword", "skull"], "armor": "none",
        "features": ["amoeboid", "stone camouflage", "pseudopod", "blisters", "psionic rings", "brain-lobed tip"],
        "pose": "welling from a crack, pseudopod rearing with psionic rings"}
INFO = {}


def build():
    return rustmodel.build("psychic_gray_ooze", INFO)  # dnd-models/src/models/psychic_gray_ooze.rs


def measure_height(m):
    """Top of the mound above the base top (pseudopod excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/psychic_gray_ooze.py",
#  "items": [
#   {"id": "detail:psychic_gray_ooze", "name": "Psychic Gray Ooze", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/psychic_gray_ooze.jpg", "hp": 37, "armor_class": 9, "challenge": 1.0, "stat_block": "Psychic Gray Ooze (Monster Manual 2024)", "engraved": "HP 37",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid", "psychic"],
#     "environment": ["caves", "sewer", "underdark"],
#     "features": ["amoeboid", "blisters", "brain-lobed tip", "pseudopod", "psionic rings", "stone camouflage"],
#     "gear": ["corroded breastplate", "corroded sword", "skull"],
#     "pose": ["welling from a crack, pseudopod rearing with psionic rings"],
#     "race": ["psychic gray ooze"],
#     "resistance": ["acid", "cold", "fire", "psychic"],
#     "role": ["lurker"],
#     "weapons": ["acid", "pseudopod", "psychic crush"]}}
#  ]}
# ///
