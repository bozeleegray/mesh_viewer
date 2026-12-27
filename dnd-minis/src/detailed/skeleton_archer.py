"""Skeleton Archer (#64), Medium, 25 mm base: at full draw in a side-on archer's stance. The feet are planted
across the line of the shot a little wider than the hips, both knees flexed (IK), the pelvis shifted back over the
rear (right) foot and dropping a little on the forward side, the chest closed side-on and the skull turned to
look down the arrow. The bow arm reaches toward the target with the elbow slightly bent and rotated out; the draw
arm's elbow is drawn back behind the head a little above the arrow, the forearm folding forward to an anchor
under the jaw.

Anatomy (realism pass, #64 follow-up): skull, spine, pelvis and shoulder girdle from the undead kit, with the ribs
sloping down to their cartilage (`ribcage_ops(droop=...)`); the anatomical long bones and arched feet of the
Skeleton Warrior (femur with trochanters and condyles, patella, tibia / fibula with malleoli, humerus with
epicondyles, ulna with olecranon and radius). Hands: two rows of carpals, metacarpals and phalanges. The bow hand
wraps the grip with the thumb across the front; on the draw hand the index finger hooks the string above the
nock and the middle and ring fingers below it, each bent round the string at the last joint, the little finger
curled into the palm and the thumb relaxed down along the jaw.

Gear: a weathered recurve bow (a squared riser with an arrow shelf, a leather grip wrap, flat limbs tapering in
width and thickness to recurved tips, wood grain, chipped edges and a split, string loops in the tip nocks, a
served centre) bent to full draw; the string runs from both tips to the draw fingers. The nocked arrow rests on
the shelf: a barrelled shaft, swelled nock, three swept shield-cut vanes with thread bindings and a broadhead
past the riser. A tapering leather quiver with a rolled rim, a stitched seam, bands and a capped bottom hangs
behind the right hip, mouth tipped forward, from two straps folded over the rope belt and passed through rings on
the quiver (one under the rim, one at the lower band); six fletched arrows fan out of it at different heights,
clear of the draw elbow. Cloth remnants: a torn hood clinging to the back of the skull and draped onto the
shoulder blades; a ragged sleeve on the bow arm sagging under the humerus with two strips hanging from it; a rope
belt round the pelvis carrying front and back skirt tatters that hang plumb from the belt in gathered folds,
deepening toward a ragged hem, with a loose end hanging from the knot. Rocky cave floor.

Second realism pass: seamless bone tubes, curved shoulder blades and regional vertebrae as on the Skeleton Warrior;
bow limbs of tapering flat round cones joined into one primitive (they were constant-width boxes, a staircase of
ridges), with the wood grain running along the curved limbs.

Conventions: millimetres, Z up, the archer aims along -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Skeleton Archer", "diam": 25.0, "size": "M", "height": 31.0, "color": (214, 204, 182)}
TAGS = {"category": "monster", "race": "skeleton", "creature_type": "undead", "role": "archer",
        "weapons": ["bow"], "gear": ["quiver", "arrows", "rope belt"], "armor": "none", "features": ["hood", "rags",
        "bones"], "pose": "aiming"}
INFO = {}


def build():
    return rustmodel.build("skeleton_archer", INFO)  # dnd-models/src/models/skeleton_archer.rs


def measure_height(m):
    """Crown of the skull (under the hood) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/skeleton_archer.py",
#  "items": [
#   {"id": "detail:skeleton_archer", "name": "Skeleton Archer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 13, "armor_class": 13, "challenge": 0.25, "stat_block": "Skeleton (SRD 5.1)", "engraved": "HP 13 (Skeleton)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb", "urban"],
#     "features": ["bones", "hood", "rags"],
#     "gear": ["arrows", "quiver", "rope belt"],
#     "immunity": ["poison"],
#     "pose": ["aiming"],
#     "race": ["skeleton"],
#     "role": ["archer"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["bow"]}}
#  ]}
# ///
