"""Wereboar (hybrid form), Medium, 25 mm base: a burly, hunched man-beast with the head of a great tusked
boar, charging forward out of a mud wallow with a heavy maul swung up over its right shoulder and its
left fist driving forward, a bristling mane down its spine, its torn clothes hanging off it.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), heavy and hunched: a barrel
chest, pectorals, deltoids, biceps and heavy thighs, a sagging pig's gut, a massive neck hump running up into
the head, cloven hoof-feet. Head: the Boar's head (`boar.head_ops`, at 1.08x, with its ears and eyes and its
tusks thickened), lowered for the charge. Coat: the Boar's coarse bristle fur kit (`bugbear.StrandFur` down
the back and flanks, `LockFur` on the face, chest, arms, thighs and close on the shins, through
`canine.fur_pass`). Mane: a dense crest of bristle bundles in three rows from the nape down the spine,
raked back along it. Clothes: a ragged kilt of tatters of uneven length with frayed points, and a rope
belt. Maul: a long haft with a spiral leather grip wrap and an iron butt cap, and a wooden head bound in
three riveted iron bands with iron-shod striking faces, gripped in the right fist (`human.fist_ops`).

Base (earth): a deep mud wallow (a churned rim heaped round a hollow with a flat muddy puddle in it),
splashes thrown up round each hoof, mud clods, hoof prints and a root.

Engraved HP 78 (SRD 5.1 Wereboar).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Wereboar", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 96, 80)}
TAGS = {"category": "monster", "race": "wereboar", "creature_type": "humanoid", "role": "brute",
        "weapons": ["maul", "tusks"], "gear": ["maul", "rope belt"], "armor": "none",
        "features": ["boar head", "tusks", "bristle mane", "hooves", "lycanthrope"], "pose": "charging, maul over shoulder"}
INFO = {}


def build():
    return rustmodel.build("wereboar", INFO)  # dnd-models/src/models/wereboar.rs


def measure_height(m):
    """Top of the head above the base top (maul and ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wereboar.py",
#  "items": [
#   {"id": "detail:wereboar", "name": "Wereboar", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/wereboar.jpg", "hp": 78, "armor_class": 11, "challenge": 4.0, "stat_block": "Wereboar (SRD 5.1)", "engraved": "HP 78",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "slashing"],
#     "environment": ["feywild", "forest", "grassland", "hills", "jungle", "shadowfell", "urban"],
#     "features": ["boar head", "bristle mane", "hooves", "lycanthrope", "tusks"],
#     "gear": ["maul", "rope belt"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["charging, maul over shoulder"],
#     "race": ["wereboar"],
#     "role": ["brute"],
#     "weapons": ["maul", "tusks"]}}
#  ]}
# ///
