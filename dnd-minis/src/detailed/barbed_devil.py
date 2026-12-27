"""Barbed Devil, Medium, 25 mm base: a wiry fiend bristling with hooked thorns, stalking forward with a
ball of hellfire flaring off its raised right palm and its left claw raking low.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), sinewy, with pectorals,
abdominal blocks, ribs and forearm tendons (resin), three-clawed feet. Barbs: hooked wedge thorns (`thorn`:
a wide flat base tapering in three curving segments to a printable point) down the spine, over the back and
on the limbs. Head: slanted eyes, a hooked nose, a grin of long needle teeth, swept-back horns, pointed ears,
a crest of spines. Tail: thorns alternating side, top and side, and a flat barbed arrowhead. Hellfire: a
roiling ball with tongues of flame (`flameskull.lick`).

Base (rocky): hellstone with glowing fissures, brimstone lumps and a jet of flame from a crack.

Engraved HP 110 (SRD 5.1 Barbed Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Barbed Devil", "diam": 25.0, "size": "M", "height": 25.0, "color": (150, 58, 46)}
TAGS = {"category": "monster", "race": "barbed devil", "creature_type": "fiend", "role": "skirmisher",
        "weapons": ["claws", "tail", "hellfire"], "gear": [], "armor": "none",
        "features": ["barbs", "spines", "horns", "barbed tail", "needle teeth", "hellfire"], "pose": "crouched stalk, claw raised"}
INFO = {}


def build():
    return rustmodel.build("barbed_devil", INFO)  # dnd-models/src/models/barbed_devil.rs


def measure_height(m):
    """Crown of the head above the base top (horns and raised claw excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barbed_devil.py",
#  "items": [
#   {"id": "detail:barbed_devil", "name": "Barbed Devil", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/barbed_devil.jpg", "hp": 110, "armor_class": 15, "challenge": 5.0, "stat_block": "Barbed Devil (SRD 5.1)", "engraved": "HP 110",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["fire", "piercing"],
#     "environment": ["nine-hells"],
#     "features": ["barbed tail", "barbs", "hellfire", "horns", "needle teeth", "spines"],
#     "immunity": ["fire", "poison"],
#     "pose": ["crouched stalk, claw raised"],
#     "race": ["barbed devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["skirmisher"],
#     "weapons": ["claws", "hellfire", "tail"]}}
#  ]}
# ///
