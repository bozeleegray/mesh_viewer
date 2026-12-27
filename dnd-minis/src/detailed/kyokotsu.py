"""Kyokotsu, Medium, 25 mm base: the crazy bones of Japanese folklore (Toriyama Sekien), a skeletal ghost with
wild white hair and a tattered white burial robe that rises out of an old well, where its bones were thrown, to
curse with a terrible grudge. It hauls itself up out of the stone well-curb under the well's wooden frame and
pulley, bony hands gripping the rim, skull grinning, its hair and robe streaming, the well bucket dangling on its
rope beside it.

Built directly as one signed-distance field in the 25 mm frame: a round stone well-curb of fitted blocks with a
rim, a wooden frame of two posts and a crossbeam with a pulley wheel, a rope and a hanging bucket; the ghost
rising from the shaft: a ribcage with spine and collarbones under a ragged white robe with hanging sleeves, bony
arms with skeletal fingers clutching the rim, a skull with deep sockets, a nasal hole and grinning teeth, a
hitai-kakushi headband, and long, wild white hair streaming back.

Base (rocky): an overgrown yard.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kyokotsu", "diam": 25.0, "size": "M", "height": 18.0, "color": (200, 195, 180)}
TAGS = {"category": "monster", "race": "kyokotsu", "creature_type": "undead", "role": "skeletal ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["skeleton", "wild white hair", "burial robe", "old well"],
        "pose": "hauling itself out of a well, hands on the rim"}
INFO = {}


def build():
    return rustmodel.build("kyokotsu", INFO)  # dnd-models/src/models/kyokotsu.rs


def measure_height(m):
    """Top of the well frame above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kyokotsu.py",
#  "items": [
#   {"id": "detail:kyokotsu", "name": "Kyokotsu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/kyokotsu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "urban"],
#     "features": ["burial robe", "old well", "skeleton", "wild white hair"],
#     "origin": ["japanese"],
#     "pose": ["hauling itself out of a well, hands on the rim"],
#     "race": ["kyokotsu"],
#     "role": ["skeletal ghost"]}}
#  ]}
# ///
