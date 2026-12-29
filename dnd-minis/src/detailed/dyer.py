"""Dyer (#1749), human, Medium NPC, 25 mm base: thigh-deep in the vat she treads the cloth and hauls it out hand over hand. In the
smaller pit the workshop cat has just found out that dye is wet.

- Pose: the right leg bears her, the left knee comes up out of the dye; both hands grip the gathered wet cloth, which spreads
  in heavy folds down into the vat. She leans back against its weight.
- Clothes: tunic knotted up at the left hip, sash, headcloth, hoops in the ears. Both forearms are stained up to a tide line
  below the elbow; on resin a thumbprint of dye on the cheek.
- Gear: wet cloth, stirring pole.
- Base: paving; two round pits with raised rims, the cat hanging over the edge of the smaller one; a drying line with four
  hanks of yarn, the pole leaning on it; her sandals, two bowls of pigment, folded cloths.

Townsfolk NPC of the Dye Pits (`village:desert_dye_pits`); the SRD has no dyer, so the base carries the Commoner stand-in
(HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Dyer", "diam": 25.0, "size": "M", "height": 20.8, "color": (66, 92, 158)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "dyer", "armor": "none",
        "weapons": [], "gear": ["wet cloth", "stirring pole", "dye pits", "drying line", "yarn hanks", "pigment bowls", "sandals"],
        "features": ["stained forearms", "knotted-up tunic", "headcloth", "hoop earrings", "soaked cat"],
        "pose": "thigh-deep in the vat, hauling out a wet cloth with both hands"}
INFO = {}


def build():
    return rustmodel.build("dyer", INFO)  # dnd-models/src/models/dyer.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dyer.py",
#  "items": [
#   {"id": "detail:dyer", "name": "Dyer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.8, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["headcloth", "hoop earrings", "knotted-up tunic", "soaked cat", "stained forearms"],
#     "gear": ["drying line", "dye pits", "pigment bowls", "sandals", "stirring pole", "wet cloth", "yarn hanks"],
#     "pose": ["thigh-deep in the vat, hauling out a wet cloth with both hands"],
#     "race": ["human"],
#     "role": ["dyer"]}}
#  ]}
# ///
