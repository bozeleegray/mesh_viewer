"""Pit Fiend, Large, 50 mm base: a towering lord of the Hells, standing regal and terrible on a throne-dais
of black basalt, its vast bat wings mantled high behind it like a cloak, a great flanged mace held across
its body in the right fist, a ball of hellfire roiling in the raised left palm, a crown of horns on its
brow and its scaled tail coiled round its feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), heavy and powerful, in a wide,
regal stance: a deep chest armoured in overlapping scale plates, banded belly scales, plated shoulders,
spurred forearms and shins, and digitigrade legs (raised hocks with heel spurs, long metatarsi down to clawed
three-toed feet). A cellular scale texture (`_scales`) covers the limbs, back and tail. Head: a brutal
devil-lord visage: a heavy jutting brow with knots over the eyes, a wide jaw, great upper fangs and lower
tusks, a spiny beard, a bone circlet carrying a crown of nine horns (tallest at the centre), and two great
curled horns. Wings: the Bone Devil's knuckled wing with its thumb claw (`bone_devil._wing`, intact), scaled
up and swept forward round the body like a cloak. Mace: a long haft with a flanged head and a spike.
Hellfire: a great ball of fire rising off the left palm, with licks (`flameskull.lick`) swirling round and
up off it. Tail: thick, plated, coiling round the feet, ending in a barbed tip.

Base (rocky): a dais of basalt with two steps (bead-moulded edges, carved rune panels on the risers),
fissures with crusted lips and a glowing seam welling in each, a brazier of hellfire on three legs at the
back, and a skull.

Engraved HP 300 (SRD 5.1 Pit Fiend).

Conventions: millimetres, Z up, the fiend faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Pit Fiend", "diam": 50.0, "size": "L", "height": 50.0, "color": (140, 30, 30)}
TAGS = {"category": "monster", "race": "pit fiend", "creature_type": "fiend", "role": "overlord",
        "weapons": ["mace", "claws", "tail", "hellfire"], "gear": ["mace"], "armor": "none",
        "features": ["bat wings", "horn crown", "scales", "fangs", "tail", "hellfire"], "pose": "regal, mace across body, hellfire raised"}
INFO = {}


def build():
    return rustmodel.build("pit_fiend", INFO)  # dnd-models/src/models/pit_fiend.rs


def measure_height(m):
    """Crown of the head above the base top (horns, wings, mace and fire excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pit_fiend.py",
#  "items": [
#   {"id": "detail:pit_fiend", "name": "Pit Fiend", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/pit_fiend.jpg", "hp": 300, "armor_class": 19, "challenge": 20.0, "stat_block": "Pit Fiend (SRD 5.1)", "engraved": "HP 300",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning", "piercing", "slashing"],
#     "environment": ["nine-hells"],
#     "features": ["bat wings", "fangs", "hellfire", "horn crown", "scales", "tail"],
#     "gear": ["mace"],
#     "immunity": ["fire", "poison"],
#     "pose": ["regal, mace across body, hellfire raised"],
#     "race": ["pit fiend"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["overlord"],
#     "weapons": ["claws", "hellfire", "mace", "tail"]}}
#  ]}
# ///
