"""Gingerbread Scout, Medium, 25 mm base: an archer of the candy realm's gingerbread folk, leaning into the draw of a
licorice bow, the tip of its tongue out, with a pretzel-stick arrow on the string. One candy eye is gone and iced over
with a cross. The sugar mouse that ate it is back: it sits right in front of the scout, the eye in its paws, and the
scout aims past it. There are tooth marks in its head too, and the left leg has been broken and iced together again. A
rolled waffle cone, belted on with a licorice lace and a candy ring, holds the spare arrows; a strip of fruit leather
is tied round its head.

Built from the confectionery kit (`candy.py`, #481) and the biscuit parts of the Gingerbread Guard.

Base: piped frosting with sprinkles, a peppermint, the sugar mouse and crumbs. Original design. Stand-in stat block: Scout.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side; it shoots toward its left front.
"""
from detailkit import rustmodel

META = {"name": "Gingerbread Scout", "diam": 25.0, "size": "M", "height": 26.0, "color": (176, 118, 70)}
TAGS = {"category": "monster", "race": "gingerbread folk", "creature_type": "construct", "role": "archer",
        "weapons": ["licorice bow"], "gear": ["waffle-cone quiver", "pretzel arrows", "headband", "licorice belt"], "armor": "none",
        "features": ["biscuit body", "piped icing", "gumdrop buttons", "missing eye", "tooth marks",
                     "mended leg", "sugar mouse"], "pose": "drawing its bow"}
TOP = 25.4


def build():
    return rustmodel.build("candy_gingerbread_scout")  # dnd-models/src/models/candy_gingerbread_scout.rs


def measure_height(m):
    """Top of the biscuit head above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gingerbread_scout.py",
#  "items": [
#   {"id": "detail:candy_gingerbread_scout", "name": "Gingerbread Scout", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "forest"],
#     "features": ["biscuit body", "gumdrop buttons", "mended leg", "missing eye", "piped icing", "sugar mouse", "tooth marks"],
#     "gear": ["headband", "licorice belt", "pretzel arrows", "waffle-cone quiver"],
#     "pose": ["drawing its bow"],
#     "race": ["gingerbread folk"],
#     "role": ["archer"],
#     "theme": ["candy"],
#     "weapons": ["licorice bow"]}}
#  ]}
# ///
