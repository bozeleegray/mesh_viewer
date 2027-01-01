"""Twig Blight, Small, 25 mm base: a hateful little tree-man tearing its roots out of the forest floor, one twig claw
raised to strike and the other reaching out.

Detail pass:
- Build: one gnarled trunk with a pinched waist and single branches for limbs, with knotted joints. It was a bundle of
  strands, all of one thickness, in which nothing stood out.
- Bark (`Bark`): furrows that follow each limb and twist round it, with cross cracks and knots.
- Face: slanted hollow eyes under heavy brows, and a split maw full of splinters, with a beard of rootlets.
- Crown: forking branches with snapped side twigs; shelf fungi and a creeper on the body.
- Hands and feet: long, jointed twig fingers; roots that fork and dive into the soil.
- Base: earth heaped up round the roots, toadstools, fallen leaves, a broken stump and stones.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Twig Blight", "diam": 25.0, "size": "S", "height": 23.7, "color": (138, 112, 82)}
TAGS = {"category": "monster", "race": "twig blight", "creature_type": "plant", "role": "ambusher",
        "weapons": ["claws"], "gear": ["toadstools", "leaves", "tree stump"], "armor": "none",
        "features": ["claws", "twigs", "bark", "root feet"], "pose": "lunging, one claw raised"}
INFO = {}


def build():
    return rustmodel.build("twig_blight", INFO)  # dnd-models/src/models/twig_blight.rs


def measure_height(m):
    return INFO["fig_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/twig_blight.py",
#  "items": [
#   {"id": "detail:twig_blight", "name": "Twig Blight", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.7, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["forest"],
#     "features": ["bark", "claws", "root feet", "twigs"],
#     "gear": ["leaves", "toadstools", "tree stump"],
#     "pose": ["lunging, one claw raised"],
#     "race": ["twig blight"],
#     "role": ["ambusher"],
#     "weapons": ["claws"]}}
#  ]}
# ///
