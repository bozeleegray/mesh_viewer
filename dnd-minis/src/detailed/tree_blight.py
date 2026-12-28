"""Tree Blight, Huge (on the 50 mm Large base, like the Hydra and Demogorgon): a dead tree that eats. It hauls itself along
on its roots, and one of them has a victim by the ribs and is lifting the bones to the maw.

The trunk is short, thick and twisted, split by a rotten maw (`_maw`) ringed with splinters for teeth, under two unequal
hollows. Of its six roots, five carry it, arched and gripping, and the sixth is the grasping root, coiled round a
skeleton. Two boughs claw forward; the crown is bare, broken and hooked (`_dead`), with the skulls and
bones of older meals tangled in it.

Bark (`_bark`): ridges and furrows stretched along every limb, laid out in coordinates carried along its axis, so they twist
with it. Base (earth): the ground heaved up round the roots, bones, a dropped sword and a dead sapling.

No SRD stat block, so the base is engraved with the name only. Size, the six grasping roots, the gnashing maw and the
remains in the branches are from https://www.aidedd.org/monster/tree-blight. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tree Blight", "diam": 50.0, "size": "L", "height": 50.0, "color": (112, 98, 84)}
TAGS = {"category": "monster", "race": "blight", "creature_type": "plant", "role": "devourer",
        "weapons": ["branches", "grasping roots", "gnashing maw"], "gear": [], "armor": "none",
        "features": ["splintered maw", "six roots", "bare hooked crown", "bones in the branches", "seized skeleton"],
        "pose": "hauling itself forward, lifting a skeleton to its maw"}
INFO = {}


def build():
    return rustmodel.build("tree_blight", INFO)  # dnd-models/src/models/tree_blight.rs


def measure_height(m):
    """Top of the highest branch above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tree_blight.py",
#  "items": [
#   {"id": "detail:tree_blight", "name": "Tree Blight", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["forest"],
#     "features": ["bare hooked crown", "bones in the branches", "seized skeleton", "six roots", "splintered maw"],
#     "pose": ["hauling itself forward, lifting a skeleton to its maw"],
#     "race": ["blight"],
#     "role": ["devourer"],
#     "weapons": ["branches", "gnashing maw", "grasping roots"]}}
#  ]}
# ///
