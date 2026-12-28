"""Awakened Shrub, Small, 25 mm base: a rose bush that has had enough of being pruned, climbing out of its burst garden urn with the
gardener's own shears in its fist.

Detail pass, sculpted from scratch:
- Pose: one root-leg swung over the rim and planted on the gardener's straw hat, the other forced out through the broken front
  of the urn; the right branch brandishes the open shears, the left rakes forward with long thorn claws.
- Body: a squat trunk of twisted bark ridges with a face split into it: knothole eyes under a scowling brow, a snapped-off
  twig for a nose, and a jagged crack of a mouth with splinter teeth.
- Foliage: a wild, wind-swept head of clumps shingled with single veined leaves, roses in bloom among them, and thorny canes
  that spring out at the back.
- Base: a terracotta urn with a moulded rim and swags, cracked and spilling soil, its shards on the ground, roots trailing over
  the rim, a snail on the rim, a dropped trowel, and a seedling in a small pot that has just opened its eyes as well.
In FDM the leaves are fewer and larger, and claws, thorns and tools thicker.

Engraved HP 10 (SRD 5.1 Awakened Shrub).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Awakened Shrub", "diam": 25.0, "size": "S", "height": 18.2, "color": (92, 120, 66)}
TAGS = {"category": "monster", "race": "awakened shrub", "creature_type": "plant", "role": "minion",
        "weapons": ["raking branches", "garden shears"], "gear": [], "armor": "none",
        "features": ["leaves", "branches", "root legs", "knothole face", "roses", "thorns", "broken urn"],
        "pose": "climbing out of its broken urn, shears raised"}
INFO = {}


def build():
    return rustmodel.build("awakened_shrub", INFO)  # dnd-models/src/models/awakened_shrub.rs


def measure_height(m):
    """Top of the foliage above the base top (canes and shears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/awakened_shrub.py",
#  "items": [
#   {"id": "detail:awakened_shrub", "name": "Awakened Shrub", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.2, "preview": "dnd-minis/previews/detail/awakened_shrub.jpg", "hp": 10, "armor_class": 9, "challenge": 0.0, "stat_block": "Awakened Shrub (SRD 5.1)", "engraved": "HP 10",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["slashing"],
#     "environment": ["forest", "jungle", "laboratory", "swamp"],
#     "features": ["branches", "broken urn", "knothole face", "leaves", "root legs", "roses", "thorns"],
#     "pose": ["climbing out of its broken urn, shears raised"],
#     "race": ["awakened shrub"],
#     "resistance": ["piercing"],
#     "role": ["minion"],
#     "vulnerability": ["fire"],
#     "weapons": ["garden shears", "raking branches"]}}
#  ]}
# ///
