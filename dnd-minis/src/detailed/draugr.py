"""Draugr, Medium, 25 mm base: the barrow-dead of the Norse sagas, a corpse that guards its hoard and breaks whoever
comes for it.

Second detail pass, sculpted from scratch:
- Pose: heaving itself out of its burial mound, one foot still in the grave and one on the toppled capstone, bearded axe
  cocked over the shoulder, hacked shield thrust forward.
- Head: a dried face, roaring, with bared teeth, hollow cheeks and empty sockets behind the rings of a spectacle helm;
  hair and beard in long matted locks.
- Dress: a mail shirt of separate rings, torn open over the ribs and ragged at the hem, a wolfskin collar with a ring
  brooch, a cloak in tatters, wrapped legs, an arm ring, and a belt with a seax.
- Base: a turfed mound broken open, its kerb stones round the pit, a runestone, grave goods, and the grave robber caught
  under the capstone with the spade just out of reach.
In FDM the mail is plain, the locks are fewer and thicker, and the runes, rivets and small wrinkles are left out.

Folklore undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Draugr", "diam": 25.0, "size": "M", "height": 26.5, "color": (120, 124, 120)}
TAGS = {"category": "monster", "race": "draugr", "creature_type": "undead", "role": "warrior",
        "weapons": ["bearded axe", "round shield", "seax"], "gear": ["spectacle helm", "mail shirt", "wolfskin cloak", "arm ring"], "armor": "mail",
        "features": ["beard", "withered", "exposed ribs", "burial mound", "runestone", "grave robber"],
        "pose": "climbing out of its barrow, foot on the capstone, axe raised, shield forward"}
INFO = {}


def build():
    return rustmodel.build("draugr", INFO)  # dnd-models/src/models/draugr.rs


def measure_height(m):
    """Crown of the helm above the base top (its spike and the axe excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/draugr.py",
#  "items": [
#   {"id": "detail:draugr", "name": "Draugr", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.5, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["undead"],
#     "environment": ["arctic", "tomb"],
#     "features": ["beard", "burial mound", "exposed ribs", "grave robber", "runestone", "withered"],
#     "gear": ["arm ring", "mail shirt", "spectacle helm", "wolfskin cloak"],
#     "origin": ["norse"],
#     "pose": ["climbing out of its barrow, foot on the capstone, axe raised, shield forward"],
#     "race": ["draugr"],
#     "role": ["warrior"],
#     "weapons": ["bearded axe", "round shield", "seax"]}}
#  ]}
# ///
