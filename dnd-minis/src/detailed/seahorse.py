"""Seahorse (#1093), Tiny beast on a 25 mm base: the stand-in. A chessboard lies on the sea floor, and its white knight has broken
off. The seahorse has wound its tail round the foot that was left, tucked in its chin and holds its breath: it is the knight now. A
hermit crab that lives in the black rook has come across the board, diagonally, and has noticed.

- Seahorse: a trunk of bony rings on seven ridges, a tail of rings on four, spines where they cross; tube snout, full cheeks, a
  coronet, a mane of skin locks, rayed fins; heavy lids, the eyes rolled down at the crab.
- Hermit crab: stalked eyes, six legs under the foot of the rook, the big claw lifted.
- Board: raised light and hatched dark squares, a broken edge; a pawn that a starfish has crowned, a taken pawn sinking into the sand,
  the head of the real knight behind the seahorse, a small branching coral.

The seahorse is shown well over life size so that it prints.

Statistics: name, size and hit points (HP 1) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0); the SRD 5.1 gives the same for its
"Sea Horse". The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y and to its right, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Seahorse", "diam": 25.0, "size": "S", "height": 18.4, "color": (226, 176, 92)}
TAGS = {"category": "monster", "race": "seahorse", "creature_type": "beast", "role": "stand-in", "armor": "none",
        "weapons": ["none"], "gear": ["chessboard", "chess pieces"],
        "features": ["bony rings", "spines", "coronet", "tube snout", "grasping tail", "hermit crab", "starfish", "coral"],
        "pose": "tail wound round the broken foot of a chess knight, chin tucked in, keeping still"}
INFO = {}


def build():
    return rustmodel.build("seahorse", INFO)  # dnd-models/src/models/seahorse.rs


def measure_height(m):
    """Crown of the head above the base top (the coronet is higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/seahorse.py",
#  "items": [
#   {"id": "detail:seahorse", "name": "Seahorse", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.4, "hp": 1, "armor_class": 12, "challenge": 0.0, "stat_block": "Seahorse (SRD 5.2)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["coast", "water"],
#     "features": ["bony rings", "coral", "coronet", "grasping tail", "hermit crab", "spines", "starfish", "tube snout"],
#     "gear": ["chess pieces", "chessboard"],
#     "pose": ["tail wound round the broken foot of a chess knight, chin tucked in, keeping still"],
#     "race": ["seahorse"],
#     "role": ["stand-in"]}}
#  ]}
# ///
