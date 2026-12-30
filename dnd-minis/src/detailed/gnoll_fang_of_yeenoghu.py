"""Gnoll Fang of Yeenoghu (#1058), Medium, 25 mm base: the omen.

The fanatic has thrown the bones to learn the will of the demon lord. Two skulls and a curved rib have fallen so that they smile. The
gnoll has never seen anything so terrible: one claw is raised against it, the bone flail is already in the air.

Hyena's head bent over the omen, a tall mane with the smoke of the possession in it, a necklace of fangs, two skulls at the belt; a flail
of a thighbone, a chain of vertebrae and a skull full of spikes. Base: earth with a ring drawn in it, two candles.

Size, hit points 71, armor class 14 and challenge 4 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD 5.1
or 5.2. Bone Flail and Bite are the attacks of the stat block; the search for omens is in its description.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gnoll Fang of Yeenoghu", "diam": 25.0, "size": "M", "height": 28.4, "color": (140, 112, 84)}
TAGS = {"category": "monster",
        "race": "gnoll",
        "creature_type": "fiend",
        "role": "fanatic",
        "weapons": ["bone flail"],
        "gear": ["fang necklace", "skulls", "candles", "throwing bones"],
        "armor": "none",
        "features": ["mane", "fur", "digitigrade", "round ears", "tail", "loincloth", "smiling omen"],
        "pose": "recoiling from thrown bones, flail raised, one claw held up"}
INFO = {}


def build():
    return rustmodel.build("gnoll_fang_of_yeenoghu", INFO)  # dnd-models/src/models/gnoll_fang_of_yeenoghu.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnoll_fang_of_yeenoghu.py",
#  "items": [
#   {"id": "detail:gnoll_fang_of_yeenoghu", "name": "Gnoll Fang of Yeenoghu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.4, "hp": 71, "armor_class": 14, "challenge": 4.0, "stat_block": "Gnoll Fang of Yeenoghu (Monster Manual 2024)", "engraved": "HP 71",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "poison"],
#     "environment": ["desert", "forest", "grassland", "hills"],
#     "features": ["digitigrade", "fur", "loincloth", "mane", "round ears", "smiling omen", "tail"],
#     "gear": ["candles", "fang necklace", "skulls", "throwing bones"],
#     "pose": ["recoiling from thrown bones, flail raised, one claw held up"],
#     "race": ["gnoll"],
#     "role": ["fanatic"],
#     "weapons": ["bone flail"]}}
#  ]}
# ///
