"""Xorn, Medium, 25 mm base: up through the floor of a treasury, emptying the strongbox into its mouth.

Detail pass, sculpted from scratch. Everything on it comes in threes, 120 degrees apart: arms, eyes, legs, lips.
- Body: a leaning barrel of living rock, its hide broken into tilted facets, with crystals grown out of the shoulders,
  elbows and knees.
- Mouth: on top, gaping between three pointed lips, two rings of fangs, coins heaped in the gullet.
- Right arm: tips a strongbox over the mouth; the coins pour down in a stream.
- Left arm: holds up a kobold thief by the tail, who will not let go of the gem.
- Rear arm: brings a crown, for afterwards.
- Eyes: lidded; the front one looks at the kobold.
- Legs: two stand on the floor. The third is still coming up through it: a xorn glides through stone without breaking it, so
  the flagstones are whole and ripple round it like water.

Base: flagstones, a heap of coins with a goblet and a sword stuck in it, the kobold's sack, a jar.

Engraved HP 73 (SRD 5.1 Xorn).

Conventions: millimetres, z = 0 at the base top, the xorn's front eye faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Xorn", "diam": 25.0, "size": "M", "height": 20.0, "color": (132, 118, 104)}
TAGS = {"category": "monster", "race": "xorn", "creature_type": "elemental", "role": "brute",
        "weapons": ["claws", "bite"], "gear": ["strongbox", "coins", "crown", "gem", "sword", "goblet", "sack"], "armor": "none",
        "features": ["three arms", "three eyes", "three legs", "crown mouth", "stony hide", "crystals", "kobold thief", "emerging from stone"],
        "pose": "pouring a strongbox of coins into its mouth, a kobold thief held up by the tail"}
INFO = {}


def build():
    return rustmodel.build("xorn", INFO)  # dnd-models/src/models/xorn.rs


def measure_height(m):
    """Top of the lips (arms and what they hold excluded) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/xorn.py",
#  "items": [
#   {"id": "detail:xorn", "name": "Xorn", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/xorn.jpg", "hp": 73, "armor_class": 19, "challenge": 5.0, "stat_block": "Xorn (SRD 5.1)", "engraved": "HP 73",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["underdark"],
#     "features": ["crown mouth", "crystals", "emerging from stone", "kobold thief", "stony hide", "three arms", "three eyes", "three legs"],
#     "gear": ["coins", "crown", "gem", "goblet", "sack", "strongbox", "sword"],
#     "pose": ["pouring a strongbox of coins into its mouth, a kobold thief held up by the tail"],
#     "race": ["xorn"],
#     "resistance": ["piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
