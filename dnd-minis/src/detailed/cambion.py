"""Cambion, Medium, 25 mm base: a half-fiend mercenary striding forward with a greatsword held low in the right fist,
its left hand open and raised, bat wings half-raised behind, and a tapering tail with a spade tip.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`, `boot_ops`), lean and
heavy in the shoulders, with a bare chest and sinewy forearms. Head: a sharp, heavy-browed face with slanted eyes,
a hard grin with two fangs, pointed ears and two short ram-like horns that curl back over the temples. Wings: bat
wings with an arm, a thumb claw and three finger bones, the skin between them hollowed by membrane panels. Tail:
a tapering cord ending in a spade. Sword: a long arming sword in the right fist, point up at the front.

Base (rocky): broken hellstone with cracks and a few loose stones.

Cambion has no SRD stat block, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cambion", "diam": 25.0, "size": "M", "height": 31.0, "color": (96, 62, 62)}
TAGS = {"category": "monster", "race": "cambion", "creature_type": "fiend", "role": "mercenary",
        "weapons": ["greatsword", "claws", "tail"], "gear": ["sword"], "armor": "none",
        "features": ["bat wings", "curled horns", "spade tail", "fangs", "pointed ears", "bare chest"],
        "pose": "striding, sword low in the right fist, left palm raised"}
INFO = {}


def build():
    return rustmodel.build("cambion", INFO)  # dnd-models/src/models/cambion.rs


def measure_height(m):
    """Crown of the head above the base top (horns, wings and the raised sword excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cambion.py",
#  "items": [
#   {"id": "detail:cambion", "name": "Cambion", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/cambion.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["nine-hells", "urban"],
#     "features": ["bare chest", "bat wings", "curled horns", "fangs", "pointed ears", "spade tail"],
#     "gear": ["sword"],
#     "pose": ["striding, sword low in the right fist, left palm raised"],
#     "race": ["cambion"],
#     "role": ["mercenary"],
#     "weapons": ["claws", "greatsword", "tail"]}}
#  ]}
# ///
