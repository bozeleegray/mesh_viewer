"""Bat (#1089), Tiny beast on a 25 mm base: laundry day. A small vampire count has mistaken the bat for his black cape, washed it and
pegged it out to dry.

- Bat: hangs from the line by both wrists and the right ear, wings spread, toes still in the tub. Eyes half shut, mouth turned down with
  the fangs out, suds on its head, the left ear drooping. Wet coat in hanging points; membranes in soft folds over the finger bones, a
  drop at each tip, a sewn patch on the left wing.
- Count: shirtsleeves, bow tie, apron, hair with a widow's peak; a scrubbing brush in one hand, the other presents his work.
- Next in line: a second bat, wide-eyed, its thumbs on the rim of the wicker basket.
- Base: earth, two forked posts with the line wound round them, dolly pegs, a hooped tub running over with suds, a sock, a cake of soap,
  grass.

The bats are shown well over life size so that they print, the count far below his.

Statistics: name, size and hit points (HP 1) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bat", "diam": 25.0, "size": "S", "height": 15.6, "color": (92, 78, 84)}
TAGS = {"category": "monster", "race": "bat", "creature_type": "beast", "role": "animal", "armor": "none",
        "weapons": ["bite"], "gear": ["washing line", "clothes pegs", "washtub", "laundry basket"],
        "features": ["wings", "fur", "big ears", "soap suds", "vampire count in an apron", "second bat in a basket"],
        "pose": "pegged to a washing line by its wrists and one ear, wings spread to dry"}
INFO = {}


def build():
    return rustmodel.build("bat", INFO)  # dnd-models/src/models/bat.rs


def measure_height(m):
    """Crown of the head above the base top (suds, line and posts are higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bat.py",
#  "items": [
#   {"id": "detail:bat", "name": "Bat", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.6, "hp": 1, "armor_class": 12, "challenge": 0.0, "stat_block": "Bat (SRD 5.1)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "ruins", "urban"],
#     "features": ["big ears", "fur", "second bat in a basket", "soap suds", "vampire count in an apron", "wings"],
#     "gear": ["clothes pegs", "laundry basket", "washing line", "washtub"],
#     "pose": ["pegged to a washing line by its wrists and one ear, wings spread to dry"],
#     "race": ["bat"],
#     "role": ["animal"],
#     "weapons": ["bite"]}}
#  ]}
# ///
