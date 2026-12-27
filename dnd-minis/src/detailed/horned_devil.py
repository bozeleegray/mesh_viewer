"""Horned Devil (Malebranche), Large, 50 mm base: a hulking, thick-hided devil lunging forward to drive a
great barbed fork into its foe, both fists on the haft, huge ram-swept horns jutting from its brow, bat
wings flared wide behind and a heavy barbed tail lashing for balance, on a cracked hellstone floor.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), heavy and brutish: a deep
chest with pectorals and ridged abdominals, biceps and calves, hunched shoulders, a thick, pebbled and
leathery hide (two noise layers over body, head and tail, not the wings or the fork), bony plates down
the spine and on the shoulders and forearms, clawed three-toed feet. Head, enlarged 1.15x: a broad,
brutish devil skull with a wide, heavy jaw, wide cheekbones, a flat nose with flared nostrils, great
tusks curving up from the lower jaw, a jutting brow with burning eyes, huge horns sweeping forward and
out, and a frill of smaller horns at the back of the skull. Fork: a long haft gripped in both fists
(`human.fist_ops`), a thick crossbar, two heavy tines with big swept-back barbs, a short central spike,
and a binding wrap where the head meets the haft. Wings: the bony wing from the Bone Devil
(`bone_devil._wing`) with varied scalloped edges, knuckled finger joints, claws at the finger tips and
a hooked thumb claw, half-spread. Tail: thick, tapering and ringed with barbs, ending in a flat spade
that points along the tail, with barbs at its shoulders.

Base (rocky): fissured hellstone: three jagged cracks running out from under the feet between broken,
upturned lips, and crusted mounds of jagged brimstone crystals (`glabrezu._shard`).

Engraved HP 178 (SRD 5.1 Horned Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Horned Devil", "diam": 50.0, "size": "L", "height": 50.0, "color": (120, 40, 36)}
TAGS = {"category": "monster", "race": "horned devil", "creature_type": "fiend", "role": "brute",
        "weapons": ["fork", "tail", "claws"], "gear": ["fork"], "armor": "none",
        "features": ["great horns", "bat wings", "barbed tail", "tusks", "bony plates", "leathery hide"], "pose": "lunging fork thrust"}
INFO = {}


def build():
    return rustmodel.build("horned_devil", INFO)  # dnd-models/src/models/horned_devil.rs


def measure_height(m):
    """Crown of the head above the base top (horns, wings and fork excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/horned_devil.py",
#  "items": [
#   {"id": "detail:horned_devil", "name": "Horned Devil", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/horned_devil.jpg", "hp": 178, "armor_class": 18, "challenge": 11.0, "stat_block": "Horned Devil (SRD 5.1)", "engraved": "HP 178",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["fire", "piercing"],
#     "environment": ["nine-hells"],
#     "features": ["barbed tail", "bat wings", "bony plates", "great horns", "leathery hide", "tusks"],
#     "gear": ["fork"],
#     "immunity": ["fire", "poison"],
#     "pose": ["lunging fork thrust"],
#     "race": ["horned devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["claws", "fork", "tail"]}}
#  ]}
# ///
