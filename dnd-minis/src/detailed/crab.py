"""Crab (#1093), Tiny beast on a 25 mm base: a ghost crab that has made the skull of a drowned pirate its castle. It threatens all
comers with the pirate's own dagger in the big right claw and holds up a gold coin in the left. Under its nose a smaller crab is
making off with another coin. A feather stuck in the sand is all that is left of the last gull that came to look.

- Crab: a boxy shell with grooves and grains, eyes on tall stalks, four pairs of jointed legs that clasp the braincase.
- Skull: upper teeth in the sand, a patch over the left eye with its strap, a crack, barnacles on the back of the head.
- Ground: rippled sand drifted against the skull, a stack of coins and loose ones, a scallop shell, pebbles.

The crabs are shown well over life size next to the skull so that their legs print.

Statistics: name, size and hit points (HP 2) from the SRD 5.1 (Wizards of the Coast, CC-BY-4.0); the SRD 5.2 gives 3. The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Crab", "diam": 25.0, "size": "S", "height": 12.7, "color": (222, 178, 128)}
TAGS = {"category": "monster", "race": "crab", "creature_type": "beast", "role": "vermin", "armor": "none",
        "weapons": ["pincers", "dagger"], "gear": ["pirate skull", "eye patch", "coins", "feather", "scallop shell"],
        "features": ["pincers", "shell", "eight legs", "stalked eyes", "skull", "small crab"],
        "pose": "standing on a pirate's skull, a dagger raised in one claw and a gold coin in the other"}
INFO = {}


def build():
    return rustmodel.build("crab", INFO)  # dnd-models/src/models/crab.rs


def measure_height(m):
    """Top of the shell above the base top (eyes, coin and dagger are higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/crab.py",
#  "items": [
#   {"id": "detail:crab", "name": "Crab", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.7, "hp": 2, "armor_class": 11, "challenge": 0.0, "stat_block": "Crab (SRD 5.1)", "engraved": "HP 2",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "water"],
#     "features": ["eight legs", "pincers", "shell", "skull", "small crab", "stalked eyes"],
#     "gear": ["coins", "eye patch", "feather", "pirate skull", "scallop shell"],
#     "pose": ["standing on a pirate's skull, a dagger raised in one claw and a gold coin in the other"],
#     "race": ["crab"],
#     "role": ["vermin"],
#     "weapons": ["dagger", "pincers"]}}
#  ]}
# ///
