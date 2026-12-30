"""Hobgoblin Captain (#1060), Medium, 25 mm base: the battle, an hour before it starts.

- Pose: bent over a tree stump that serves as the table, the point of the greatsword on the map, the left fist under
  the chin.
- Map: a river, a toy tower, pebbles for the enemy, acorns for the legion. A mouse is making off with an acorn: the
  cavalry.
- Armor: cuirass with gorget, lamed pauldrons and skirt, vambraces, padded knees, boots; bareheaded, a topknot, a ring
  in the left ear, a scar across the brow.
- Back: longbow and quiver, crossed.
- Base: soil, stones, grass; the stump has put out a new shoot.

SRD 5.2 stat block: Hobgoblin Captain, HP 58. The height is the intended one: the figure has not been built yet.
Conventions: millimeters, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Hobgoblin Captain", "diam": 25.0, "size": "M", "height": 29.5, "color": (168, 92, 62)}
TAGS = {"category": "monster", "race": "hobgoblin", "creature_type": "fey", "role": "captain",
        "weapons": ["greatsword", "longbow"], "gear": ["quiver", "map", "tree stump", "belt"], "armor": "plate",
        "features": ["pointed ears", "tusks", "topknot", "flat nose", "scar", "model tower", "acorn soldiers", "mouse"],
        "pose": "studying a map on a stump, greatsword as pointer, chin on fist"}
INFO = {}


def build():
    return rustmodel.build("hobgoblin_captain", INFO)  # dnd-models/src/models/hobgoblin_captain.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hobgoblin_captain.py",
#  "items": [
#   {"id": "detail:hobgoblin_captain", "name": "Hobgoblin Captain", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.5, "hp": 58, "armor_class": 17, "challenge": 3.0, "stat_block": "Hobgoblin Captain (SRD 5.2)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["fey"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["caves", "desert", "forest", "grassland", "hills", "mountain", "underdark"],
#     "features": ["acorn soldiers", "flat nose", "model tower", "mouse", "pointed ears", "scar", "topknot", "tusks"],
#     "gear": ["belt", "map", "quiver", "tree stump"],
#     "pose": ["studying a map on a stump, greatsword as pointer, chin on fist"],
#     "race": ["hobgoblin"],
#     "role": ["captain"],
#     "weapons": ["greatsword", "longbow"]}}
#  ]}
# ///
