"""Swarm of Piranhas (#1095), Medium, 25 mm base: a river that boils. A treasure hunter's dugout has gone down by the stern
and its owner with it; all that still shows is an arm, stripped to the bone, holding the stolen idol up out of the water.

- Fish: ten piranhas, each a deep, flat body with a blunt head, an underslung jaw, open mouth with triangular teeth, big
  eyes, gill cover, scales, and rayed fins. Two have bitten into the arm, one into the canoe, one leaps for the idol, one
  comes straight at the viewer, the others break the surface.
- Arm: ulna and radius, wrist, and finger bones closed round a squat gold idol with a stepped headdress.
- Canoe: the hollow prow of a dugout, standing up out of the water, with a keel, carved chevrons and bites out of its rim.
- Water: a churned surface with ripple rings, splash crowns where fish break through, and ropes of water behind the leapers.

The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Swarm of Piranhas", "diam": 25.0, "size": "M", "height": 26.0, "color": (120, 158, 160)}
TAGS = {"category": "monster", "race": "piranha", "creature_type": "beast", "role": "swarm",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["swarm", "fins", "teeth", "scales", "water", "splash", "skeletal arm", "idol", "canoe"],
        "pose": "boiling out of the water round a stripped arm that still holds up an idol"}
INFO = {}


def build():
    return rustmodel.build("swarm_of_piranhas", INFO)  # dnd-models/src/models/swarm_of_piranhas.rs


def measure_height(m):
    """Highest point above the base top."""
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_piranhas.py",
#  "items": [
#   {"id": "detail:swarm_of_piranhas", "name": "Swarm of Piranhas", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/swarm_of_piranhas.jpg", "hp": 28, "armor_class": 13, "challenge": 1.0, "stat_block": "Swarm of Piranhas (SRD 5.2)", "engraved": "HP 28",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["jungle", "swamp", "water"],
#     "features": ["canoe", "fins", "idol", "scales", "skeletal arm", "splash", "swarm", "teeth", "water"],
#     "pose": ["boiling out of the water round a stripped arm that still holds up an idol"],
#     "race": ["piranha"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bite"]}}
#  ]}
# ///
