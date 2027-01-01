"""Chain Devil (Kyton), Medium, 25 mm base: a gaunt devil swathed head to foot in barbed chains,
striding forward through a dungeon with two long hooked chains lashing out from its fists, more chains
writhing round it as if alive.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), lean and bare,
gaunt between the wraps: ribs round the flanks, a sternum, collarbones, vertebrae down the back, sinews
along the limbs. Chains: interlocked oval links (`Link`, a stadium-shaped ring of round wire, each turned
at right angles to the last) laid along paths: spiralling round the arms, legs and torso, crossing the
chest and the back, a band over the crown, one round the back of the skull and a strap over the top,
leaving the face open. Two long lashes swing from the fists and strike the floor, each ending in a
crisp barbed hook (an eye, a shank with a spur, a tapering curve to a point, a back-set barb); a chain
coils on the floor from the left ankle. Small curved barbs are set into the bindings. Face: deep sockets
with bright eyes under a heavy, gaunt brow, hollow cheeks, and a wide grimace with the lips drawn back
off upper and lower teeth and taut tendons at its corners.

Base (flagstone): a dungeon floor with a big iron ring on a staple leaded into a floor stone, a length
of loose chain and an open manacle.

Engraved HP 85 (SRD 5.1 Chain Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Chain Devil", "diam": 25.0, "size": "M", "height": 25.0, "color": (110, 96, 96)}
TAGS = {"category": "monster", "race": "chain devil", "creature_type": "fiend", "role": "tormentor",
        "weapons": ["chains", "hooks"], "gear": ["chains", "hooks", "iron ring", "manacle"], "armor": "none",
        "features": ["chain-wrapped", "barbed hooks", "lashing chains", "grimace"], "pose": "striding, chains lashing"}
INFO = {}


def build():
    return rustmodel.build("chain_devil", INFO)  # dnd-models/src/models/chain_devil.rs


def measure_height(m):
    """Crown of the head above the base top (lashes excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chain_devil.py",
#  "items": [
#   {"id": "detail:chain_devil", "name": "Chain Devil", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp": 85, "armor_class": 16, "challenge": 8.0, "stat_block": "Chain Devil (SRD 5.1)", "engraved": "HP 85",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["slashing"],
#     "environment": ["nine-hells"],
#     "features": ["barbed hooks", "chain-wrapped", "grimace", "lashing chains"],
#     "gear": ["chains", "hooks", "iron ring", "manacle"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding, chains lashing"],
#     "race": ["chain devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["tormentor"],
#     "weapons": ["chains", "hooks"]}}
#  ]}
# ///
