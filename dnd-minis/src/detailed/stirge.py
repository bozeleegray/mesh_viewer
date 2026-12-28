"""Stirge, Small, 25 mm base: a blood-drinking cross of bat and mosquito, clamped to a dead stump with its wings up and
its proboscis sunk in a drained rat.

Detail pass:
- Pose: crouched on the stump on bent, gripping legs, feeding. It stood on stilts over a smooth boulder.
- Body (`Swept`): a shaggy thorax with a ruff, and an abdomen swollen with blood until its bands stand apart and the
  veins show.
- Head: faceted eyes, swept ears, palps, and a ringed proboscis that ends in a bare needle.
- Wings (`Sheet`): arms, thumb hooks and three fingers with billowed skin between them, folded, veined, hemmed and
  scalloped, running back to the flank.
- Base: a splintered stump with bark and roots, the rat with its ribs showing, a pool of blood, grass and stones.

`_membrane` is the earlier wing skin, still used by the Darkmantle.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Stirge", "diam": 25.0, "size": "S", "height": 20.1, "color": (150, 104, 96)}
TAGS = {"category": "monster", "race": "stirge", "creature_type": "beast", "role": "predator",
        "weapons": ["proboscis"], "gear": ["tree stump", "dead rat", "blood pool"], "armor": "none",
        "features": ["bat wings", "proboscis", "compound eyes", "swollen abdomen", "six legs"], "pose": "perched, feeding"}
INFO = {}


def build():
    return rustmodel.build("stirge", INFO)  # dnd-models/src/models/stirge.rs


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/stirge.py",
#  "items": [
#   {"id": "detail:stirge", "name": "Stirge", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.1, "hp": 2, "armor_class": 14, "challenge": 0.125, "stat_block": "Stirge (SRD 5.1)", "engraved": "HP 2",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "swamp", "underdark", "urban"],
#     "features": ["bat wings", "compound eyes", "proboscis", "six legs", "swollen abdomen"],
#     "gear": ["blood pool", "dead rat", "tree stump"],
#     "origin": ["greek", "roman"],
#     "pose": ["perched, feeding"],
#     "race": ["stirge"],
#     "role": ["predator"],
#     "weapons": ["proboscis"]}}
#  ]}
# ///
