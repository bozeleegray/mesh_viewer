"""Gnoll Fang of Yeenoghu (#1058), Medium, 25 mm base: it hears the voice of its god in a skull; the voice is a mouse.

- Pose: weight on both feet, the head tilted toward a skull in the left hand; the flail hangs forgotten in the right.
- Skull: a mouse lives in it. It stands on the crown and tells the gnoll what it thinks of the noise.
- Flail: a thighbone, a chain and a skull set with spikes. Poison runs in threads from the jaw.
- Dress: the hide of a beast down the back with its paws tied on the breast, torc and fangs, a jawbone and knuckles on
  the belt.
- Base: soil with the omen bones, thrown inside a scratched circle, a second skull, a stone, grass.

Statistics: Gnoll Fang of Yeenoghu from the Monster Manual (2024), as listed on aidedd.org (AC 14, HP 71, CR 4); no such
stat block in SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. Conventions:
millimeters, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Gnoll Fang of Yeenoghu", "diam": 25.0, "size": "M", "height": 27.8, "color": (142, 112, 78)}
TAGS = {"category": "monster", "race": "gnoll", "creature_type": "fiend", "role": "omen seeker",
        "weapons": ["bone flail", "fangs"], "gear": ["hide cloak", "torc", "belt", "skull"], "armor": "hide",
        "features": ["hyena head", "fur", "spots", "mane", "tail", "claws", "digitigrade", "fang necklace", "poison drool", "talking skull", "mouse", "thrown bones"],
        "pose": "head tilted, listening to a skull held at its ear, flail lowered"}
INFO = {}


def build():
    return rustmodel.build("gnoll_fang_of_yeenoghu", INFO)  # dnd-models/src/models/gnoll_fang_of_yeenoghu.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnoll_fang_of_yeenoghu.py",
#  "items": [
#   {"id": "detail:gnoll_fang_of_yeenoghu", "name": "Gnoll Fang of Yeenoghu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.8, "hp": 71, "armor_class": 14, "challenge": 4.0, "stat_block": "Gnoll Fang of Yeenoghu (Monster Manual 2024)", "engraved": "HP 71",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "poison"],
#     "environment": ["abyss", "desert", "forest", "grassland", "hills", "jungle", "mountain", "urban"],
#     "features": ["claws", "digitigrade", "fang necklace", "fur", "hyena head", "mane", "mouse", "poison drool", "spots", "tail", "talking skull", "thrown bones"],
#     "gear": ["belt", "hide cloak", "skull", "torc"],
#     "pose": ["head tilted, listening to a skull held at its ear, flail lowered"],
#     "race": ["gnoll"],
#     "role": ["omen seeker"],
#     "weapons": ["bone flail", "fangs"]}}
#  ]}
# ///
