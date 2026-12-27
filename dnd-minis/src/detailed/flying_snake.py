"""Flying Snake (#1092), Tiny beast on a 25 mm base: a winged snake that has robbed a courier.

It has wound itself up a crooked signpost and spreads its bat wings over it, hissing at whoever comes to take the scroll
case back out of the loops of its tail. The courier left a feathered hat and one letter behind; the inn is that way.

The snake is shown well over life size next to the signpost so that its scales and wing fingers print.

Engraved HP 5 (SRD 5.1 and 5.2 Flying Snake).

Conventions: millimetres, Z up, the snake faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Flying Snake", "diam": 25.0, "size": "S", "height": 34.1, "color": (96, 142, 74)}
TAGS = {"category": "monster", "race": "snake", "creature_type": "beast", "role": "thief", "armor": "none",
        "weapons": ["venomous bite"], "gear": ["scroll case", "feathered hat", "letter"],
        "features": ["bat wings", "scales", "forked tongue", "fangs", "coiled tail", "signpost"],
        "pose": "wound up a signpost, wings spread, hissing"}


def build():
    return rustmodel.build("flying_snake")  # dnd-models/src/models/flying_snake.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flying_snake.py",
#  "items": [
#   {"id": "detail:flying_snake", "name": "Flying Snake", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 34.1, "preview": "dnd-minis/previews/detail/flying_snake.jpg", "hp": 5, "armor_class": 14, "challenge": 0.125, "stat_block": "Flying Snake (SRD 5.1)", "engraved": "HP 5",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "poison"],
#     "environment": ["desert", "forest", "grassland", "jungle"],
#     "features": ["bat wings", "coiled tail", "fangs", "forked tongue", "scales", "signpost"],
#     "gear": ["feathered hat", "letter", "scroll case"],
#     "pose": ["wound up a signpost, wings spread, hissing"],
#     "race": ["snake"],
#     "role": ["thief"],
#     "weapons": ["venomous bite"]}}
#  ]}
# ///
