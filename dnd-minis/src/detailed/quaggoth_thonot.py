"""Quaggoth Thonot (#1073), Medium, 25 mm base: the quiet one of the pack.

It sits with crossed legs on a slab that its mind has lifted onto two boulders, and pebbles climb round the seat on
a thread of thought to the raised hand. The skull in the other hand is there to listen. Shaggy fur, a third eye cut
into the brow, a cord of pebbles with a crystal. Base: cave floor with crystals and stalagmites.

Size, hit points 67, armor class 15 and challenge 3 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Quaggoth Thonot", "diam": 25.0, "size": "M", "height": 24.3, "color": (176, 176, 190)}
TAGS = {"category": "monster",
        "race": "quaggoth",
        "creature_type": "monstrosity",
        "role": "caster",
        "weapons": ["claws"],
        "gear": ["pebble necklace", "crystal", "skull"],
        "armor": "none",
        "features": ["shaggy fur", "fangs", "long claws", "third eye", "floating pebbles"],
        "pose": "seated cross-legged on stacked stones, one hand raised to a spiral of pebbles"}
INFO = {}


def build():
    return rustmodel.build("quaggoth_thonot", INFO)  # dnd-models/src/models/quaggoth_thonot.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/quaggoth_thonot.py",
#  "items": [
#   {"id": "detail:quaggoth_thonot", "name": "Quaggoth Thonot", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.3, "hp": 67, "armor_class": 15, "challenge": 3.0, "stat_block": "Quaggoth Thonot (Monster Manual 2024)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["psychic", "slashing"],
#     "environment": ["caves", "underdark"],
#     "features": ["fangs", "floating pebbles", "long claws", "shaggy fur", "third eye"],
#     "gear": ["crystal", "pebble necklace", "skull"],
#     "immunity": ["poison"],
#     "pose": ["seated cross-legged on stacked stones, one hand raised to a spiral of pebbles"],
#     "race": ["quaggoth"],
#     "role": ["caster"],
#     "weapons": ["claws"]}}
#  ]}
# ///
