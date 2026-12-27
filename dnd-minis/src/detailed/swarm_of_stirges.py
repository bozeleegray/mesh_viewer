"""Swarm of Stirges, Medium, 25 mm base: nine stirges that have found a wine cask in a cellar and drink it like a cow.

Four cling to the staves with their beaks through the wood. Two crowd the lid, and a third stands on their backs and
robs the fuller one. On the floor one drinks from the pool under the tap, and one lies drunk on its back, belly up,
beside an empty goblet.

Each has a shaggy thorax with a ruff, a banded and swollen abdomen, bulging eyes, ears, a beak, six gripping legs and
scalloped bat wings on three fingers. Base: cellar flagstones with a pool of wine.

Neither SRD has a Swarm of Stirges. Stand-in stat block: Swarm of Bats.

Conventions: millimetres, Z up, the swarm faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Swarm of Stirges", "diam": 25.0, "size": "M", "height": 21.4, "color": (150, 84, 88)}
TAGS = {"category": "monster", "race": "stirge", "creature_type": "beast", "role": "swarm", "weapons": ["proboscis"],
        "gear": ["wine cask", "goblet"], "armor": "none",
        "features": ["many bodies", "bat wings", "proboscis", "swollen abdomen", "six legs"],
        "pose": "swarming over a wine cask, drinking"}


def build():
    return rustmodel.build("swarm_of_stirges")  # dnd-models/src/models/swarm_of_stirges.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_stirges.py",
#  "items": [
#   {"id": "detail:swarm_of_stirges", "name": "Swarm of Stirges", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.4, "preview": "dnd-minis/previews/detail/swarm_of_stirges.jpg", "hp": 22, "armor_class": 12, "challenge": 0.25, "stat_block": "Swarm of Bats (SRD 5.1)", "engraved": "HP 22 (Swarm of Bats)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "swamp", "underdark", "urban"],
#     "features": ["bat wings", "many bodies", "proboscis", "six legs", "swollen abdomen"],
#     "gear": ["goblet", "wine cask"],
#     "pose": ["swarming over a wine cask, drinking"],
#     "race": ["stirge"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["proboscis"]}}
#  ]}
# ///
