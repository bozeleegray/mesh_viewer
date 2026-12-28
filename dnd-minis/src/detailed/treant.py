"""Treant, Huge (on a 50 mm base), an ancient oak striding out of the forest: a massive gnarled trunk
leaning forward on two root-legs, the left stepping, its splayed roots gripping the forest floor; two
great branch arms, the right raised to strike with fingers of twigs, the left reaching down; a
weathered face sunk in the bark, deep knot-hole eyes under heavy brows of burl, a long split mouth
and a beard of hanging moss; a crown of boughs with clumps of leaves, and a bird's nest in a fork.

Bark: deep vertical furrows that twist round the trunk and run down into the roots and out along
the branches (a groove noise lined up with each limb's axis), with burls, knot holes and a scar.
Branches and roots: tapered limbs along Bezier curves, forking twice into smaller twigs and roots.
Foliage: clumps of overlapping leaf discs on the branch tips, kept thick enough to print.

Detail pass (#748): the arms are jointed boughs (upper arm, knotted elbow, crooked forearm, gnarled
wrist) with side twigs, ending in a forked hand of three knuckled twig fingers and a thumb; the leaves
are lobed oak leaves (a blade with round lobes down each side) in clumps of varied size and height, so
the crown's silhouette is ragged; the face is scaled up 1.4x across with eye-corner wrinkles and a heavy
lower lip, the beard rooted on the bark surface; the burls are broad, low swellings ringed round a
sunken knot; sealed voids under the bark are filled (`_fill_voids`). FDM: thicker leaves, twigs,
fingers, fern leaflets and fallen leaves, single unforked side twigs, and burls without growth rings.

Base (earth): the forest floor, roots of the left foot gripping a mossy stone, ferns, a toadstool
ring and fallen leaves.

Engraved HP 138 (SRD 5.1 Treant).

Conventions: millimetres, Z up, the treant faces -Y, x > 0 is its left side.
"""
import numpy as np
from scipy import ndimage

from detailkit import rustmodel

META = {"name": "Treant", "diam": 50.0, "size": "L", "height": 52.0, "color": (118, 98, 72)}
TAGS = {"category": "monster", "race": "treant", "creature_type": "plant", "role": "guardian",
        "weapons": ["slam"], "gear": ["bird's nest"], "armor": "none",
        "features": ["bark face", "branch arms", "root feet", "leafy crown", "moss beard"],
        "pose": "striding forward, right branch raised"}
INFO = {}


def _fill_voids(f):
    """Fill sealed pin-hole voids: any outside region of the field that does not reach the grid edge
    (the deep bark-furrow displacement lifts a few interior samples above zero at primitive seams)."""
    lab, _ = ndimage.label(f.d > 0)
    edge = np.unique(np.concatenate([lab[0].ravel(), lab[-1].ravel(), lab[:, 0].ravel(), lab[:, -1].ravel(),
                                     lab[:, :, 0].ravel(), lab[:, :, -1].ravel()]))
    f.d[(lab > 0) & ~np.isin(lab, edge)] = -0.01
    return f


def build():
    return rustmodel.build("treant", INFO)  # dnd-models/src/models/treant.rs


def measure_height(m):
    """Top of the crown above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/treant.py",
#  "items": [
#   {"id": "detail:treant", "name": "Treant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 52.0, "preview": "dnd-minis/previews/detail/treant.jpg", "hp": 138, "armor_class": 16, "challenge": 9.0, "stat_block": "Treant (SRD 5.1)", "engraved": "HP 138",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "jungle", "swamp"],
#     "features": ["bark face", "branch arms", "leafy crown", "moss beard", "root feet"],
#     "gear": ["bird's nest"],
#     "pose": ["striding forward, right branch raised"],
#     "race": ["treant"],
#     "resistance": ["bludgeoning", "piercing"],
#     "role": ["guardian"],
#     "vulnerability": ["fire"],
#     "weapons": ["slam"]}}
#  ]}
# ///
