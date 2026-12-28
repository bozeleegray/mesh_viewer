"""Gibbering Mouther, Medium, 25 mm base: rearing over a friar sunk to the ribs in the floor, licking his tonsure.

Detail pass, sculpted from scratch:
- Body: a wave of slumped flesh that leans over its prey, hanging in rolls with creases between them, veined, warted and pored.
- Great mouth: a wide, wet gape near the top with human teeth above and below, a second row of fangs behind them, and a long
  grooved tongue that lolls out and laps right across the friar's bald crown.
- Other mouths: grinning, screaming, pursed and drooling, each with puckered lips, gums and teeth of its own.
- Eyes: big and small, lidded, the pupils drilled; those in front stare at the friar, the rest wherever they like.
- Pseudopods: one rears up at the friar's ear and babbles into it, one gnaws his prayer book, one drags behind.
- The friar: both hands clamped over his ears, elbows out, eyes screwed shut, howling; habit, cowl, cross on a cord.
- At the back an arm reaches out of a mouth, fingers spread: the brother who went first.

Base: flagstones that the mouther's presence has turned to dough. At the rim they still lie square; toward it they stretch,
swirl and ripple, and blisters rise in them. A candlestick is going under.

Engraved HP 67 (SRD 5.1 Gibbering Mouther).

Conventions: millimetres, z = 0 at the base top, the great mouth faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gibbering Mouther", "diam": 25.0, "size": "M", "height": 20.0, "color": (170, 122, 116)}
TAGS = {"category": "monster", "race": "gibbering mouther", "creature_type": "aberration", "role": "horror",
        "weapons": ["bites", "blinding spittle"], "gear": ["prayer book", "candlestick", "holy symbol"], "armor": "none",
        "features": ["mouths", "eyes", "teeth", "long tongue", "pseudopods", "doughy ground", "friar victim", "swallowed arm"],
        "pose": "rearing over a friar sunk in the floor, licking his bald crown"}
INFO = {}


def build():
    return rustmodel.build("gibbering_mouther", INFO)  # dnd-models/src/models/gibbering_mouther.rs


def measure_height(m):
    """Top of the mass above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gibbering_mouther.py",
#  "items": [
#   {"id": "detail:gibbering_mouther", "name": "Gibbering Mouther", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/gibbering_mouther.jpg", "hp": 67, "armor_class": 9, "challenge": 2.0, "stat_block": "Gibbering Mouther (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "laboratory", "sewer", "underdark"],
#     "features": ["doughy ground", "eyes", "friar victim", "long tongue", "mouths", "pseudopods", "swallowed arm", "teeth"],
#     "gear": ["candlestick", "holy symbol", "prayer book"],
#     "pose": ["rearing over a friar sunk in the floor, licking his bald crown"],
#     "race": ["gibbering mouther"],
#     "role": ["horror"],
#     "weapons": ["bites", "blinding spittle"]}}
#  ]}
# ///
