"""Plesiosaurus (#1091), Large, 50 mm base: a long-necked sea reptile bursting up under a fishing skiff.

Detail pass, sculpted from scratch:
- Pose: it breaches almost upright, both fore flippers flung wide, the neck looped high over the wreck and the head
  driving down with its jaws agape. The fisherman, thrown back on the thwart, rams his oar down its throat.
- Animal: a broad barrel with ribs under the hide and rows of belly folds, wing-shaped flippers with the finger bones
  showing, a tapering neck with creases gathered in its bends, a flat skull with splayed interlocking fangs, a palate and
  a tongue, a rhomboid tail fin. A whaler's harpoon stands in its back, trailing its line, among barnacles and old scars.
- Skiff: clinker planking with ribs, thwart, rail and stem; the planks end in splinters where the animal came through.
- Sea: a crown of water thrown up round the body, water pouring off the flippers (these ropes also carry them), and the
  wreckage: the stern board, a keg, and the net with its corks and catch.
In FDM the fangs, water and planking are thicker and fewer, and the net is coarser.

Statistics: name, size and hit points (HP 68) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Plesiosaurus", "diam": 50.0, "size": "L", "height": 36.5, "color": (92, 122, 132)}
TAGS = {"category": "monster", "race": "plesiosaurus", "creature_type": "beast", "role": "sea hunter",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["marine reptile", "long neck", "flippers", "needle teeth", "tail", "waves", "broken boat", "fisherman",
                     "harpoon", "fishing net", "barnacles"],
        "pose": "breaching through a fishing skiff, neck looped overhead, biting at the fisherman's oar"}
INFO = {}


def build():
    return rustmodel.build("plesiosaurus", INFO)  # dnd-models/src/models/plesiosaurus.rs


def measure_height(m):
    """Top of the neck's arch above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/plesiosaurus.py",
#  "items": [
#   {"id": "detail:plesiosaurus", "name": "Plesiosaurus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.5, "preview": "dnd-minis/previews/detail/plesiosaurus.jpg", "hp": 68, "armor_class": 13, "challenge": 2.0, "stat_block": "Plesiosaurus (SRD 5.1)", "engraved": "HP 68",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "water"],
#     "features": ["barnacles", "broken boat", "fisherman", "fishing net", "flippers", "harpoon", "long neck", "marine reptile", "needle teeth", "tail", "waves"],
#     "pose": ["breaching through a fishing skiff, neck looped overhead, biting at the fisherman's oar"],
#     "race": ["plesiosaurus"],
#     "role": ["sea hunter"],
#     "weapons": ["bite"]}}
#  ]}
# ///
