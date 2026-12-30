"""Blemmyes (#2630), Medium, 25 mm base: the headless people of Greek and Roman writers (Herodotus, Pliny) and the medieval
travel books, who have their face in the chest. This one is trying on a hat.

- Blemmyes: bare trunk with big eyes, a broad nose, a waxed moustache, a grin with two teeth and a tuft on the chin; the left
  brow is raised. Baggy breeches with cuffs, a sash knotted on the left hip, shoes with turned-up toes, bracelets.
- A plumed hat on the shoulders, where a head would be; the left hand tips the brim.
- The right hand holds a round mirror with a rosette on its back; the eyes look into it.
- A cat sits in the open hatbox, eyes shut, paws over the edge. On the lid a mouse in an acorn cup looks up at the hat.
- Base: trodden soil, the knobbed club it has put down, stones and grass.

FDM: thicker brim, plume, mirror and tips, larger pupils and grooves.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Blemmyes", "diam": 25.0, "size": "M", "height": 28.3, "color": (188, 128, 92)}
TAGS = {"category": "monster", "race": "blemmyes", "creature_type": "humanoid", "role": "vain dresser", "armor": "none",
        "weapons": ["club"], "gear": ["plumed hat", "hand mirror", "hatbox", "sash"],
        "features": ["headless", "face in the chest", "moustache", "cat", "mouse", "acorn cup hat"],
        "pose": "tipping a hat on its shoulders and admiring itself in a hand mirror"}
INFO = {}


def build():
    return rustmodel.build("blemmyes", INFO)  # dnd-models/src/models/blemmyes.rs


def measure_height(m):
    """Top of the plume above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blemmyes.py",
#  "items": [
#   {"id": "detail:blemmyes", "name": "Blemmyes", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.3, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["desert", "grassland", "urban"],
#     "features": ["acorn cup hat", "cat", "face in the chest", "headless", "mouse", "moustache"],
#     "gear": ["hand mirror", "hatbox", "plumed hat", "sash"],
#     "origin": ["greek", "roman"],
#     "pose": ["tipping a hat on its shoulders and admiring itself in a hand mirror"],
#     "race": ["blemmyes"],
#     "role": ["vain dresser"],
#     "weapons": ["club"]}}
#  ]}
# ///
