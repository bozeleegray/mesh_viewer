"""Mikoshi-nyudo, Medium, 25 mm base: the looking-over monk of Japanese folklore, a shaven-headed priest
who appears at night by walls and fences; the more one looks up at him, the taller he grows, his neck
stretching up to peer down over the top of whatever the traveller hides behind. He stands behind a bamboo
fence, his robe and short body ordinary, but his neck rises in a long, sinuous S high over the fence, his big
bald head hanging down over the top to leer at the viewer with a wide grin and bulging eyes.

Built directly as one signed-distance field in the 25 mm frame: a bamboo fence (posts, horizontal rails,
vertical culms with nodes, bindings); the monk behind it (robe with a kesa, sleeves, hands gripping the top
rail), a long sinuous neck with throat folds rising from his collar and arching over, a big bald head
(heavy brow, bulging eyes, broad nose, wide grin with teeth, long earlobes) hanging down on the near side.

Base (earth): a lane beside the fence.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mikoshi-nyudo", "diam": 25.0, "size": "M", "height": 21.0, "color": (140, 120, 100)}
TAGS = {"category": "monster", "race": "mikoshi-nyudo", "creature_type": "fey", "role": "omen",
        "weapons": [], "gear": ["kesa"], "armor": "none",
        "features": ["stretching neck", "bald monk", "leering grin", "peers over fences"],
        "pose": "behind a bamboo fence, neck arching over to leer down"}
INFO = {}


def build():
    return rustmodel.build("mikoshi_nyudo", INFO)  # dnd-models/src/models/mikoshi_nyudo.rs


def measure_height(m):
    """Top of the arching neck above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mikoshi_nyudo.py",
#  "items": [
#   {"id": "detail:mikoshi_nyudo", "name": "Mikoshi-nyudo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/mikoshi_nyudo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["bald monk", "leering grin", "peers over fences", "stretching neck"],
#     "gear": ["kesa"],
#     "origin": ["japanese"],
#     "pose": ["behind a bamboo fence, neck arching over to leer down"],
#     "race": ["mikoshi-nyudo"],
#     "role": ["omen"]}}
#  ]}
# ///
