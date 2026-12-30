"""Hobgoblin Captain (#1060), Medium, 25 mm base: no plan survives contact.

The plan of the battle lies on a war drum, her blocks of troops in perfect lines. A mouse sits at the ford with a crumb of the rations,
where no troops were foreseen, and she has just ordered it to withdraw.

Hobgoblin with a tail of hair through a ring and a scar over the brow; half-plate with the sign of the legion, tassets, boots, a pouch and
rolled orders; a greatsword on its point, a longbow and a quiver on her back. Base: earth and stones.

Size, hit points 58, armor class 17 and challenge 3 from SRD 5.2 (CC-BY-4.0). Greatsword, Longbow and Half-Plate Armor are the gear of the
stat block.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hobgoblin Captain", "diam": 25.0, "size": "M", "height": 30.6, "color": (158, 104, 84)}
TAGS = {"category": "monster",
        "race": "hobgoblin",
        "creature_type": "fey",
        "role": "captain",
        "weapons": ["greatsword", "longbow"],
        "gear": ["war drum", "battle plan", "quiver", "pouch"],
        "armor": "plate",
        "features": ["tusks", "pointed ears", "scar", "ponytail", "mouse"],
        "pose": "leaning on a greatsword, pointing a finger at a mouse on the plan"}
INFO = {}


def build():
    return rustmodel.build("hobgoblin_captain", INFO)  # dnd-models/src/models/hobgoblin_captain.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hobgoblin_captain.py",
#  "items": [
#   {"id": "detail:hobgoblin_captain", "name": "Hobgoblin Captain", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.6, "hp": 58, "armor_class": 17, "challenge": 3.0, "stat_block": "Hobgoblin Captain (SRD 5.2)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["fey"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["desert", "forest", "grassland", "hills", "mountain", "underdark"],
#     "features": ["mouse", "pointed ears", "ponytail", "scar", "tusks"],
#     "gear": ["battle plan", "pouch", "quiver", "war drum"],
#     "pose": ["leaning on a greatsword, pointing a finger at a mouse on the plan"],
#     "race": ["hobgoblin"],
#     "role": ["captain"],
#     "weapons": ["greatsword", "longbow"]}}
#  ]}
# ///
