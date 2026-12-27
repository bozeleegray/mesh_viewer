"""Sprite, Tiny (on a 25 mm base), a fierce little fey warrior perched on the cap of a great spotted
toadstool, its shortbow drawn to the cheek with an arrow nocked, four dragonfly wings spread wide behind it,
a leaf cap on its head and a leaf tunic, a quiver of thorn-arrows on its back, in a ring of smaller
mushrooms on a mossy forest floor.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) at a small
scale: slimmer and longer-limbed, with the limbs still thick enough to print, standing braced on the
toadstool. The pose is solved twice so the draw hand lands at the cheek and the bow arm pushes out along
the aim. Bow: the Folk kit's strung shortbow (`folk.bow_ops`), nearly the sprite's height, drawn, with a
long thorn arrow and fletching. Wings: four dragonfly wings (`membrane_ops`) spread wide and nearly flat,
each with a leading vein, a middle longitudinal vein, cross veins dividing the panels and a pterostigma.
Face: long pointed ears, fierce brows slanting down to the nose, a gritted snarl. Clothes: a leaf cap with a
stem, a tunic of rows of pointed, ribbed leaves overlapping like scales, a belt and a quiver.

Base (earth): a mossy forest floor. The great toadstool has raised wart-spots on its cap (placed with
`bugbear.first_hit`), gills under the cap that hug its underside, and a frilly ring hanging in scallops on
its stem. Around it are a fairy ring of mushrooms of different kinds (round caps with rims, conical caps,
flat parasols with small companions), a tiny sword dropped at the toadstool's foot, dewdrops, an acorn
and a fern.

Engraved HP 2 (SRD 5.1 Sprite).

Conventions: millimetres, Z up, the sprite faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sprite", "diam": 25.0, "size": "S", "height": 12.0, "color": (120, 160, 100)}
TAGS = {"category": "monster", "race": "sprite", "creature_type": "fey", "role": "archer",
        "weapons": ["shortbow", "longsword"], "gear": ["shortbow", "quiver", "leaf cap"], "armor": "leather",
        "features": ["dragonfly wings", "pointed ears", "leaf clothes", "tiny"], "pose": "bow drawn on a toadstool"}
INFO = {}


def build():
    return rustmodel.build("sprite", INFO)  # dnd-models/src/models/sprite.rs


def measure_height(m):
    """Crown of the head above the base top (on its toadstool)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sprite.py",
#  "items": [
#   {"id": "detail:sprite", "name": "Sprite", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.0, "hp": 2, "armor_class": 15, "challenge": 0.25, "stat_block": "Sprite (SRD 5.1)", "engraved": "HP 2",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["fey"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest", "swamp"],
#     "features": ["dragonfly wings", "leaf clothes", "pointed ears", "tiny"],
#     "gear": ["leaf cap", "quiver", "shortbow"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["bow drawn on a toadstool"],
#     "race": ["sprite"],
#     "role": ["archer"],
#     "weapons": ["longsword", "shortbow"]}}
#  ]}
# ///
