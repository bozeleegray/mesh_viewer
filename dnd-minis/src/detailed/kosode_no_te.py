"""Kosode-no-te, Medium, 25 mm base: the kimono hands of Japanese folklore (Toriyama Sekien), a tsukumogami born of a
courtesan's kosode kimono sold on after her death; at night, pale, skeletal hands reach out of its sleeves, still
longing to wear it. The empty kimono hangs spread on its lacquered ikō rack in a dark room, and from both sleeves
long, thin, grasping hands reach out, a third pale hand creeping out of the hem.

One signed-distance field in the 25 mm frame: an ikō kimono rack of two posts on feet and a
crossbar with upturned ends; the kosode hanging over it, spread like a screen, with folds, a collar band, wide
sleeves with open cuffs and a hem band; three pale, bony hands with long fingers reaching from the sleeve cuffs and
the hem; a lacquered clothes chest and a mirror stand.

Base (flagstone): a dark room floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kosode-no-te", "diam": 25.0, "size": "M", "height": 16.0, "color": (150, 60, 80)}
TAGS = {"category": "monster", "race": "kosode_no_te", "creature_type": "undead", "role": "tsukumogami",
        "weapons": [], "gear": ["kimono rack"], "armor": "none",
        "features": ["haunted kimono", "skeletal hands", "kimono rack"],
        "pose": "hanging spread on its rack, hands reaching from the sleeves"}
INFO = {}


def build():
    return rustmodel.build("kosode_no_te", INFO)  # dnd-models/src/models/kosode_no_te.rs


def measure_height(m):
    """Top of the rack's upturned ends above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kosode_no_te.py",
#  "items": [
#   {"id": "detail:kosode_no_te", "name": "Kosode-no-te", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/kosode_no_te.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["haunted kimono", "kimono rack", "skeletal hands"],
#     "gear": ["kimono rack"],
#     "origin": ["japanese"],
#     "pose": ["hanging spread on its rack, hands reaching from the sleeves"],
#     "race": ["kosode_no_te"],
#     "role": ["tsukumogami"]}}
#  ]}
# ///
