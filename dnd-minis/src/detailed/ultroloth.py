"""Ultroloth, Medium, 25 mm base: a faceless yugoloth general hovering over the ground it has just bought.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`), gaunt and long, under a narrow pleated robe with a
sigil-cut tabard and a heavy cloak whose torn train is the only thing that touches the ground. Head built here: a tall
smooth skull with no nose, mouth or ears, only two great slanted, lidless eyes, framed by a standing collar.

Hands: the right hand wields the mercurial whip, a lash of quicksilver that loops behind the figure and round to the
front, where it pools on the ground; the left hand is raised, palm out, for the hypnotic gaze.

Base (rocky): a stunned soldier's dropped shield, sword and helmet, a burst purse of coins and jagged slag.

Ultroloth has no stat block in SRD 5.1 or 5.2, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ultroloth", "diam": 25.0, "size": "M", "height": 32.6, "color": (112, 116, 134)}
TAGS = {"category": "monster", "race": "yugoloth", "creature_type": "fiend", "role": "yugoloth general",
        "weapons": ["whip", "spells"], "gear": ["robes", "cloak", "tabard", "coins", "shield", "sword", "helmet"], "armor": "none",
        "features": ["featureless face", "huge eyes", "tall skull", "standing collar", "quicksilver whip", "hovering"],
        "pose": "hovering, whip looped round it, left palm raised"}
INFO = {}


def build():
    return rustmodel.build("ultroloth", INFO)  # dnd-models/src/models/ultroloth.rs


def measure_height(m):
    """Top of the skull above the base top (collar and whip excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ultroloth.py",
#  "items": [
#   {"id": "detail:ultroloth", "name": "Ultroloth", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 32.6, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["featureless face", "hovering", "huge eyes", "quicksilver whip", "standing collar", "tall skull"],
#     "gear": ["cloak", "coins", "helmet", "robes", "shield", "sword", "tabard"],
#     "pose": ["hovering, whip looped round it, left palm raised"],
#     "race": ["yugoloth"],
#     "role": ["yugoloth general"],
#     "weapons": ["spells", "whip"]}}
#  ]}
# ///
