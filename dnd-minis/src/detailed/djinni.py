"""Djinni, Large, 50 mm base: a noble genie of the elemental plane of air, a muscular giant whose body
below the waist becomes a whirling column of wind spiralling down to a sandy floor, the right hand
raising a great scimitar overhead, the left arm flung out with the palm open to summon a whirlwind.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`) scaled to Large (1.85), bare-
chested and broad, with pectorals, abdominal blocks, serratus, deltoids, biceps, triceps and forearm flexors.
Below the waist: a knotted sash with fluttering ends, the hips dissolving into cloud, then a billowing,
noise-displaced funnel with cloud puffs and loose flat wind streamers, fanning at its foot into a dust cloud
in spiral arms. Head: an expressive brow (one raised), forehead creases, a combed beard (`bodyfur.LockFur`), a
moustache with curled tips, a turban of crossing wraps with fold creases, a jewel in a setting, a plume and a
trailing tail. Arms: arm bands, wrist cuffs. Scimitar: the Bandit Captain's, scaled up, the flat to the front.
A small whirlwind spins up off the open palm.

Base (earth): deep rippled dunes and a toppled oil lamp with a wisp of smoke from its spout.

Engraved HP 161 (SRD 5.1 Djinni).

Conventions: millimetres, Z up, the djinni faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Djinni", "diam": 50.0, "size": "L", "height": 50.0, "color": (110, 150, 190)}
TAGS = {"category": "monster", "race": "djinni", "creature_type": "elemental", "role": "noble",
        "weapons": ["scimitar", "whirlwind"], "gear": ["scimitar", "turban", "sash", "arm bands", "lamp"],
        "armor": "none", "features": ["vortex tail", "beard", "turban", "jewel"], "pose": "scimitar raised, summoning a whirlwind"}
INFO = {}


def build():
    return rustmodel.build("djinni", INFO)  # dnd-models/src/models/djinni.rs


def measure_height(m):
    """Top of the turban above the base top (plume and scimitar excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/djinni.py",
#  "items": [
#   {"id": "detail:djinni", "name": "Djinni", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/djinni.jpg", "hp": 161, "armor_class": 17, "challenge": 11.0, "stat_block": "Djinni (SRD 5.1)", "engraved": "HP 161",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["lightning", "slashing", "thunder"],
#     "environment": ["coast", "desert", "plane-of-air"],
#     "features": ["beard", "jewel", "turban", "vortex tail"],
#     "gear": ["arm bands", "lamp", "sash", "scimitar", "turban"],
#     "immunity": ["lightning", "thunder"],
#     "pose": ["scimitar raised, summoning a whirlwind"],
#     "race": ["djinni"],
#     "role": ["noble"],
#     "weapons": ["scimitar", "whirlwind"]}}
#  ]}
# ///
