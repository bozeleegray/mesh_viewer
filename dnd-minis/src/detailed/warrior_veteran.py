"""Warrior Veteran (#1084), Medium, 25 mm base: forty campaigns, one eye, and lunch at noon whatever the battle is doing.

The soup is served in a helmet its owner no longer needs, and the arrows can come out after the meal.

Splint armor with strips on forearms, shins and skirt, two dents, three arrows still in it; an eyepatch, a scar, a gray plait;
a heavy crossbow on the back, a greatsword stuck in the ground, a small campfire.

Hit points 65, armor class 17 and challenge 3 from SRD 5.2. Greatsword, heavy crossbow and splint armor are the gear in the
stat block; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Warrior Veteran", "diam": 25.0, "size": "M", "height": 28.9, "color": (116, 112, 120)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "veteran",
        "weapons": ["greatsword", "heavy crossbow"],
        "gear": ["splint armor", "helmet used as a bowl", "eyepatch", "crossbow", "arrows"],
        "armor": "plate",
        "features": ["plait", "scar", "eyepatch", "campfire", "arrows in the armor"],
        "pose": "drinking soup from a helmet, the other hand on a standing greatsword"}
INFO = {}


def build():
    return rustmodel.build("warrior_veteran", INFO)  # dnd-models/src/models/warrior_veteran.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/warrior_veteran.py",
#  "items": [
#   {"id": "detail:warrior_veteran", "name": "Warrior Veteran", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.9, "hp": 65, "armor_class": 17, "challenge": 3.0, "stat_block": "Warrior Veteran (SRD 5.2)", "engraved": "HP 65",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["grassland", "hills", "urban"],
#     "features": ["arrows in the armor", "campfire", "eyepatch", "plait", "scar"],
#     "gear": ["arrows", "crossbow", "eyepatch", "helmet used as a bowl", "splint armor"],
#     "pose": ["drinking soup from a helmet, the other hand on a standing greatsword"],
#     "race": ["human"],
#     "role": ["veteran"],
#     "weapons": ["greatsword", "heavy crossbow"]}}
#  ]}
# ///
