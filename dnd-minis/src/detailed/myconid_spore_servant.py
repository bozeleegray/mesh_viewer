"""Myconid Spore Servant (#1068), Medium, 25 mm base: an explorer who died in the Underdark and was put back to work.

He still holds up his lantern, as he did in life. Toadstools glow in it now, and more of them have come up in every footprint
behind him.

A great gilled cap has pushed through the skull and sits on it like a hat, a toadstool looks out of the right eye socket; the left
hand has grown into a club with brackets on it. Torn jacket with a belt, a rope across the breast, a burst pack, boots. Base: cave
floor with stones and toadstools.

Size, hit points 37, armor class 13 and challenge 1 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in
SRD 5.1 or 5.2. The club is its Slam.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Myconid Spore Servant", "diam": 25.0, "size": "M", "height": 30.0, "color": (142, 122, 104)}
TAGS = {"category": "monster",
        "race": "myconid",
        "creature_type": "plant",
        "role": "brute",
        "weapons": ["unarmed"],
        "gear": ["lantern", "rope", "backpack", "boots"],
        "armor": "none",
        "features": ["mushroom cap", "mushrooms", "overgrown corpse", "club hand", "bracket fungus"],
        "pose": "shambling forward with a lantern held up"}
INFO = {}


def build():
    return rustmodel.build("myconid_spore_servant", INFO)  # dnd-models/src/models/myconid_spore_servant.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/myconid_spore_servant.py",
#  "items": [
#   {"id": "detail:myconid_spore_servant", "name": "Myconid Spore Servant", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "hp": 37, "armor_class": 13, "challenge": 1.0, "stat_block": "Myconid Spore Servant (Monster Manual 2024)", "engraved": "HP 37",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning", "poison"],
#     "environment": ["caves", "underdark"],
#     "features": ["bracket fungus", "club hand", "mushroom cap", "mushrooms", "overgrown corpse"],
#     "gear": ["backpack", "boots", "lantern", "rope"],
#     "immunity": ["poison"],
#     "pose": ["shambling forward with a lantern held up"],
#     "race": ["myconid"],
#     "role": ["brute"],
#     "theme": ["mushroom"],
#     "weapons": ["unarmed"]}}
#  ]}
# ///
