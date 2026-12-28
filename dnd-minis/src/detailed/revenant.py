"""Revenant, Medium, 25 mm base: a murdered man who has climbed out of his grave to find his killer.

Pose: a stride out of the burst coffin, the left foot planted on his own toppled headstone, the right still in the
grave. The right arm is levelled, one finger pointing at the murderer; the left fist grips the cut end of the
rope he was hanged with, whose noose is still round his neck. The sword that finished him is still through his
chest: the point stands out in front, the hilt behind.

Anatomy: the swept-section kit of the Ghoul (`ghoul._Seg`, `_foot`, `_head`) and the arm of the Ghast Gravecaller on
an upright human stance, with human ears in place of the pointed ones and lank hair to the shoulders. He wears what he
was buried in: a long coat torn to rags and trousers rotted away below the knee.

Base (earth): a coffin in the ground with a heaped rim of soil, two boards of its broken lid, the fallen
headstone and the gravedigger's spade.

No SRD stat block: the base carries the name only.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Revenant", "diam": 25.0, "size": "M", "height": 24.0, "color": (142, 148, 150)}
TAGS = {"category": "monster", "race": "revenant", "creature_type": "undead", "role": "monster", "weapons": ["claws"],
        "gear": ["noose", "sword through the chest", "coffin", "headstone", "spade"], "armor": "none",
        "features": ["long hair", "open mouth", "rot", "bared ribs", "torn coat", "torn trousers", "barefoot"],
        "pose": "striding out of the grave, pointing"}
INFO = {}


def build():
    return rustmodel.build("revenant", INFO)  # dnd-models/src/models/revenant.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/revenant.py",
#  "items": [
#   {"id": "detail:revenant", "name": "Revenant", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["forest", "ruins", "shadowfell", "swamp", "tomb", "urban"],
#     "features": ["bared ribs", "barefoot", "long hair", "open mouth", "rot", "torn coat", "torn trousers"],
#     "gear": ["coffin", "headstone", "noose", "spade", "sword through the chest"],
#     "pose": ["striding out of the grave, pointing"],
#     "race": ["revenant"],
#     "role": ["monster"],
#     "weapons": ["claws"]}}
#  ]}
# ///
