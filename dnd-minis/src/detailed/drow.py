"""Drow, Medium, 25 mm base: a lithe dark-elf warrior creeping out of an Underdark cavern in a low,
predatory crouch, a curved scimitar held back in the right hand and a small hand crossbow levelled in
the left, its long white hair streaming back over a dark hooded cloak that flares behind it.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), slender (narrow
shoulders, long limbs), in a fitted leather jerkin with a belt and soft high boots (`human.boot_ops`).
Head: the naturalistic head (`bandit_kit.head_ops`) with the Elf Wizard's fine features and long leaf
ears (`elf_wizard.face_ops`), long hair falling in locks down the back. Cloak: a hooded cloak with the
hood thrown back, flaring out behind in a fold-ridged sheet. Scimitar: `bandit_captain.scimitar_ops`.
Hand crossbow: a stock, a short recurved bow with a string and a loaded bolt.

Base (rocky): a cave floor with stalagmites, strands of spider web strung between two of them, and a
small spider.

Engraved HP 13 (SRD 5.1 Drow).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Drow", "diam": 25.0, "size": "M", "height": 24.0, "color": (70, 66, 84)}
TAGS = {"category": "monster", "race": "drow", "creature_type": "humanoid", "role": "skirmisher",
        "weapons": ["scimitar", "hand crossbow"], "gear": ["cloak", "belt"], "armor": "leather",
        "features": ["pointed ears", "long white hair", "hooded cloak", "dark elf"], "pose": "creeping crouch, crossbow levelled"}
INFO = {}


def build():
    return rustmodel.build("drow", INFO)  # dnd-models/src/models/drow.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/drow.py",
#  "items": [
#   {"id": "detail:drow", "name": "Drow", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/drow.jpg", "hp": 13, "armor_class": 15, "challenge": 0.25, "stat_block": "Drow (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["underdark"],
#     "features": ["dark elf", "hooded cloak", "long white hair", "pointed ears"],
#     "gear": ["belt", "cloak"],
#     "origin": ["norse", "scottish"],
#     "pose": ["creeping crouch, crossbow levelled"],
#     "race": ["drow"],
#     "role": ["skirmisher"],
#     "weapons": ["hand crossbow", "scimitar"]}}
#  ]}
# ///
