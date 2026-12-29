"""Drop bear, Medium, 25 mm base: the predatory relative of the koala from contemporary Australian folklore, told
to frighten tourists: a beast with coarse orange fur and dark mottling that drops out of a tree onto its prey,
and that forks in the hair are said to keep off. It sits on a broken gum trunk after the meal, the claws of the
left hand over the edge, and picks its broad premolars with a fork.

- Heavy forearms, clawed hands and feet and a coarse coat; koala face with a large bare nose and round, tufted
  ears.
- Below lie the visitor's hat, with three forks still stuck in it, and a camera.

Base: a snapped gum trunk with strips of bark, claw marks and a leafy side shoot, on earth with gum leaves.

FDM: thicker tips, cords and teeth; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Drop bear", "diam": 25.0, "size": "M", "height": 26.3, "color": (186, 116, 62)}
TAGS = {"category": "monster",
        "race": "drop bear",
        "creature_type": "monstrosity",
        "role": "tree-dwelling ambush predator",
        "weapons": ["claws", "bite"],
        "gear": ["fork"],
        "armor": "none",
        "features": ["coarse fur", "tufted ears", "broad premolars", "gum tree", "slouch hat with forks", "camera"],
        "pose": "perched on a broken trunk, picking its teeth with a fork"}
INFO = {}


def build():
    return rustmodel.build("drop_bear", INFO)  # dnd-models/src/models/drop_bear.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/drop_bear.py",
#  "items": [
#   {"id": "detail:drop_bear", "name": "Drop bear", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.3, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "jungle"],
#     "features": ["broad premolars", "camera", "coarse fur", "gum tree", "slouch hat with forks", "tufted ears"],
#     "gear": ["fork"],
#     "origin": ["australian"],
#     "pose": ["perched on a broken trunk, picking its teeth with a fork"],
#     "race": ["drop bear"],
#     "role": ["tree-dwelling ambush predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
