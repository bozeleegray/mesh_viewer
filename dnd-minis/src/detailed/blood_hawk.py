"""Blood Hawk (#1090), Small beast on a 25 mm base: a red hawk that lands screaming on a fallen knight's great helm, wings thrown up and
back. The last defender of the helm is a mouse with a darning needle for a sword and a coat button for a shield.

- Hawk: bill wide open, tongue out, heavy brows, hackles on end; fingered, barred flight feathers under three rows of coverts on
  both faces of the wing; a barred tail spread behind the helm; streaks down the breast, feathered thighs, scaled shanks, talons
  hooked over the rim.
- Helm: sunk in the mud, with a brow band and eye slits, a front bar, breaths in the shape of a cross, rivets, a mace dent and claw
  marks.
- Mouse: seen from behind, the button with its four holes on its back, the needle raised against the hawk.
- Ground: trampled mud, two spent arrows, a lost feather, stones, grass.

The mouse is shown well over life size so that it prints.

Statistics: name, size and hit points (HP 7) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Blood Hawk", "diam": 25.0, "size": "S", "height": 19.6, "color": (142, 44, 34)}
TAGS = {"category": "monster", "race": "blood hawk", "creature_type": "beast", "role": "beast", "armor": "none",
        "weapons": ["beak", "talons"], "gear": [],
        "features": ["feathered wings", "hooked beak", "raised hackles", "talons", "great helm", "mouse", "arrows"],
        "pose": "landing on a fallen knight's helm, wings thrown up, screaming at a mouse"}
INFO = {}


def build():
    return rustmodel.build("blood_hawk", INFO)  # dnd-models/src/models/blood_hawk.rs


def measure_height(m):
    """Crown of the head above the base top (wings and hackles excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blood_hawk.py",
#  "items": [
#   {"id": "detail:blood_hawk", "name": "Blood Hawk", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.6, "hp": 7, "armor_class": 12, "challenge": 0.125, "stat_block": "Blood Hawk (SRD 5.1)", "engraved": "HP 7",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "coast", "forest", "grassland", "hills", "mountain"],
#     "features": ["arrows", "feathered wings", "great helm", "hooked beak", "mouse", "raised hackles", "talons"],
#     "pose": ["landing on a fallen knight's helm, wings thrown up, screaming at a mouse"],
#     "race": ["blood hawk"],
#     "role": ["beast"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
