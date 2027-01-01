"""Wampus Cat (#2583), Large, 50 mm base: the great cat of Appalachian legend, with its origins in Cherokee stories,
dark of fur and with glowing eyes. Some count four legs, some six; this one has six. Its howl sounds like a scream,
and when dogs or livestock are found dead, it gets the blame. It prowls over a fallen trunk in the swamp and screams;
the hen beside the trunk keeps silent.

Long body with six legs and a coat of fur, head with wide-open jaws, tail held high. Base: swamp soil with a fallen
trunk, a stump, reeds and the hen.

FDM: fewer tufts and toes, thicker claws and fangs.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used
as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Wampus Cat", "diam": 50.0, "size": "L", "height": 35.5, "color": (58, 54, 60)}
TAGS = {"category": "monster",
        "race": "wampus cat",
        "creature_type": "monstrosity",
        "role": "stalker",
        "weapons": ["claws", "bite"],
        "gear": [],
        "armor": "none",
        "features": ["six legs", "dark fur", "screaming", "hiding hen", "fallen trunk"],
        "pose": "prowling over a fallen trunk, screaming"}
INFO = {}


def build():
    return rustmodel.build("wampus_cat", INFO)  # dnd-models/src/models/wampus_cat.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wampus_cat.py",
#  "items": [
#   {"id": "detail:wampus_cat", "name": "Wampus Cat", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 35.5, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "hills", "swamp"],
#     "features": ["dark fur", "fallen trunk", "hiding hen", "screaming", "six legs"],
#     "origin": ["native american"],
#     "pose": ["prowling over a fallen trunk, screaming"],
#     "race": ["wampus cat"],
#     "role": ["stalker"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
