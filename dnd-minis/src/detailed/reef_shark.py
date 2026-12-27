"""Reef Shark, Medium, 25 mm base, under water: the shark banks over a coral head in a tight turn, its jaws clamped on
a pirate's peg leg with a torn strap. The body is one form along a curved backbone: broad flat snout, gums and teeth in
an open jaw, orbits with slit pupils, nostrils, five gill slits, rough dark back over a smooth belly, keels before the
tail. Fins are airfoil plates: sickle pectorals, a dorsal with an old bite out of it, a tail fin with a long notched
upper lobe. Three scars on the right flank, a remora on the left.
Reef: a brain coral on undercut rock carries the shark; table coral, staghorn, a sea fan, tube sponges, a starfish and an
anemone with its clownfish. The pirate's cutlass stands in the rippled sand, and a small octopus has moved in under his
tricorn with an arm round his coins. FDM has fewer teeth and tentacles, thicker fins and smooth staghorn.
Engraved HP 22 (SRD 5.1 Reef Shark).

Conventions: millimetres, Z up, the shark faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Reef Shark", "diam": 25.0, "size": "M", "height": 15.6, "color": (128, 138, 148)}
TAGS = {"category": "monster", "race": "reef shark", "creature_type": "beast", "role": "predator",
        "weapons": ["bite"], "gear": ["peg leg", "tricorn", "cutlass", "coins"], "armor": "none",
        "features": ["fins", "teeth", "gill slits", "scars", "remora", "coral", "octopus", "clownfish", "anemone", "starfish"],
        "pose": "banking over a coral head, a peg leg in its jaws"}
INFO = {}


def build():
    return rustmodel.build("reef_shark", INFO)  # dnd-models/src/models/reef_shark.rs


def measure_height(m):
    """Top of the snout above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/reef_shark.py",
#  "items": [
#   {"id": "detail:reef_shark", "name": "Reef Shark", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.6, "preview": "dnd-minis/previews/detail/reef_shark.jpg", "hp": 22, "armor_class": 12, "challenge": 0.5, "stat_block": "Reef Shark (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["water"],
#     "features": ["anemone", "clownfish", "coral", "fins", "gill slits", "octopus", "remora", "scars", "starfish", "teeth"],
#     "gear": ["coins", "cutlass", "peg leg", "tricorn"],
#     "pose": ["banking over a coral head, a peg leg in its jaws"],
#     "race": ["reef shark"],
#     "role": ["predator"],
#     "weapons": ["bite"]}}
#  ]}
# ///
