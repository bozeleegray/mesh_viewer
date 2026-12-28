"""Archelon (#1091), Huge, on the 50 mm Large base: a giant sea turtle gliding low over a reef with an ammonite cracking in its beak.

The left flipper sweeps down onto a coral head and the right one is lifted for the next stroke, so the body banks. The shell is not
plated: the ribs stand out as struts under a sunken, leathery skin, with a knobbed keel down the middle and a scalloped rim. The
skull is long and narrow, with a hooked beak like a bird of prey's.

Name, size and hit points: SRD 5.2 (CC-BY-4.0). The build follows published descriptions of the fossil animal: a hooked beak, no hard
shell (as in the living leatherback) and a diet that probably held crustaceans and molluscs. Original sculpt.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Archelon", "diam": 50.0, "size": "L", "height": 22.0, "color": (112, 134, 128)}
TAGS = {"category": "monster", "race": "archelon", "creature_type": "beast", "role": "animal", "weapons": [], "gear": [], "armor": "none",
        "features": ["hooked beak", "leathery shell", "flippers", "ammonite", "coral reef", "barnacles", "kelp"],
        "pose": "gliding over a reef in a banked turn, an ammonite cracking in its beak"}
INFO = {}


def build():
    return rustmodel.build("archelon", INFO)  # dnd-models/src/models/archelon.rs


def measure_height(m):
    """Highest point of the animal above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/archelon.py",
#  "items": [
#   {"id": "detail:archelon", "name": "Archelon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "hp": 90, "armor_class": 17, "challenge": 4.0, "stat_block": "Archelon (SRD 5.2)", "engraved": "HP 90",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "water"],
#     "features": ["ammonite", "barnacles", "coral reef", "flippers", "hooked beak", "kelp", "leathery shell"],
#     "pose": ["gliding over a reef in a banked turn, an ammonite cracking in its beak"],
#     "race": ["archelon"],
#     "role": ["animal"]}}
#  ]}
# ///
