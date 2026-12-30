"""Giant Squid (#1093), Huge, 50 mm base: gnomes went down in a diving bell to look at a giant squid. The squid has come to
look at gnomes.

Its eye is as large as their window. One of its long arms holds the chain, which no longer leads to the ship.

Eight arms with rows of suckers over the bell and the sand, two long arms with clubs, a spotted mantle with a leaf of fins at
its end; a riveted bell with a gnome at the window; sand in waves, stones, kelp, a starfish.

Size, hit points 120, armor class 12 and challenge 6 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Beak and tentacles are the attacks of the stat block; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Squid", "diam": 50.0, "size": "H", "height": 54.2, "color": (164, 84, 76)}
TAGS = {"category": "monster",
        "race": "giant squid",
        "creature_type": "beast",
        "role": "curious onlooker",
        "weapons": ["bite", "tentacles"],
        "gear": ["diving bell", "chain"],
        "armor": "none",
        "features": ["tentacles", "suckers", "fins", "large eyes", "gnome", "starfish", "kelp"],
        "pose": "wrapped round a diving bell, looking in at the window"}
INFO = {}


def build():
    return rustmodel.build("giant_squid", INFO)  # dnd-models/src/models/giant_squid.rs


def measure_height(m):
    """Tip of the mantle above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_squid.py",
#  "items": [
#   {"id": "detail:giant_squid", "name": "Giant Squid", "kind": "monster", "size": "H", "base_mm": 50.0, "height_mm": 54.2, "hp": 120, "armor_class": 12, "challenge": 6.0, "stat_block": "Giant Squid (Monster Manual 2024)", "engraved": "HP 120",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["ocean", "water"],
#     "features": ["fins", "gnome", "kelp", "large eyes", "starfish", "suckers", "tentacles"],
#     "gear": ["chain", "diving bell"],
#     "pose": ["wrapped round a diving bell, looking in at the window"],
#     "race": ["giant squid"],
#     "role": ["curious onlooker"],
#     "weapons": ["bite", "tentacles"]}}
#  ]}
# ///
