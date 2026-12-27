"""Vampire Spawn, Medium, 25 mm base: a feral, half-starved thrall of a vampire crouched like a beast on
the broken lid of its coffin in a crypt, one clawed hand braced on the lid and the other reaching up,
lips peeled back over long fangs, hissing, its fine clothes now rags hanging off an emaciated frame.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), in a low
predatory crouch, ready to spring. It is emaciated: ribs and a sternum laid along the bare chest
(`surface_line`), a hollow belly, vertebrae knobbing through the back and sinews corded along the
forearms. Hands: long claws (`ghoul._hand`), splayed wide and hooked. Face: sunken cheeks, a heavy brow
over deep-set eyes, large bat-like ears (broad forward-facing plates with a ridge, a hollow and a notch),
a wide snarling gape with peeled-back lips and snarl creases, long upper and lower fangs, slicked-back
hair. Clothes: a torn shirt that hangs open down the front with ragged edges and torn tags, a ragged
lower hem with torn tails, ripped sleeves, shoulder seams, tears in the back over the spine and a tall
frilled collar of layered ruffles. Breeches have a waistband (`human.add_strap`), frayed tears on the
thighs and frayed hems below the knee. The feet are bare and clawed.

Base (flagstone): a crypt floor with a stone coffin, its cracked lid slid half off. The lid has a moulded
border and a skull with bat wings in relief (no cross). Burial cloth spills over the open end in merging
folds and pools on the floor. A cobweb is strung across the coffin's foot corner. There are two guttered
candles with melted rims, wax drips and pools, scattered bones (`parts.bone_ops`), a skull
(`parts.skull_ops`) and earth clods. For FDM, the coffin walls are thickened.

Engraved HP 82 (SRD 5.1 Vampire Spawn).

Conventions: millimetres, Z up, the spawn faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Vampire Spawn", "diam": 25.0, "size": "M", "height": 25.0, "color": (170, 160, 170)}
TAGS = {"category": "monster", "race": "vampire spawn", "creature_type": "undead", "role": "predator",
        "weapons": ["claws", "bite"], "gear": ["coffin"], "armor": "none",
        "features": ["fangs", "claws", "pointed ears", "rags", "gaunt"], "pose": "feral crouch on a coffin lid"}
INFO = {}


def build():
    return rustmodel.build("vampire_spawn", INFO)  # dnd-models/src/models/vampire_spawn.rs


def measure_height(m):
    """Crown of the head above the base top (raised claw excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vampire_spawn.py",
#  "items": [
#   {"id": "detail:vampire_spawn", "name": "Vampire Spawn", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/vampire_spawn.jpg", "hp": 82, "armor_class": 15, "challenge": 5.0, "stat_block": "Vampire Spawn (SRD 5.1)", "engraved": "HP 82",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic", "piercing", "slashing"],
#     "environment": ["forest", "hills", "mountain", "ruins", "shadowfell", "tomb", "underdark", "urban"],
#     "features": ["claws", "fangs", "gaunt", "pointed ears", "rags"],
#     "gear": ["coffin"],
#     "origin": ["slavic"],
#     "pose": ["feral crouch on a coffin lid"],
#     "race": ["vampire spawn"],
#     "resistance": ["bludgeoning", "necrotic", "piercing", "slashing"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
