"""Ankheg, Large, 50 mm base: reared out of the king's road, spitting acid on a dwarf's shield.

Detail pass, sculpted from scratch:
- Pose: the body stands up out of a crater in the paving and hooks over at the neck; the forelegs are raised to strike,
  the other two pairs are braced on the road. The dwarf kneels under the jaws, shield up, axe drawn back.
- Shell: overlapping tergites with a lifted, scalloped rear edge, a keel, side ridges, warts and pits; a spine at each
  end; folded plates on the belly. Three crossbow bolts stuck in it have not slowed it down.
- Head: wedge-shaped, under a flared neck shield with ribs and a spiked rim; faceted compound eyes, sickle mandibles
  with inner teeth, two pairs of palps, beaded antennae swept back.
- Acid: a ropy jet that bursts on the shield, eats holes through its rim, and runs off into a bubbling pool.
- Base: cobbled road with verges, paving heaved up in slabs round the crater, a milestone, a broken cart wheel, grass.
In FDM the thin parts are thicker and the facets, mail, pits and wood grain are left out.

Engraved HP 39 (SRD 5.1 Ankheg).

Conventions: millimetres, Z up, x > 0 is its left side. The scene is built in the frame F, turned so that the ankheg
strikes toward -X, -Y (front left in the front view); z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Ankheg", "diam": 50.0, "size": "L", "height": 28.1, "color": (158, 142, 108)}
TAGS = {"category": "monster", "race": "ankheg", "creature_type": "monstrosity", "role": "burrower",
        "weapons": ["mandibles", "acid"], "gear": ["dwarf's shield", "battleaxe", "cart wheel", "milestone"], "armor": "none",
        "features": ["carapace", "mandibles", "antennae", "compound eyes", "burrowing", "six legs", "acid spray"],
        "pose": "reared out of a paved road, spitting acid on a kneeling dwarf's shield"}
INFO = {}


def build():
    return rustmodel.build("ankheg", INFO)  # dnd-models/src/models/ankheg.rs


def measure_height(m):
    """Top of the neck shield above the base top (antennae and bolts excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ankheg.py",
#  "items": [
#   {"id": "detail:ankheg", "name": "Ankheg", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.1, "hp": 39, "armor_class": 14, "challenge": 2.0, "stat_block": "Ankheg (SRD 5.1)", "engraved": "HP 39",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["acid", "slashing"],
#     "environment": ["desert", "forest", "grassland", "hills", "urban"],
#     "features": ["acid spray", "antennae", "burrowing", "carapace", "compound eyes", "mandibles", "six legs"],
#     "gear": ["battleaxe", "cart wheel", "dwarf's shield", "milestone"],
#     "pose": ["reared out of a paved road, spitting acid on a kneeling dwarf's shield"],
#     "race": ["ankheg"],
#     "role": ["burrower"],
#     "weapons": ["acid", "mandibles"]}}
#  ]}
# ///
