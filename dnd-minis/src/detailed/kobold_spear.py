"""Kobold (spear) (#54), Small, 25 mm base: a kobold on guard in a crouch, knees bent over its digitigrade
feet and torso pitched forward, counterbalanced by its tail lying along the base; head up on a short
S-curved neck and turned a little to its left. The right hand grips a forged spear planted upright beside
it (leaf blade with a midrib, socket, rawhide lashing, a crooked shaft with grain and knots, a bone
fetish); the left claw is raised in front of the chest, fingers splayed and hooked. A necklace of fangs,
a ragged hide loincloth on a rope belt and a hide wrap on the spear arm. Body, head, scales, claws and
tail from the shared kobold kit (`kobold.py`). Earth base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kobold (spear)", "diam": 25.0, "size": "S", "height": 18.0, "color": (150, 96, 70)}
TAGS = {"category": "monster", "race": "kobold", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["spear"], "gear": ["necklace", "rope belt", "bone fetish"], "armor": "none",
        "features": ["loincloth", "scales", "claws", "tail", "digitigrade", "horns", "spines"], "pose": "guard stance"}
INFO = {}


def build():
    return rustmodel.build("kobold_spear", INFO)  # dnd-models/src/models/kobold_spear.rs


def measure_height(m):
    """Crown of the head (horns excluded) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kobold_spear.py",
#  "items": [
#   {"id": "detail:kobold_spear", "name": "Kobold (spear)", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/kobold_spear.jpg", "hp": 5, "armor_class": 12, "challenge": 0.125, "stat_block": "Kobold (SRD 5.1)", "engraved": "HP 5 (Kobold)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "horns", "loincloth", "scales", "spines", "tail"],
#     "gear": ["bone fetish", "necklace", "rope belt"],
#     "origin": ["germanic"],
#     "pose": ["guard stance"],
#     "race": ["kobold"],
#     "role": ["warrior"],
#     "weapons": ["spear"]}}
#  ]}
# ///
