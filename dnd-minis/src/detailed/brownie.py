"""Brownie, Small, 25 mm base: the household spirit of Scottish folklore (the broonie, and the
bodach of the Highlands), a little shaggy brown man who comes out at night while the family sleeps to
churn the butter, thresh the corn and sweep the floor, asking nothing but a bowl of cream or porridge.
Offer him clothes as payment and he takes offence and leaves the house for ever. He is shown hunched over
a plunge churn, both hands on the dasher, grinning, with the forbidden gift of a folded coat and hood on
the floor behind him.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), small, thin
limbed and pot-bellied, the whole body shaggy (`magma_mephit.crust_fn` plus hanging locks).
- Head: big and wrinkled, a flat face with only two nostril holes for a nose (as some tellings give
  him), a wide grin, deep-set eyes under a creased brow, broad flapping ears, a wild mop of hair and a
  scrubby beard.
- Clothes: a ragged sack tunic with a tattered hem, belted with a twist of straw rope.
- Hands: both gripping the churn dasher (`human.fist_ops`); feet bare, big, with long toes.

Base (flagstone): a staved plunge churn bound with three hoops, its lid round the dasher, splashes of
cream; a bowl of cream with a horn spoon; a bannock scored in quarters; a sheaf of barley tied at the
waist; and the little coat folded with the hood laid on top.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Brownie", "diam": 25.0, "size": "S", "height": 13.0, "color": (128, 96, 66)}
TAGS = {"category": "monster", "race": "brownie", "creature_type": "fey", "role": "helper",
        "weapons": [], "gear": ["butter churn", "straw rope belt", "cream bowl", "bannock", "barley sheaf"],
        "armor": "none", "features": ["shaggy hair", "noseless face", "wide grin", "broad ears", "bare feet"],
        "pose": "hunched, churning butter"}
INFO = {}


def build():
    return rustmodel.build("brownie", INFO)  # dnd-models/src/models/brownie.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/brownie.py",
#  "items": [
#   {"id": "detail:brownie", "name": "Brownie", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "hills", "urban"],
#     "features": ["bare feet", "broad ears", "noseless face", "shaggy hair", "wide grin"],
#     "gear": ["bannock", "barley sheaf", "butter churn", "cream bowl", "straw rope belt"],
#     "origin": ["scottish"],
#     "pose": ["hunched, churning butter"],
#     "race": ["brownie"],
#     "role": ["helper"]}}
#  ]}
# ///
