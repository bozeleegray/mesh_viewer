"""Zashiki-warashi, Small, 25 mm base: the parlour child of Japanese (Iwate) folklore, a house spirit that looks
like a five- or six-year-old child with a bobbed haircut and red face, in a little kimono, who plays pranks in the
inner tatami rooms of old houses; a house it lives in prospers, and a house it leaves falls to ruin. The child
stands on the tatami beside a folded screen, bouncing a temari ball, a toy spinning top and a kendama on the mat,
grinning mischievously, its little footprints left in the ash of the hearth.

Built directly as one signed-distance field in the 25 mm frame: a small child in a short patterned kimono with an
obi tied in a bow at the back, wide sleeves, bare legs and little geta; a round face with a bobbed okappa haircut
and straight-cut fringe, big eyes and a grin; one hand raised above a temari ball with stitched bands, the other
holding a pinwheel; a folded byobu screen, a spinning top and a kendama on the mat; a sunken irori hearth.

Base (flagstone): a tatami room floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Zashiki-warashi", "diam": 25.0, "size": "S", "height": 12.0, "color": (180, 70, 70)}
TAGS = {"category": "monster", "race": "zashiki_warashi", "creature_type": "fey", "role": "house spirit",
        "weapons": [], "gear": ["temari ball", "pinwheel", "spinning top", "kendama"], "armor": "none",
        "features": ["child", "bobbed hair", "kimono", "toys"],
        "pose": "bouncing a temari ball on the tatami"}
INFO = {}


def build():
    return rustmodel.build("zashiki_warashi", INFO)  # dnd-models/src/models/zashiki_warashi.rs


def measure_height(m):
    """Top of the child's head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/zashiki_warashi.py",
#  "items": [
#   {"id": "detail:zashiki_warashi", "name": "Zashiki-warashi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/zashiki_warashi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["bobbed hair", "child", "kimono", "toys"],
#     "gear": ["kendama", "pinwheel", "spinning top", "temari ball"],
#     "origin": ["japanese"],
#     "pose": ["bouncing a temari ball on the tatami"],
#     "race": ["zashiki_warashi"],
#     "role": ["house spirit"]}}
#  ]}
# ///
