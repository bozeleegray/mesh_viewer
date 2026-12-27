"""Leshy, Large, 50 mm base: the lord of the forest from Slavic folklore, a towering, gaunt shape of bark
and moss striding through his wood, leaning on a gnarled branch staff, a long beard of hanging moss on a
wooden face with deep, glowing knothole eyes, and branching antlers sprouting leaves from his brow, a
little owl perched on one shoulder.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) at scale 1.5, drawn long
and thin, covered in ridged bark (a cracked crust texture) with strands of moss hanging from the
shoulders and forearms. Feet are spreading roots. Hands: long twig fingers (`ghoul._hand`). Head: a broad
wooden mask: a heavy brow, a long nose like a broken branch stub, deep knothole eyes with glowing points,
and a beard of hanging moss locks; antlers (main beam and tines, as the Wendigo's) with leaf clusters
(`vine_blight._leaf`). Staff: a crooked branch with a knotted head. Owl: a small round owl with ear tufts
and folded wings on the left shoulder.

Base (earth): forest floor: a mossy fallen log, ferns, a ring of mushrooms and leaf litter.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Leshy", "diam": 50.0, "size": "L", "height": 44.0, "color": (104, 92, 70)}
TAGS = {"category": "monster", "race": "leshy", "creature_type": "fey", "role": "guardian",
        "weapons": ["branch staff", "claws"], "gear": ["owl"], "armor": "none",
        "features": ["bark skin", "antlers", "moss beard", "root feet", "glowing eyes", "leaves"], "pose": "striding, leaning on staff"}
INFO = {}


def build():
    return rustmodel.build("leshy", INFO)  # dnd-models/src/models/leshy.rs


def measure_height(m):
    """Top of the head above the base top (antlers excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/leshy.py",
#  "items": [
#   {"id": "detail:leshy", "name": "Leshy", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/leshy.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest"],
#     "features": ["antlers", "bark skin", "glowing eyes", "leaves", "moss beard", "root feet"],
#     "gear": ["owl"],
#     "origin": ["slavic"],
#     "pose": ["striding, leaning on staff"],
#     "race": ["leshy"],
#     "role": ["guardian"],
#     "weapons": ["branch staff", "claws"]}}
#  ]}
# ///
