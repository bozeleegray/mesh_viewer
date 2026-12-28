"""Modron Duodrone (#1067), Medium, 25 mm base: the second rank of the clockwork servants of Mechanus, an upright metal
box on two legs. It can carry out two orders at a time, so it does: it rings the hour with one hand and checks the day's
list with the other, one eye on each.

- Body: a riveted case in two halves with strapped edges; a brow plate with the two strokes of its rank, two eyes in
  bezels that look in different directions, a grille mouth and a pressure gauge.
- Back: a winding key between two fans of metal vanes.
- Limbs: the ball joints, banded tubes, toed feet and ringed fingers of the Monodrone (`modron_monodrone`), whose
  helpers are used here.
- Gear: a handbell held high, mouth up, clapper swinging; a list on a roller, ticked off line by line, that runs down
  to the floor and off across it.
- Ground: the gears of Mechanus, and the oil can for its joints.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a
reference; the box-shaped body, two arms, two legs and wings are the creature's general description.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Modron Duodrone", "diam": 25.0, "size": "M", "height": 22.4, "color": (172, 150, 104)}
TAGS = {"category": "monster", "race": "modron", "creature_type": "construct", "role": "second-ranking clockwork worker",
        "weapons": [], "gear": ["handbell", "scroll", "oil can"], "armor": "plate",
        "features": ["box-shaped body", "two eyes", "metal vane wings", "winding key", "pressure gauge", "rivets", "ball joints", "meshing gears"],
        "pose": "ringing a raised handbell while reading a long list, one eye on each"}


def build():
    return rustmodel.build("modron_duodrone")  # dnd-models/src/models/modron_duodrone.rs


def measure_height(m):
    """Knob on the lid above the base top (the bell and vanes excluded)."""
    return 22.4


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/modron_duodrone.py",
#  "items": [
#   {"id": "detail:modron_duodrone", "name": "Modron Duodrone", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.4, "preview": "dnd-minis/previews/detail/modron_duodrone.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["astral-plane", "laboratory"],
#     "features": ["ball joints", "box-shaped body", "meshing gears", "metal vane wings", "pressure gauge", "rivets", "two eyes", "winding key"],
#     "gear": ["handbell", "oil can", "scroll"],
#     "pose": ["ringing a raised handbell while reading a long list, one eye on each"],
#     "race": ["modron"],
#     "role": ["second-ranking clockwork worker"]}}
#  ]}
# ///
