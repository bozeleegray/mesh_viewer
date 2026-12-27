"""Master Confectioner, Medium, 25 mm base: the stout, floury master of the realm's great kitchen, and the one who
knows which cupboard the trouble came out of. He holds up a dripping ladle like a scepter and balances a tray of the
morning's sweets on his other hand.

Body on the human kit (`human.py`) under a flared smock. Built here with the confectionery kit (`candy.py`, #481):
a pleated toque, an apron with a pocket, a curled moustache, ladle, tray and sweets.

Base: piped frosting with a spilled sack of sugar cubes and sprinkles. Original design. Stand-in stat block: Commoner.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Master Confectioner", "diam": 25.0, "size": "M", "height": 28.0, "color": (214, 196, 176)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "confectioner",
        "weapons": [], "gear": ["ladle", "tray of sweets", "apron", "toque"], "armor": "none",
        "features": ["stout", "curled moustache", "tall pleated hat"], "pose": "raising a ladle, tray balanced on one hand"}
INFO = {}


def build():
    return rustmodel.build("candy_confectioner", INFO)  # dnd-models/src/models/candy_confectioner.rs


def measure_height(m):
    """Crown of the head above the base top (hat excluded)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_confectioner.py",
#  "items": [
#   {"id": "detail:candy_confectioner", "name": "Master Confectioner", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/candy_confectioner.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "urban"],
#     "features": ["curled moustache", "stout", "tall pleated hat"],
#     "gear": ["apron", "ladle", "toque", "tray of sweets"],
#     "pose": ["raising a ladle, tray balanced on one hand"],
#     "race": ["human"],
#     "role": ["confectioner"],
#     "theme": ["candy"]}}
#  ]}
# ///
