"""Satori, Medium, 25 mm base: the mind-reading ape of the mountains of Hida and Mino in Japanese folklore. It comes to a
woodcutter's fire, says each of his thoughts aloud before he can, and mocks him for them, until something nobody had
thought of happens: the branch he is bending over the fire slips and whips it in the face, and it runs from people whose
hands do things their minds never planned.

Second detail pass, sculpted from scratch:
- Pose: squatting on the woodcutter's felled log, toes hooked over its edge, one hand arched over its head to tap the
  temple with a finger; the other long arm points straight at whoever is thinking.
- Head: a macaque's bare, heart-shaped face with a heavy brow, one side cocked, wide eyes, a flat nose, round ears and a
  broad, toothy grin with folds up the cheeks; crest swept back, ruff and beard.
- Body: bare chest, belly, palms and soles; overlapping locks down the back, arms, flanks and legs.
- Base: the log with furrowed bark, growth rings and a hatchet bitten into it; a fire in a ring of stones; a branch bent
  over the fire that has just slipped and is springing up at the ape; a finished snowshoe; a roped bundle of split wood;
  maple leaves.
In FDM the locks are fewer and thicker, the bark is shallower, and the cheek folds and small creases are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Satori", "diam": 25.0, "size": "M", "height": 22.8, "color": (150, 118, 88)}
TAGS = {"category": "monster", "race": "satori", "creature_type": "fey", "role": "mind reader",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["shaggy ape", "knowing grin", "reads thoughts", "felled log", "campfire", "hatchet", "snowshoe"],
        "pose": "squatting on a felled log, tapping its temple and pointing at the viewer"}
INFO = {}


def build():
    return rustmodel.build("satori", INFO)  # dnd-models/src/models/satori.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/satori.py",
#  "items": [
#   {"id": "detail:satori", "name": "Satori", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.8, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "mountain"],
#     "features": ["campfire", "felled log", "hatchet", "knowing grin", "reads thoughts", "shaggy ape", "snowshoe"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a felled log, tapping its temple and pointing at the viewer"],
#     "race": ["satori"],
#     "role": ["mind reader"]}}
#  ]}
# ///
