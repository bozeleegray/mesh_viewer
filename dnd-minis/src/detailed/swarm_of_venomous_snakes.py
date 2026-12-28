"""Swarm of Venomous Snakes (#1095), Medium, 25 mm base: somebody has cracked the big offering jar in a snake temple, and
it was not full of oil. Eleven snakes boil out of its mouth and its broken belly.

- Jar: a tall amphora leaning on its foot, with incised bands, a zigzag frieze, one handle and the stump of the other; the
  hole in its belly has a jagged edge, a visible wall thickness and cracks running from it.
- Out of the mouth: a hooded cobra swaying over everything, a viper striking to the right, two more pouring
  down the front and the back.
- Out of the hole: one drawn back in an S with its jaws open, one sliding down to the flagstones.
- Round the jar: one climbing its back, a rattlesnake coiled at the front, a second cobra reared behind, two on the floor.
- Skin: every snake is measured in the frame of its own spine: keeled scales, belly plates, and diamonds, bands or plain.
- Ground: flagstones, shards of the jar and spilled coins.

FDM: thicker jaws, fangs, coins and shards, larger scales, no tongues. The viper head is `giant_snake.head_ops`, scaled. The snakes are thicker than true scale, so that each one prints.
The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, the front is -Y, x > 0 is the left side of a figure facing -Y.
"""
from detailkit import rustmodel

META = {"name": "Swarm of Venomous Snakes", "diam": 25.0, "size": "M", "height": 27.8, "color": (122, 134, 84)}
TAGS = {"category": "monster", "race": "snake", "creature_type": "beast", "role": "swarm",
        "weapons": ["bite"], "gear": ["broken amphora", "coins"], "armor": "none",
        "features": ["swarm", "fangs", "forked tongue", "cobra hood", "rattle", "scales"],
        "pose": "eleven snakes boiling out of a cracked temple jar, a hooded cobra swaying on top"}
INFO = {}


def build():
    return rustmodel.build("swarm_of_venomous_snakes", INFO)  # dnd-models/src/models/swarm_of_venomous_snakes.rs


def measure_height(m):
    """Crown of the top cobra above the base top."""
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_venomous_snakes.py",
#  "items": [
#   {"id": "detail:swarm_of_venomous_snakes", "name": "Swarm of Venomous Snakes", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.8, "preview": "dnd-minis/previews/detail/swarm_of_venomous_snakes.jpg", "hp": 36, "armor_class": 14, "challenge": 2.0, "stat_block": "Swarm of Venomous Snakes (SRD 5.2)", "engraved": "HP 36",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "poison"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "ruins", "swamp", "temple", "tomb"],
#     "features": ["cobra hood", "fangs", "forked tongue", "rattle", "scales", "swarm"],
#     "gear": ["broken amphora", "coins"],
#     "pose": ["eleven snakes boiling out of a cracked temple jar, a hooded cobra swaying on top"],
#     "race": ["snake"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bite"]}}
#  ]}
# ///
