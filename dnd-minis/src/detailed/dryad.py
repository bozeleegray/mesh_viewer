"""Dryad, Medium, 25 mm base: a fey spirit of an ancient oak stepping half out of its trunk, her body
still part bark where it meets the tree, one hand resting on the trunk and the other reaching out to
beckon, her hair a crown of leafy twigs, a gown of overlapping leaves, on a mossy forest floor with roots,
mushrooms and fallen leaves.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), slender, the
left leg and hip merging into the trunk. Face: only the kit's cranium and face are used (its brow ridge,
cheekbones and jaw angles read old and male); soft full cheeks, large almond eyes, fine arched brows, a
small rounded chin, and long pointed ears swept back. Hair: a centre parting, hair swept over the temples,
locks framing the face and long locks down her back, and a crown of leafy twigs (`treant.branch`).
Bark: tendrils of bark climbing from the trunk round her leg, hip and pelvis and creeping over the hand
that rests on the trunk; vertical furrows broken into plates over the tree. Gown (`oak_leaf_ops`): lobed
oak leaves of even thickness, each with a stalk (and a pressed midrib and side veins on the larger ones),
in overlapping rows on the bodice and falling as a skirt of long leaves. Tree: a gnarled trunk with
burls, flaring roots, a hollow and a knothole with rolled lips, and branches spreading into a canopy of
oak-leaf sprays.

Base (earth): a mossy forest floor with roots, mushrooms, acorns in their cups, three ferns of arching
fronds, and a carpet of fallen oak leaves.

FDM: thicker leaves, twigs and tendrils, unforked crown twigs, fewer canopy leaves and no fallen leaves.

Engraved HP 22 (SRD 5.1 Dryad).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Dryad", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 140, 90)}
TAGS = {"category": "monster", "race": "dryad", "creature_type": "fey", "role": "enchanter",
        "weapons": ["club", "charm"], "gear": [], "armor": "none",
        "features": ["bark skin", "leaf gown", "leafy hair", "tree"], "pose": "stepping from a tree, beckoning"}
INFO = {}


def build():
    return rustmodel.build("dryad", INFO)  # dnd-models/src/models/dryad.rs


def measure_height(m):
    """Crown of the head above the base top (tree and twig crown excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dryad.py",
#  "items": [
#   {"id": "detail:dryad", "name": "Dryad", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp": 22, "armor_class": 11, "challenge": 1.0, "stat_block": "Dryad (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "jungle"],
#     "features": ["bark skin", "leaf gown", "leafy hair", "tree"],
#     "origin": ["greek"],
#     "pose": ["stepping from a tree, beckoning"],
#     "race": ["dryad"],
#     "role": ["enchanter"],
#     "weapons": ["charm", "club"]}}
#  ]}
# ///
