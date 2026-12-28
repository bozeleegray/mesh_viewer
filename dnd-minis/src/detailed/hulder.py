"""Hulder, Medium, 25 mm base: the seductive forest spirit of Norse (Scandinavian) folklore, beautiful from the front like a young farm woman, but with a cow's tail and a back hollow like a rotten tree, disguised under long clothing. She stands at the edge of a mountain pasture with long loose hair, one hand raised to beckon, a wooden milk pail on her other arm, her tufted cow's tail peeking out under the hem of her skirt and her back, seen from behind, hollowed like an old trunk.

Built here:
- A slender young woman on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`) with the
  soft face of `priestess.face_ops`; right hand raised beckoning, left forearm bent with the pail.
- Clothes: a full ankle-length skirt and apron (`folk.Dress`, `folk.apron_ops`), a laced bodice over a
  blouse with short puffed sleeves.
- Long loose hair to mid-back, parted at the nape into two bunches that leave the back bare.
- The hollow back: a long cavity from the shoulder blades to the waist with vertical rotten-wood grooves and
  a ragged bark lip.
- A cow's tail out from under the back hem, along the ground, ending in a tufted brush.
- A stave milk pail with two hoops and a bail handle over the forearm.

Base (earth): mountain pasture with grass tufts, a tree stump behind her and a few small flowers.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hulder", "diam": 25.0, "size": "M", "height": 23.4, "color": (150, 128, 104)}
TAGS = {"category": "monster", "race": "hulder", "creature_type": "fey", "role": "forest temptress",
        "weapons": [], "gear": ["milk pail"], "armor": "none",
        "features": ["cow's tail", "hollow back like a tree", "long hair", "long skirt", "apron", "beckoning"],
        "pose": "standing, beckoning, pail on one arm"}
INFO = {}


def build():
    return rustmodel.build("hulder", INFO)  # dnd-models/src/models/hulder.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hulder.py",
#  "items": [
#   {"id": "detail:hulder", "name": "Hulder", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.4, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "hills"],
#     "features": ["apron", "beckoning", "cow's tail", "hollow back like a tree", "long hair", "long skirt"],
#     "gear": ["milk pail"],
#     "origin": ["norse"],
#     "pose": ["standing, beckoning, pail on one arm"],
#     "race": ["hulder"],
#     "role": ["forest temptress"]}}
#  ]}
# ///
