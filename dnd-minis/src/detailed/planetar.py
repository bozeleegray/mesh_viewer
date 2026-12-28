"""Planetar, Large, 50 mm base: a towering celestial warrior in plate, standing guard on a broken marble
stair with a huge greatsword planted point-down before it, both gauntleted hands resting on the grip,
its grand feathered wings spread wide and half-raised behind it, a stern, ageless face under a radiant
crown, lifted in judgment.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), scaled to
Large: broad and upright. Armour: a muscled breastplate with a raised neck guard, layered pauldrons and
vambraces. A full skirt of double-lamed tassets with embossed ribs hangs all round from a sword belt (placed
with `bugbear.first_hit`) over a flowing under-robe. Ridged greaves, fanned poleyns at the knees and banded
sabatons. Greatsword (`blade_ops`): a broad blade with bevelled edges and a fuller down both faces, a
cross-guard swept up into a pair of feathered wings, a wire-bound grip and a gem pommel in a ring
setting. Wings (`grand_wing_ops`, built in the 25 mm frame and scaled with `vrock._scaled`): a jointed arm
with seven primaries fanning from the hand and separating at their tips, eight secondaries, scapulars
and two rows of coverts, each feather a flat vane of even thickness. Head: bald, ageless and stern, with
full cheeks, a level brow and brows drawn down over the eyes, a strong jaw, and a radiant crown (a
circlet with rays standing out like a sunburst).

Base (flagstone): a broken marble stair with veining, angular chips knocked off the step edges, fluted
column stumps and a fallen Ionic capital (abacus, echinus, volutes) lying in the broken corner.

Engraved HP 200 (SRD 5.1 Planetar).

Conventions: millimetres, Z up, the planetar faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Planetar", "diam": 50.0, "size": "L", "height": 50.0, "color": (200, 210, 190)}
TAGS = {"category": "monster", "race": "planetar", "creature_type": "celestial", "role": "guardian",
        "weapons": ["greatsword"], "gear": ["greatsword"], "armor": "plate",
        "features": ["feathered wings", "plate armour", "bald", "greatsword"], "pose": "standing guard, sword planted"}
INFO = {}


def build():
    return rustmodel.build("planetar", INFO)  # dnd-models/src/models/planetar.rs


def measure_height(m):
    """Crown of the head above the base top (wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/planetar.py",
#  "items": [
#   {"id": "detail:planetar", "name": "Planetar", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 200, "armor_class": 19, "challenge": 16.0, "stat_block": "Planetar (SRD 5.1)", "engraved": "HP 200",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["celestial"],
#     "damage": ["radiant", "slashing"],
#     "environment": ["astral-plane", "temple"],
#     "features": ["bald", "feathered wings", "greatsword", "plate armour"],
#     "gear": ["greatsword"],
#     "pose": ["standing guard, sword planted"],
#     "race": ["planetar"],
#     "resistance": ["bludgeoning", "piercing", "radiant", "slashing"],
#     "role": ["guardian"],
#     "weapons": ["greatsword"]}}
#  ]}
# ///
