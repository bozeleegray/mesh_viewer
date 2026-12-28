"""Kusarikku (bull-man), Medium, 25 mm base: the bull-man of Mesopotamian myth, a protective spirit of doorways, locked
in the lion contest that Akkadian cylinder seals show him in.

Detail pass, sculpted from scratch:
- Pose: braced on his bull's legs against a lion that has reared up at him. His left hand is clenched in the mane under its
  jaw and forces the head back; his right has caught its foreleg by the wrist. As on the seals, his face is turned to the viewer.
- Bull-man: a man's muscled trunk and arms on shaggy bull's haunches with high hocks and cloven hooves; crescent horns,
  bull's ears, a squared beard in rows of ringlets, three curls of hair at each side of the face, a triple belt, arm rings
  and bracelets, and a lashing tail.
- Lion: roaring, with a mane of separate locks, ribs, spread claws and a tufted tail; one forepaw is hooked over his shoulder.
- Base: temple paving with a threshold of carved rosettes, his snapped lance and a toppled offering jar spilling grain.
In FDM the locks, fingers, horns and tails are thicker, the curls fewer, and the grain is a plain heap.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Kusarikku", "diam": 25.0, "size": "M", "height": 25.0, "color": (206, 166, 122)}
TAGS = {"category": "monster", "race": "kusarikku", "creature_type": "celestial", "role": "guardian",
        "weapons": ["lance"], "gear": ["belt", "bracelets", "broken lance", "offering jar"], "armor": "none",
        "features": ["bull horns", "bull ears", "bull legs", "hooves", "tail", "beard", "lion"],
        "pose": "wrestling a rearing lion, one hand at its throat"}
INFO = {}


def build():
    return rustmodel.build("kusarikku", INFO)  # dnd-models/src/models/kusarikku.rs


def measure_height(m):
    """Top of the head above the base top (horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kusarikku.py",
#  "items": [
#   {"id": "detail:kusarikku", "name": "Kusarikku", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/kusarikku.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "urban"],
#     "features": ["beard", "bull ears", "bull horns", "bull legs", "hooves", "lion", "tail"],
#     "gear": ["belt", "bracelets", "broken lance", "offering jar"],
#     "origin": ["mesopotamian"],
#     "pose": ["wrestling a rearing lion, one hand at its throat"],
#     "race": ["kusarikku"],
#     "role": ["guardian"],
#     "weapons": ["lance"]}}
#  ]}
# ///
