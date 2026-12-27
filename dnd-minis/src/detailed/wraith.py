"""Wraith, Medium, 25 mm base: a malevolent undead shade drifting over a barrow floor, its hooded,
armoured upper body solid, its lower body unravelling into loose, tattered ribbons of shadow streaming
back as it moves, a notched longsword levelled at the viewer in the right hand, the left claw reaching
out to drain life.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`) with no legs: below the waist a
twisting trunk of shadow runs down to a pool on the floor, and nine flat, flame-like ribbons stream back
from the waist (three reach the floor and carry the figure; six end in free flickering tips).
Hood: a draped cloth shell with an irregular opening (three overlapping cuts), a sagging brow, folds
from the crown down the back and at the cheeks, and a deep void holding a skull's suggestion (`parts.
skull_ops`, with jaw) whose orbits hold burning eyes with licks of flame. Rusted, battered pauldrons:
three overlapping lames with raised rims, rivets, dents, rust pitting and a bite out of the rim. A mail
hauberk of staggered domed links over the chest and belly, a ragged mantle, tattered sleeves, a bony
clawed left hand (`ghoul._hand`). Sword: `parts.sword_ops` hilt on a crisp diamond-section blade with
flat edge bands, a straight taper to the point, and notches.

Base (flagstone): a barrow mound rising behind, kerbed with weathered leaning stones and studded with
turf; a broken grave slab; grave goods: a toppled urn spilling coins, a rusted helm with a nasal, a
broken dagger, a torc, a skull and scattered bones.

Engraved HP 67 (SRD 5.1 Wraith).

Conventions: millimetres, Z up, the wraith faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Wraith", "diam": 25.0, "size": "M", "height": 25.0, "color": (70, 70, 84)}
TAGS = {"category": "monster", "race": "wraith", "creature_type": "undead", "role": "soldier",
        "weapons": ["longsword", "life drain"], "gear": ["longsword", "pauldrons", "hood", "grave goods"], "armor": "mail",
        "features": ["hood", "burning eyes", "shadow wisps", "tatters", "claws"], "pose": "drifting, sword levelled"}
INFO = {}


def build():
    return rustmodel.build("wraith", INFO)  # dnd-models/src/models/wraith.rs


def measure_height(m):
    """Top of the cowl above the base top (sword excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wraith.py",
#  "items": [
#   {"id": "detail:wraith", "name": "Wraith", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/wraith.jpg", "hp": 67, "armor_class": 13, "challenge": 5.0, "stat_block": "Wraith (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["underdark"],
#     "features": ["burning eyes", "claws", "hood", "shadow wisps", "tatters"],
#     "gear": ["grave goods", "hood", "longsword", "pauldrons"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["drifting, sword levelled"],
#     "race": ["wraith"],
#     "resistance": ["acid", "bludgeoning", "cold", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["soldier"],
#     "weapons": ["life drain", "longsword"]}}
#  ]}
# ///
