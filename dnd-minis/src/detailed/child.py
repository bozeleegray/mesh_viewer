"""Village Child (#47), Small, 25 mm base: a child waving with the right hand raised high, weight on
the right leg, a wooden toy sword held in the left hand with its tip resting on the ground.

Child proportions (large head, short limbs, round face with full cheeks, a small snub nose, big eyes
and an open smile). Tousled hair as strand clumps flowing from a crown whorl, with a fringe swept to
one side. An oversized tunic: wide sleeves with rolled-back cuffs, a loose skirt to the knees with
folds and a slightly ragged hem, a patch on the front, a drawstring neckline; a twisted rope belt
knotted at the hip with hanging ends. Bare legs and bare feet (toes, nails, ankle bones). Toy sword:
two sticks nailed crosswise, the blade whittled to a point, a cloth strip wrapped round the grip.
Cobblestone (village street) base with a dropped wooden ball.

Realism pass: the child is playing knight. An old grain sack serves as a cape: it hangs from the
shoulders to mid-thigh, flares and billows behind, has a ragged hem with running stitches, a darned
patch and a crude sewn-on crown; cords from its corners tie in a knot at the breastbone. A cloth
bandage is knotted round the scraped left knee; a stitched patch covers the raised right elbow; the
tunic hem has running stitches. A forked-stick slingshot (leather pouch, cord band) is tucked in the
rope belt and a drawstring marble bag hangs at the right hip. Face: freckles, smile dimples, upper
lids. Toy sword: extra nail heads and a whittled notch. Base: a spinning top on its side, three
marbles and a dandelion (leaf rosette, seed head) between the cobbles. On FDM the freckles, dimples,
lids, elbow-patch stitching, darning and leaf teeth (all below the 1.0 mm minimum) are left out.

Conventions: millimetres, Z up, the child faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Village Child", "diam": 25.0, "size": "S", "height": 20.0, "color": (152, 138, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "child", "weapons": [],
        "gear": ["toy sword", "rope belt", "ball", "sack cape", "slingshot", "marble bag", "spinning top"],
        "armor": "none", "features": ["tunic", "barefoot", "cape", "bandage", "freckles"],
        "pose": "waving"}
INFO = {}


def build():
    return rustmodel.build("child", INFO)  # dnd-models/src/models/child.rs


def measure_height(m):
    """Crown of the skull above the base top (the hair rises about 0.6 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/child.py",
#  "items": [
#   {"id": "detail:child", "name": "Village Child", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bandage", "barefoot", "cape", "freckles", "tunic"],
#     "gear": ["ball", "marble bag", "rope belt", "sack cape", "slingshot", "spinning top", "toy sword"],
#     "pose": ["waving"],
#     "race": ["human"],
#     "role": ["child"]}}
#  ]}
# ///
