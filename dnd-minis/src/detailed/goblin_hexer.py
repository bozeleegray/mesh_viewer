"""Goblin Hexer (#1059), Small, 25 mm base: the archmage, as played by a goblin.

- Pose: on two books to be tall enough, the hex stick raised in the right hand, the fingers of the left spread as
  archmages do it.
- Head: a wide grin over a false beard that hangs from the ears on a string and has slipped off the chin; a pointed
  hat of twice the size with a bell, held up by the ears.
- Dress: a robe cut for someone else, in folds round the toes, with stars sewn on, a patch, and a cord that goes round
  twice.
- Hex stick: a crooked branch with a star nailed to it.
- Base: soil with the adventurer who laughed: a frog in a crested helmet, a pair of empty boots and a sword.

Statistics: Goblin Hexer from the Monster Manual (2024), as listed on aidedd.org (AC 13, HP 45, CR 3); no such stat
block in SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. Conventions: millimeters, Z
up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Goblin Hexer", "diam": 25.0, "size": "S", "height": 18.6, "color": (122, 138, 92)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "fey", "role": "spellcaster",
        "weapons": ["hex stick"], "gear": ["oversized robe", "pointed hat", "false beard", "books", "candle"], "armor": "none",
        "features": ["pointed ears", "hooked nose", "grin", "false beard", "star wand", "stacked books", "frog in a helmet", "empty boots"],
        "pose": "on two books, hex stick raised, the other hand gesturing"}
INFO = {}


def build():
    return rustmodel.build("goblin_hexer", INFO)  # dnd-models/src/models/goblin_hexer.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_hexer.py",
#  "items": [
#   {"id": "detail:goblin_hexer", "name": "Goblin Hexer", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.6, "hp": 45, "armor_class": 13, "challenge": 3.0, "stat_block": "Goblin Hexer (Monster Manual 2024)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["psychic"],
#     "environment": ["feywild", "forest", "grassland", "hills", "underdark"],
#     "features": ["empty boots", "false beard", "frog in a helmet", "grin", "hooked nose", "pointed ears", "stacked books", "star wand"],
#     "gear": ["books", "candle", "false beard", "oversized robe", "pointed hat"],
#     "pose": ["on two books, hex stick raised, the other hand gesturing"],
#     "race": ["goblin"],
#     "role": ["spellcaster"],
#     "weapons": ["hex stick"]}}
#  ]}
# ///
