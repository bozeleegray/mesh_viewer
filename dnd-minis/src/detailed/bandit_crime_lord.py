"""Bandit Crime Lord (#1046), Medium, 25 mm base: he does not get up for visitors.

He sits in a wing chair that has seen better houses, a flintlock leveled over the armrest, and strokes the cat asleep in his lap.
The scimitar leans against the chair, the second pistol is in his sash, the takings are in the chest beside him.

Slicked-back hair in a tail, a patch over the right eye with a scar under it, a waxed mustache and a pointed beard; coat with a fur
collar and turned-back cuffs, cravat, high boots. The chair has a buttoned back with three bows, wings, scrolled arms, claw feet, a
fringe and a patch. Base: floor boards, a carpet, stray coins.

Size, hit points 169, armor class 17 and challenge 11 from the Monster Manual (2024), as listed on aidedd.org and Roll20; no such
stat block in SRD 5.1 or 5.2. Two pistols and a scimitar are the gear in the stat block; the scene is an original design.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bandit Crime Lord", "diam": 25.0, "size": "M", "height": 23.5, "color": (96, 58, 54)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "crime lord",
        "weapons": ["pistols", "scimitar"],
        "gear": ["wing chair", "fur-collared coat", "eyepatch", "sash", "chest of coins", "carpet"],
        "armor": "leather",
        "features": ["cat", "pointed beard", "waxed mustache", "scar", "earring", "ponytail"],
        "pose": "seated in a wing chair, a pistol leveled over the armrest, stroking a cat"}
INFO = {}


def build():
    return rustmodel.build("bandit_crime_lord", INFO)  # dnd-models/src/models/bandit_crime_lord.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bandit_crime_lord.py",
#  "items": [
#   {"id": "detail:bandit_crime_lord", "name": "Bandit Crime Lord", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.5, "hp": 169, "armor_class": 17, "challenge": 11.0, "stat_block": "Bandit Crime Lord (Monster Manual 2024)", "engraved": "HP 169",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["urban"],
#     "features": ["cat", "earring", "pointed beard", "ponytail", "scar", "waxed mustache"],
#     "gear": ["carpet", "chest of coins", "eyepatch", "fur-collared coat", "sash", "wing chair"],
#     "pose": ["seated in a wing chair, a pistol leveled over the armrest, stroking a cat"],
#     "race": ["human"],
#     "role": ["crime lord"],
#     "weapons": ["pistols", "scimitar"]}}
#  ]}
# ///
