"""Gulon (#2685), Medium, 25 mm base: the glutton (jerff, Vielfrass) of Olaus Magnus' history of the northern peoples, 1555. It eats
until its belly is tight as a drum and then squeezes between two trees to make room for more. This time it is stuck.

- Gulon: a cat's face with tufted ears, long shaggy hair, sharp claws, a fox's tail straight up. The belly bulges behind the trees,
  the chest before them. Cheeks still full, tongue out, a napkin knotted round its neck.
- One forepaw pushes against a tree, the other claws furrows in the ground just short of the last pie.
- A mouse sits on the pie and holds up a piece of the crust.
- Two birches, bowed apart: one with leaves, one broken off. The owl on the broken one covers its eyes with its wings, but peeks.
- Base: forest floor, a stack of plates licked clean, bones, a tipped tankard, stones, grass, leaves.

FDM: thicker claws, leaves, locks and tips, fewer locks, larger pupils and grooves.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up; the beast looks toward -X and -Y.
"""
from detailkit import rustmodel

META = {"name": "Gulon", "diam": 25.0, "size": "M", "height": 22.9, "color": (122, 84, 54)}
TAGS = {"category": "monster", "race": "gulon", "creature_type": "monstrosity", "role": "glutton", "armor": "none",
        "weapons": ["claws", "bite"], "gear": ["napkin", "pie", "plates", "tankard"],
        "features": ["round belly", "shaggy fur", "tufted ears", "fox tail", "birches", "mouse", "owl"],
        "pose": "stuck between two trees, reaching for the last pie"}
INFO = {}


def build():
    return rustmodel.build("gulon", INFO)  # dnd-models/src/models/gulon.rs


def measure_height(m):
    """Top of the highest leaf above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gulon.py",
#  "items": [
#   {"id": "detail:gulon", "name": "Gulon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.9, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["arctic", "forest", "mountain"],
#     "features": ["birches", "fox tail", "mouse", "owl", "round belly", "shaggy fur", "tufted ears"],
#     "gear": ["napkin", "pie", "plates", "tankard"],
#     "origin": ["norse"],
#     "pose": ["stuck between two trees, reaching for the last pie"],
#     "race": ["gulon"],
#     "role": ["glutton"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
