"""Black Pudding, Large, 50 mm base: a black, corrosive tide of slime rearing off a dungeon floor like a
breaking wave, about to close over what is left of an adventurer, a skeleton half sunk in the slick that
still claws at the flagstones. A smaller pudding is budding off behind.

Detail pass: a body of its own, no longer the Green Ooze's cone (`ooze.build`) scaled up, which also made its
skull and sword nearly twice life size.
- Body: a wide, lobed slick heaped into a mound, from which a hollow crest rears and curls forward, its lip
  breaking into dripping fingers. Ropes of slime run down it, and strands hang from the lip to the mound.
- Pseudopods: one sweeps round the front low over the floor, one lashes up at the side.
- Blisters, burst craters, and a budding second pudding joined by a sagging neck.
- Victim, at the scale of a human figure: rib cage, skull thrown back, one arm raised and one clawing the floor;
  a round shield eaten through; a notched sword standing in the slick; a dented helmet on the stones.

Base (flagstone): the dungeon floor, with acid-eaten pits round the slick.

Engraved HP 85 (SRD 5.1 Black Pudding).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Black Pudding", "diam": 50.0, "size": "L", "height": 28.0, "color": (74, 71, 78)}
TAGS = {"category": "monster", "race": "black pudding", "creature_type": "ooze", "role": "lurker",
        "weapons": ["pseudopod", "acid"], "gear": ["dissolved helm", "shield", "sword", "bones"], "armor": "none",
        "features": ["corrosive slime", "pseudopods", "sunken bones", "budding blob"], "pose": "rearing like a breaking wave"}
INFO = {}


def build():
    return rustmodel.build("black_pudding", INFO)  # dnd-models/src/models/black_pudding.rs


def measure_height(m):
    """Top of the crest above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/black_pudding.py",
#  "items": [
#   {"id": "detail:black_pudding", "name": "Black Pudding", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/black_pudding.jpg", "hp": 85, "armor_class": 7, "challenge": 4.0, "stat_block": "Black Pudding (SRD 5.1)", "engraved": "HP 85",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid", "bludgeoning"],
#     "environment": ["caves", "ruins", "sewer", "underdark", "water"],
#     "features": ["budding blob", "corrosive slime", "pseudopods", "sunken bones"],
#     "gear": ["bones", "dissolved helm", "shield", "sword"],
#     "immunity": ["acid", "cold", "lightning", "slashing"],
#     "pose": ["rearing like a breaking wave"],
#     "race": ["black pudding"],
#     "role": ["lurker"],
#     "weapons": ["acid", "pseudopod"]}}
#  ]}
# ///
