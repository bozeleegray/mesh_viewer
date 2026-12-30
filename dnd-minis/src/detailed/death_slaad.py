"""Death Slaad (#1078), Medium, 25 mm base. When groups of slaadi act deliberately, a death slaad is often behind it. It
plays chess against itself, a claw on the king, and the board has a third army, of frogs, that is on nobody's side.

An upright toad with thorns along the spine, on the shoulders and elbows, a kilt of straps and a belt with an iron
eye; the Chaos Blade, one edge like flames, rests on the right shoulder. Base: plates of the ground of Limbo, the
board on a pillar of rubble.

Size, hit points 178, armor class 18 and challenge 10 from the Monster Manual (2024), as listed on aidedd.org; the
sword is its Chaos Blade.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Death Slaad", "diam": 25.0, "size": "M", "height": 26.1, "color": (70, 66, 74)}
TAGS = {"category": "monster",
        "race": "slaad",
        "creature_type": "aberration",
        "role": "mastermind",
        "weapons": ["greatsword"],
        "gear": ["chessboard", "strap kilt", "belt"],
        "armor": "none",
        "features": ["toad", "thorns", "wide mouth", "teeth", "warts", "flame-edged blade"],
        "pose": "bent over a chessboard, sword on the shoulder"}
INFO = {}


def build():
    return rustmodel.build("death_slaad", INFO)  # dnd-models/src/models/death_slaad.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_slaad.py",
#  "items": [
#   {"id": "detail:death_slaad", "name": "Death Slaad", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.1, "hp": 178, "armor_class": 18, "challenge": 10.0, "stat_block": "Death Slaad (Monster Manual 2024)", "engraved": "HP 178",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["necrotic", "slashing"],
#     "environment": ["astral-plane"],
#     "features": ["flame-edged blade", "teeth", "thorns", "toad", "warts", "wide mouth"],
#     "gear": ["belt", "chessboard", "strap kilt"],
#     "pose": ["bent over a chessboard, sword on the shoulder"],
#     "race": ["slaad"],
#     "resistance": ["acid", "cold", "fire", "lightning", "thunder"],
#     "role": ["mastermind"],
#     "weapons": ["greatsword"]}}
#  ]}
# ///
