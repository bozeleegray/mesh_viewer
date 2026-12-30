"""Empyrean Iota (#1054), Medium, 25 mm base: a god's thought comes to earth.

An eye in a ring of glyphs, with rays and two small wings, has risen from the incense on an altar and unrolls its message, word for word,
over the only one present: the temple cat, asleep.

Twelve glyphs of no real script stand on the ring; the smoke of the bowl carries the eye. Altar with two steps, two columns and a cloth
with a fringe. Base: tiles.

Size, hit points 22, armor class 13 and challenge 1 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD 5.1
or 5.2. Its flavor text describes iotas as floating glyphs or icons of divinity that carry messages for a god.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Empyrean Iota", "diam": 25.0, "size": "M", "height": 29.0, "color": (226, 206, 140)}
TAGS = {"category": "monster",
        "race": "empyrean",
        "creature_type": "celestial",
        "role": "messenger",
        "weapons": ["none"],
        "gear": ["scroll", "incense bowl", "altar"],
        "armor": "none",
        "features": ["floating eye", "glyphs", "wings", "rays", "cat"],
        "pose": "hovering over an altar on a plume of smoke, unrolling a message"}
INFO = {}


def build():
    return rustmodel.build("empyrean_iota", INFO)  # dnd-models/src/models/empyrean_iota.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/empyrean_iota.py",
#  "items": [
#   {"id": "detail:empyrean_iota", "name": "Empyrean Iota", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "hp": 22, "armor_class": 13, "challenge": 1.0, "stat_block": "Empyrean Iota (Monster Manual 2024)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["necrotic", "radiant"],
#     "environment": ["astral-plane", "temple"],
#     "features": ["cat", "floating eye", "glyphs", "rays", "wings"],
#     "gear": ["altar", "incense bowl", "scroll"],
#     "pose": ["hovering over an altar on a plume of smoke, unrolling a message"],
#     "race": ["empyrean"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["messenger"]}}
#  ]}
# ///
