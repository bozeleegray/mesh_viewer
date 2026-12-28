"""Tenome, Medium, 25 mm base: the hand-eyes of Japanese folklore, the ghost of a blind man robbed and murdered in a field,
who hunts at night for his killers. His face has no eyes; an eye has opened in the palm of each hand.

Second detail pass, sculpted from scratch:
- Pose: he has heard you. A long, low lunge out of the pampas grass, one palm thrust at the viewer and the other flung up
  to look over the plumes, the blind face stretched forward in a howl.
- Hands: oversized and long-fingered, with a bulging eye between heavy lids in each palm.
- Head: bald and wrinkled, skin grown over the sockets, hollow cheeks, a hooked nose, stumps of teeth, a wisp of beard.
- Dress: a torn robe fallen off one shoulder over his ribs, knotted rope sash, sleeves and tails streaming in the wind.
- Base: a night field: pampas bent by the wind, and the scene of the murder: his snapped staff, a skull in the grass and
  the emptied purse with its square-holed coins.
In FDM the fingers and grass are thicker and fewer, and the teeth, wrinkles and the tassels of the plumes are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Tenome", "diam": 25.0, "size": "M", "height": 19.4, "color": (176, 166, 150)}
TAGS = {"category": "monster", "race": "tenome", "creature_type": "undead", "role": "avenger",
        "weapons": [], "gear": ["broken staff", "purse"], "armor": "none",
        "features": ["eyes in the palms", "eyeless face", "gaunt", "tattered robe"],
        "pose": "lunging out of the pampas grass, one palm thrust forward and one raised to see"}
INFO = {}


def build():
    return rustmodel.build("tenome", INFO)  # dnd-models/src/models/tenome.rs


def measure_height(m):
    """Crown of the head above the base top (raised hand excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tenome.py",
#  "items": [
#   {"id": "detail:tenome", "name": "Tenome", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.4, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland"],
#     "features": ["eyeless face", "eyes in the palms", "gaunt", "tattered robe"],
#     "gear": ["broken staff", "purse"],
#     "origin": ["japanese"],
#     "pose": ["lunging out of the pampas grass, one palm thrust forward and one raised to see"],
#     "race": ["tenome"],
#     "role": ["avenger"]}}
#  ]}
# ///
