"""Flesh Golem, Medium, 25 mm base: a hulking patchwork brute stitched together from corpses, lurching
forward out of a laboratory, the right fist swinging low, the bigger borrowed left arm reaching
out, a broken manacle and chain swinging from its wrist.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`) with a heavy,
lopsided build: a barrel chest, a hunch, a thick neck, and mismatched arms (the left one larger, with a
deltoid, biceps, triceps and forearm muscles). Skin: above the waist a patchwork of mismatched patches
(Worley cells) parted by seams, each with its own hide (pocked, wrinkled, or smooth and swollen). Stitched
seams (`orc_warrior.scar`) ring the left shoulder, the right elbow, the neck, the right thigh and the
wrists, and run across the chest in a Y and over the scalp. An iron plate is riveted over a patch of the
skull and iron staples bridge the chest seams. Head: a lopsided, heavy-browed skull with sunken eyes and
bags beneath, a slack open mouth with a drooping lower lip, and a ragged ear. Torn trousers ending in
ragged strips under a knotted, twisted rope belt, iron-shod boots; the right fist is clenched, the left a
big grasping hand (`_grasping_hand`: fanned, curled, separated fingers and an opposed thumb) with a
manacle round its wrist.

Base (flagstone): a broken chain lying on the floor and a toppled glass specimen jar with a rolled rim
and moulded bands, a pickled brain sliding out of its mouth onto the spill, and its lid rolled away.

Engraved HP 93 (SRD 5.1 Flesh Golem).

Conventions: millimetres, Z up, the golem faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Flesh Golem", "diam": 25.0, "size": "M", "height": 25.0, "color": (150, 156, 128)}
TAGS = {"category": "monster", "race": "flesh golem", "creature_type": "construct", "role": "brute",
        "weapons": ["slam"], "gear": ["manacle", "chain", "iron plate", "staples"], "armor": "none",
        "features": ["stitches", "riveted plate", "mismatched limbs", "hunched"], "pose": "lurching forward"}
INFO = {}


def build():
    return rustmodel.build("flesh_golem", INFO)  # dnd-models/src/models/flesh_golem.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flesh_golem.py",
#  "items": [
#   {"id": "detail:flesh_golem", "name": "Flesh Golem", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/flesh_golem.jpg", "hp": 93, "armor_class": 9, "challenge": 5.0, "stat_block": "Flesh Golem (SRD 5.1)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["any"],
#     "features": ["hunched", "mismatched limbs", "riveted plate", "stitches"],
#     "gear": ["chain", "iron plate", "manacle", "staples"],
#     "immunity": ["bludgeoning", "lightning", "piercing", "poison", "slashing"],
#     "pose": ["lurching forward"],
#     "race": ["flesh golem"],
#     "role": ["brute"],
#     "weapons": ["slam"]}}
#  ]}
# ///
