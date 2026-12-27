"""Jersey Devil, Large, 50 mm base: the winged devil of the New Jersey Pine Barrens legend, shrieking
from a pine stump in the night. It has the long head of a horse with curled horns, great bat wings
half spread, clawed arms, goat legs on cloven hooves, and a long forked tail.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), lean and hunched, with
the Krampus's goat legs (digitigrade shanks to cloven hooves) and wiry fur. Wings from the Bone Devil
(`bone_devil._wing`: arm, finger bones and membranes, untorn). Head: a horse's long skull and muzzle,
flared nostrils, the jaw open in a shriek with blunt teeth and fangs, glowing eyes, pricked ears and
a pair of ram-curled horns. Hands: long, hooked claws (`ghoul._hand`). Tail: long and whip-thin,
ending in a forked tip.

Base (earth): a broken pine stump it crouches on, with fallen pine cones and needles, a fern, and a
dropped, dented lantern.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jersey Devil", "diam": 50.0, "size": "L", "height": 30.0, "color": (78, 66, 58)}
TAGS = {"category": "monster", "race": "jersey devil", "creature_type": "fiend", "role": "skulker",
        "weapons": ["claws", "hooves", "bite"], "gear": ["lantern"], "armor": "none",
        "features": ["horse head", "bat wings", "horns", "goat legs", "forked tail", "hooves"],
        "pose": "crouched on a stump, wings spread, shrieking"}
INFO = {}


def build():
    return rustmodel.build("jersey_devil", INFO)  # dnd-models/src/models/jersey_devil.rs


def measure_height(m):
    """Top of the head above the base top (horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jersey_devil.py",
#  "items": [
#   {"id": "detail:jersey_devil", "name": "Jersey Devil", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/jersey_devil.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["forest"],
#     "features": ["bat wings", "forked tail", "goat legs", "hooves", "horns", "horse head"],
#     "gear": ["lantern"],
#     "origin": ["american"],
#     "pose": ["crouched on a stump, wings spread, shrieking"],
#     "race": ["jersey devil"],
#     "role": ["skulker"],
#     "weapons": ["bite", "claws", "hooves"]}}
#  ]}
# ///
