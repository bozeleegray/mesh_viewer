"""Rat (#1089), Tiny beast on a 25 mm base: the Pied Piper. This time the rat plays and the town follows.

- Rat: upright on its fee, a wheel of cheese with a wedge gone. Cheeks puffed up, incisors on the mouthpiece, one eye shut in bliss, the
  other open to count the customers; the right foot beats time. A short cape with a cut edge, pleated on the left half and plain on the
  right, a cap with a rolled brim, a fallen point with a bell, and a feather. Coat of tufts, ringed naked tail down over the cheese.
- Townsfolk: a line of dancers with round eyes, hands on the shoulders of the one ahead. A goodwife in a bonnet, a baker, the mayor in top
  hat and chain with a foot on the curb already, and in the drain to the chest a man in a nightcap, arms up.
- Base: cobblestones, the curb of the drain, its cover beside it, a slipper someone has lost.

The rat is shown well over life size so that it prints, the people far below theirs.
The Giant Rat is in `rat.py`.

Statistics: name, size and hit points (HP 1) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Rat", "diam": 25.0, "size": "S", "height": 15.1, "color": (134, 116, 100)}
TAGS = {"category": "monster", "race": "rat", "creature_type": "beast", "role": "piper", "armor": "none",
        "weapons": ["bite"], "gear": ["pipe", "pied cape", "feathered cap", "wheel of cheese"],
        "features": ["fur", "naked tail", "dancing townsfolk", "open drain", "cheese"],
        "pose": "standing on a wheel of cheese and playing the pipe while the townsfolk dance into the drain"}
INFO = {}


def build():
    return rustmodel.build("rat", INFO)  # dnd-models/src/models/rat.rs


def measure_height(m):
    """Crown of the head above the base top (the cap and its feather are higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rat_piper.py",
#  "items": [
#   {"id": "detail:rat", "name": "Rat", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.1, "hp": 1, "armor_class": 10, "challenge": 0.0, "stat_block": "Rat (SRD 5.1)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["ruins", "sewer", "swamp", "urban"],
#     "features": ["cheese", "dancing townsfolk", "fur", "naked tail", "open drain"],
#     "gear": ["feathered cap", "pied cape", "pipe", "wheel of cheese"],
#     "pose": ["standing on a wheel of cheese and playing the pipe while the townsfolk dance into the drain"],
#     "race": ["rat"],
#     "role": ["piper"],
#     "weapons": ["bite"]}}
#  ]}
# ///
