"""Werebear (hybrid form), Medium, 25 mm base: a towering, shaggy man-bear rearing up on a mossy forest
floor, both clawed paws raised and spread, its jaws open in a roar, a woodsman's rope belt still cinched
round its gut and a broken axe-haft stuck in the ground at its feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), heavy and broad: a deep
chest, a big shoulder hump, a pot belly, thick shaggy arms and legs. Paws: broad padded hands with five
long hooked claws each. Feet: wide plantigrade bear feet with toe pads and claws. Head: a broad, round
bear skull with a short heavy muzzle, a wet nose, small round ears, a heavy brow and an open roaring jaw
with fangs. Coat: shaggy fur tufts down the back, shoulders and forearms, with coarse noise over all.
Clothes: a rope belt.

Base (forest): moss, pine cones, a fallen log and a broken axe haft.

Engraved HP 135 (SRD 5.1 Werebear).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Werebear", "diam": 25.0, "size": "M", "height": 26.0, "color": (110, 84, 62)}
TAGS = {"category": "monster", "race": "werebear", "creature_type": "humanoid", "role": "brute",
        "weapons": ["claws", "bite"], "gear": ["rope belt"], "armor": "none",
        "features": ["bear head", "claws", "shaggy fur", "lycanthrope"], "pose": "rearing, roaring, claws raised"}
INFO = {}


def build():
    return rustmodel.build("werebear", INFO)  # dnd-models/src/models/werebear.rs


def measure_height(m):
    """Top of the head above the base top (raised paws excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/werebear.py",
#  "items": [
#   {"id": "detail:werebear", "name": "Werebear", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/werebear.jpg", "hp": 135, "armor_class": 11, "challenge": 5.0, "stat_block": "Werebear (SRD 5.1)", "engraved": "HP 135",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "feywild", "forest", "hills", "mountain", "shadowfell", "urban"],
#     "features": ["bear head", "claws", "lycanthrope", "shaggy fur"],
#     "gear": ["rope belt"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["rearing, roaring, claws raised"],
#     "race": ["werebear"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
