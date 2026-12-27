"""Gingerbread Scout, Medium, 25 mm base: an archer of the candy realm's gingerbread folk, leaning into the draw of a
licorice bow with a pretzel-stick arrow on the string. A rolled waffle cone on its back holds the spare arrows, a
strip of fruit leather is tied round its head, and one candy eye has been lost and iced over with a cross.

Built from the confectionery kit (`candy.py`, #481) and the biscuit parts of the Gingerbread Guard.

Base: piped frosting with sprinkles and a peppermint. Original design. Stand-in stat block: Scout.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side; it shoots toward its left front.
"""
from detailkit import rustmodel

META = {"name": "Gingerbread Scout", "diam": 25.0, "size": "M", "height": 26.0, "color": (176, 118, 70)}
TAGS = {"category": "monster", "race": "gingerbread folk", "creature_type": "construct", "role": "archer",
        "weapons": ["licorice bow"], "gear": ["waffle-cone quiver", "pretzel arrows", "headband"], "armor": "none",
        "features": ["biscuit body", "piped icing", "gumdrop buttons", "missing eye"], "pose": "drawing its bow"}
TOP = 25.4


def build():
    return rustmodel.build("candy_gingerbread_scout")  # dnd-models/src/models/candy_gingerbread_scout.rs


def measure_height(m):
    """Top of the biscuit head above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gingerbread_scout.py",
#  "items": [
#   {"id": "detail:candy_gingerbread_scout", "name": "Gingerbread Scout", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/candy_gingerbread_scout.jpg", "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "forest"],
#     "features": ["biscuit body", "gumdrop buttons", "missing eye", "piped icing"],
#     "gear": ["headband", "pretzel arrows", "waffle-cone quiver"],
#     "pose": ["drawing its bow"],
#     "race": ["gingerbread folk"],
#     "role": ["archer"],
#     "theme": ["candy"],
#     "weapons": ["licorice bow"]}}
#  ]}
# ///
