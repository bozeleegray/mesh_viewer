"""Venomous Snake (#1092), Tiny beast on a 25 mm base: a cobra risen from a snake charmer's basket. The charmer has run out of a
slipper and left the show to a mouse in a turban, which stands on the lid of the basket and plays the gourd pipe. The cobra is
spellbound. A second mouse has taken the slipper for its box seat.

- Cobra: hood spread and cupped, spectacles on its back, wide ringed eyes, forked tongue; keeled scales and belly plates. The tail
  hangs over the rim of the basket down to the ground, one coil lies inside.
- Basket: canes woven over and under, a twisted rim, two loops to carry it.
- Ground: paving, a rug with a border, a lattice and fringes, the charmer's water jug, the slipper with its curled toe, thrown coins.

The mice are shown well over life size next to the snake so that they print.

Statistics: name, size and hit points (HP 5) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0); the SRD 5.1 calls it Poisonous Snake and
gives 2. The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Venomous Snake", "diam": 25.0, "size": "S", "height": 21.8, "color": (150, 118, 70)}
TAGS = {"category": "monster", "race": "snake", "creature_type": "beast", "role": "vermin", "armor": "none",
        "weapons": ["bite"], "gear": ["wicker basket", "gourd pipe", "turban", "slipper", "rug", "water jug", "coins"],
        "features": ["cobra hood", "forked tongue", "scales", "mouse"],
        "pose": "risen from a snake charmer's basket, spellbound by a mouse that plays the pipe"}
INFO = {}


def build():
    return rustmodel.build("venomous_snake", INFO)  # dnd-models/src/models/venomous_snake.rs


def measure_height(m):
    """Crown of the snake above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/venomous_snake.py",
#  "items": [
#   {"id": "detail:venomous_snake", "name": "Venomous Snake", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.8, "hp": 5, "armor_class": 12, "challenge": 0.125, "stat_block": "Venomous Snake (SRD 5.2)", "engraved": "HP 5",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "poison"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "ruins", "swamp", "urban"],
#     "features": ["cobra hood", "forked tongue", "mouse", "scales"],
#     "gear": ["coins", "gourd pipe", "rug", "slipper", "turban", "water jug", "wicker basket"],
#     "pose": ["risen from a snake charmer's basket, spellbound by a mouse that plays the pipe"],
#     "race": ["snake"],
#     "role": ["vermin"],
#     "weapons": ["bite"]}}
#  ]}
# ///
