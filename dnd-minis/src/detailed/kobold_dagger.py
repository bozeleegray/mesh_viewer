"""Kobold (dagger) (#55), Small, 25 mm base: a kobold in a crouched lunge, left foot driven forward and the
right leg pushing off behind, body low and leaning in, a crude notched dagger thrust forward and up in the
right hand and a second held reversed, tip down, in the left. Ragged loincloth on a rope belt and a
cross-body strap with a sheath at the hip. Digitigrade legs with clawed toes and dewclaws, and a long tail
stretched back for balance with its tip on the base. Head, scales, claws and tail from the shared kobold
kit (`kobold.py`). Earth base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kobold (dagger)", "diam": 25.0, "size": "S", "height": 18.0, "color": (128, 104, 78)}
TAGS = {"category": "monster", "race": "kobold", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["dagger"], "gear": ["rope belt", "sheath"], "armor": "none", "features": ["loincloth", "scales",
        "claws", "tail", "digitigrade", "horns", "spines"], "pose": "lunging"}
INFO = {}


def build():
    return rustmodel.build("kobold_dagger", INFO)  # dnd-models/src/models/kobold_dagger.rs


def measure_height(m):
    """Crown of the head (horns excluded) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kobold_dagger.py",
#  "items": [
#   {"id": "detail:kobold_dagger", "name": "Kobold (dagger)", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/kobold_dagger.jpg", "hp": 5, "armor_class": 12, "challenge": 0.125, "stat_block": "Kobold (SRD 5.1)", "engraved": "HP 5 (Kobold)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "horns", "loincloth", "scales", "spines", "tail"],
#     "gear": ["rope belt", "sheath"],
#     "origin": ["germanic"],
#     "pose": ["lunging"],
#     "race": ["kobold"],
#     "role": ["warrior"],
#     "weapons": ["dagger"]}}
#  ]}
# ///
