"""Shiro-uneri, Medium, 25 mm base: the white undulator of Japanese folklore (Toriyama Sekien), a tsukumogami born
from an old, worn-out mosquito net or dust rag, which becomes a dragon of tattered cloth that flies about and
wraps itself round people's faces with its damp, musty fabric. It rises out of a wooden cleaning bucket in a
kitchen corner, a ragged cloth dragon coiling up into the air, its body a long twisting strip of torn rag with frayed
edges and stitched patches, its head a knotted bunch of rag with button eyes and a gaping mouth, a broom and a
dustpan beside the bucket.

Built directly as one signed-distance field in the 25 mm frame: a wooden bucket with hoops; a long,
twisting, ribbon-like cloth body whose width and twist vary along its length, frayed tassels along both edges,
stitched patches and knots; a head of knotted rag with a fringe mane, two button eyes, a gaping mouth and two
whisker tails; a broom and a dustpan on the floorboards.

Base (flagstone): a kitchen floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shiro-uneri", "diam": 25.0, "size": "M", "height": 18.0, "color": (225, 220, 205)}
TAGS = {"category": "monster", "race": "shiro_uneri", "creature_type": "construct", "role": "tsukumogami",
        "weapons": [], "gear": ["bucket", "broom", "dustpan"], "armor": "none",
        "features": ["cloth dragon", "frayed rag", "button eyes"],
        "pose": "coiling up out of a cleaning bucket"}
INFO = {}


def build():
    return rustmodel.build("shiro_uneri", INFO)  # dnd-models/src/models/shiro_uneri.rs


def measure_height(m):
    """Top of the cloth dragon's coil above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shiro_uneri.py",
#  "items": [
#   {"id": "detail:shiro_uneri", "name": "Shiro-uneri", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/shiro_uneri.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["urban"],
#     "features": ["button eyes", "cloth dragon", "frayed rag"],
#     "gear": ["broom", "bucket", "dustpan"],
#     "origin": ["japanese"],
#     "pose": ["coiling up out of a cleaning bucket"],
#     "race": ["shiro_uneri"],
#     "role": ["tsukumogami"]}}
#  ]}
# ///
