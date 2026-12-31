"""Gingerbread Guard, Medium, 25 mm base: a foot soldier of the candy realm, baked, iced and sent straight to the
wall. It strides forward behind a round peppermint shield with a sharpened candy-cane bill in its fist, half a walnut
shell for a helmet, and a bite already missing from its side. Two pretzel arrows stand in the cracked shield, an icing
mustache over a mouth like a ruler, a roll of fruit leather on the bandolier.

Built from the confectionery kit (`candy.py`, #481): a flat biscuit with rounded edges and a crumb texture, its legs
bent out of the sheet into a stride, piped icing round the outline, icing cuffs, gumdrop buttons, the print of the
cooling rack on the back.

Base: piped frosting with sprinkles, gumdrops, crumbs and a spent arrow. Original design. Stand-in stat block: Guard.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gingerbread Guard", "diam": 25.0, "size": "M", "height": 28.0, "color": (168, 112, 66)}
TAGS = {"category": "monster", "race": "gingerbread folk", "creature_type": "construct", "role": "guard",
        "weapons": ["candy-cane bill"], "gear": ["peppermint shield", "walnut helmet", "bandolier", "blanket roll", "pretzel arrows"],
        "armor": "none",
        "features": ["biscuit body", "piped icing", "gumdrop buttons", "bite mark", "icing mustache"],
        "pose": "striding behind its shield"}
TOP = 25.4


def build():
    return rustmodel.build("candy_gingerbread_guard")  # dnd-models/src/models/candy_gingerbread_guard.rs


def measure_height(m):
    """Top of the biscuit head above the base top (helmet excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gingerbread_guard.py",
#  "items": [
#   {"id": "detail:candy_gingerbread_guard", "name": "Gingerbread Guard", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "urban"],
#     "features": ["biscuit body", "bite mark", "gumdrop buttons", "icing mustache", "piped icing"],
#     "gear": ["bandolier", "blanket roll", "peppermint shield", "pretzel arrows", "walnut helmet"],
#     "pose": ["striding behind its shield"],
#     "race": ["gingerbread folk"],
#     "role": ["guard"],
#     "theme": ["candy"],
#     "weapons": ["candy-cane bill"]}}
#  ]}
# ///
