"""Kuchisake-onna, Medium, 25 mm base: the slit-mouthed woman of Japanese urban legend, the ghost of a woman whose mouth was
cut from ear to ear. She stops people walking home alone, asks from behind a mask "Am I pretty?", and then takes it off.

Second detail pass, sculpted from scratch:
- Pose: the second question, "Even like this?" She steps off the kerb at the viewer, head on one side, pulling the mask
  away from her face by its loop with one hand, a huge pair of tailor's shears opening over her shoulder in the other.
- Face: wide staring eyes under a straight fringe, and a gash of a grin that runs up the cheeks to the ears, with two rows
  of teeth and peeled lips.
- Hair and dress: long hair and the skirts of a belted trench coat torn sideways by the same gust; storm flap, epaulettes,
  turned-up collar, buttons, a buckled belt with a loose end, bare legs and court shoes.
- Base: a street corner at dusk: kerb and paving slabs, a gutter grating, the iron lamp, and what the last child dropped:
  a school satchel, a shoe, and the hard candies that are said to buy the time to run.
In FDM the fingers, locks and blades are thicker, the grin has fewer teeth, and the stitching is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Kuchisake-onna", "diam": 25.0, "size": "M", "height": 21.9, "color": (150, 130, 120)}
TAGS = {"category": "monster", "race": "kuchisake_onna", "creature_type": "undead", "role": "vengeful ghost",
        "weapons": ["shears"], "gear": ["surgical mask"], "armor": "none",
        "features": ["slit mouth", "long coat", "long black hair"],
        "pose": "stepping off the kerb, pulling her mask away, shears raised"}
INFO = {}


def build():
    return rustmodel.build("kuchisake_onna", INFO)  # dnd-models/src/models/kuchisake_onna.rs


def measure_height(m):
    """Crown of the head above the base top (shears and lamp excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kuchisake_onna.py",
#  "items": [
#   {"id": "detail:kuchisake_onna", "name": "Kuchisake-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.9, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["long black hair", "long coat", "slit mouth"],
#     "gear": ["surgical mask"],
#     "origin": ["japanese"],
#     "pose": ["stepping off the kerb, pulling her mask away, shears raised"],
#     "race": ["kuchisake_onna"],
#     "role": ["vengeful ghost"],
#     "weapons": ["shears"]}}
#  ]}
# ///
