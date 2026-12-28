"""Flaming Skeleton, Medium, 25 mm base: a burning dead man striding out of its crypt, a flame scepter swung up in
the right fist, a ball of fire swelling in the open left hand and about to be thrown, jaw wide.

Bones: skull, spine, ribs, pelvis and limbs from the undead kit and the Skeleton Warrior, scored with heat cracks.
Fire (`_fire`, `_blaze`): solid tongues with an even taper and an S-curve, rooted inside the bones. A furnace burns in
the rib cage and licks out between the ribs, flames stream back off the skull and the shoulders, and a lick rises
from each heel. All tongues lean the same way (`WIND`), away from the stride.

Scepter: a ribbed iron haft with a knobbed foot and a cage of four hooked prongs holding a flame. A charred kilt hangs
from a rope belt. Base (flagstone): a cracked, scorched floor, burning footprints, a charred skull and bones.

No SRD stat block, so the base is engraved with the name only. Size, the Flame Scepter and the Hurl Flame attack are from
https://www.aidedd.org/monster/flaming-skeleton. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Flaming Skeleton", "diam": 25.0, "size": "M", "height": 31.0, "color": (206, 148, 96)}
TAGS = {"category": "monster", "race": "skeleton", "creature_type": "undead", "role": "fire thrower",
        "weapons": ["flame scepter", "hurled flame"], "gear": ["rope belt", "charred kilt"], "armor": "none",
        "features": ["burning bones", "flaming skull", "furnace rib cage", "fireball"], "pose": "striding, scepter raised, about to hurl a fireball"}
INFO = {}


def build():
    return rustmodel.build("flaming_skeleton", INFO)  # dnd-models/src/models/flaming_skeleton.rs


def measure_height(m):
    """Crown of the skull, without the flames, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flaming_skeleton.py",
#  "items": [
#   {"id": "detail:flaming_skeleton", "name": "Flaming Skeleton", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["shadowfell", "tomb", "underdark", "urban"],
#     "features": ["burning bones", "fireball", "flaming skull", "furnace rib cage"],
#     "gear": ["charred kilt", "rope belt"],
#     "pose": ["striding, scepter raised, about to hurl a fireball"],
#     "race": ["skeleton"],
#     "role": ["fire thrower"],
#     "weapons": ["flame scepter", "hurled flame"]}}
#  ]}
# ///
