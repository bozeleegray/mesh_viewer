"""Black Bear, Medium, 25 mm base: the bear stands upright at a hollow bee tree, one arm in the nest up to the elbow,
and licks the comb it holds in the other paw. Its cub sits below, muzzle up, and catches the honey that runs off.

Detail pass (#2151), sculpted from scratch (it was a smooth body on four soft legs, 11 mm high):
- Bear: heavy, pear-shaped trunk on short legs, coat of overlapping pointed locks that follows trunk and limbs, a ruff
  behind the cheeks. Straight profile from brow to nose, small lidded eyes, tall round ears, tongue on the comb. Five
  toes with hooked climbing claws; those of the left paw close round the edge of the comb.
- Cub: sits on its haunches with one paw begging, half the size, a shorter muzzle.
- Honey: threads and drops from the comb, one of them down to the cub's tongue, and runs down the bark under the nest.
- Bees on the nest, the trunk, the bear and the cub; on FDM none on the heads.

Base (forest floor): the bee tree with furrowed bark, roots, a splintered top, the stub of a branch, bracket fungi, scores
of claws, and combs hanging in the nest; fallen leaves, a dropped piece of comb, fern, toadstools, stones.

Engraved HP 19 (SRD 5.1 Black Bear).

Conventions: millimetres, Z up, the bear faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Black Bear", "diam": 25.0, "size": "M", "height": 20.5, "color": (96, 82, 74)}
TAGS = {"category": "monster", "race": "black bear", "creature_type": "beast", "role": "brute",
        "weapons": ["bite", "claws"], "gear": ["bee tree", "honeycomb"], "armor": "none",
        "features": ["bees", "climbing claws", "cub", "honey", "shaggy fur", "straight muzzle", "upright ears"],
        "pose": "standing at a bee tree, licking a comb, its cub below"}
INFO = {}


def build():
    return rustmodel.build("black_bear", INFO)  # dnd-models/src/models/black_bear.rs


def measure_height(m):
    """Top of the crown above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/black_bear.py",
#  "items": [
#   {"id": "detail:black_bear", "name": "Black Bear", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.5, "hp": 19, "armor_class": 11, "challenge": 0.5, "stat_block": "Black Bear (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "mountain"],
#     "features": ["bees", "climbing claws", "cub", "honey", "shaggy fur", "straight muzzle", "upright ears"],
#     "gear": ["bee tree", "honeycomb"],
#     "pose": ["standing at a bee tree, licking a comb, its cub below"],
#     "race": ["black bear"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
