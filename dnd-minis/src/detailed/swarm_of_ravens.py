"""Swarm of Ravens (#1095), Medium, 25 mm base: a knight's grave on a battlefield. The comrades piled a cairn, drove the
greatsword into it and hung the great helm on the pommel. The ravens have found it: nine of them, true to scale.

- Marker: a cairn of field stones, the notched greatsword, the great helm with its cross-shaped breaths, a torn cloak tied
  to the crossguard and the heater shield leaning in front.
- Ravens: the leader croaks from the top of the helm; one picks at the eye slit, one flaps on the other end of the
  crossguard, one leaves with the lady's ribbon in its claws, one lands on the shield, one jumps off the stones, one climbs
  away from the cloak and one tears at its hem. The one in front has the knight's signet ring in its beak.
- Each raven comes from one parametric bird (`raven`): wedge tail, shaggy throat, heavy hooked beak, contour feathers in
  rows, and wings of single feathers: coverts, secondaries and spread primaries, each tilted over the next one.

FDM: fewer, thicker feathers, closed coverts, thicker beaks, legs and toes.
The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, the front is -Y, x > 0 is the left side of a figure facing -Y.
"""
from detailkit import rustmodel

META = {"name": "Swarm of Ravens", "diam": 25.0, "size": "M", "height": 34.9, "color": (128, 134, 156)}
TAGS = {"category": "monster", "race": "raven", "creature_type": "beast", "role": "swarm",
        "weapons": ["beak"], "gear": ["greatsword", "great helm", "shield", "cloak", "signet ring"], "armor": "none",
        "features": ["swarm", "wings", "feathers", "cairn", "grave marker"],
        "pose": "nine ravens mobbing a knight's grave, the leader croaking on top of the helm"}
INFO = {}


def build():
    return rustmodel.build("swarm_of_ravens", INFO)  # dnd-models/src/models/swarm_of_ravens.rs


def measure_height(m):
    """Highest wing tip above the base top."""
    return INFO["figure_height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_ravens.py",
#  "items": [
#   {"id": "detail:swarm_of_ravens", "name": "Swarm of Ravens", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.9, "preview": "dnd-minis/previews/detail/swarm_of_ravens.jpg", "hp": 11, "armor_class": 12, "challenge": 0.25, "stat_block": "Swarm of Ravens (SRD 5.2)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "hills", "ruins", "shadowfell", "swamp", "tomb", "urban"],
#     "features": ["cairn", "feathers", "grave marker", "swarm", "wings"],
#     "gear": ["cloak", "great helm", "greatsword", "shield", "signet ring"],
#     "pose": ["nine ravens mobbing a knight's grave, the leader croaking on top of the helm"],
#     "race": ["raven"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["beak"]}}
#  ]}
# ///
