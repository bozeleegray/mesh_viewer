"""Wight, Medium, 25 mm base: a barrow-lord risen from its tomb, striding forward with its longsword raised
overhead to strike, the left hand thrust out, clawed fingers spread to drain the life from its victim.
It wears the corroded war gear it was buried in: a rust-pitted breastplate with riveted pauldrons over
a mail skirt, a tarnished circlet on its brow, and a long burial cloak that hangs from its shoulders
in tatters to the ground behind it.

Body on the clothed human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`,
`head_ops`, `fist_ops`), wasted: narrow sleeves and legs, the face drawn tight over the skull, with
hollow cheeks, deep sockets and a burning point of light in each, a lipless mouth bared on long teeth,
and a few long straggling locks. The free hand is bony, fingers hooked into claws (`ghoul._hand`).
The sword is the arming sword from the parts kit (`parts.sword_ops`) with notches and rust pits
(`undead.notch_and_rust_ops`). The cloak is a membrane panel (`membrane.membrane_ops`) between the two
shoulder-to-hem edges, its hem scalloped and torn into tongues that trail on the floor.

Detail pass (#753): the kit's abdomen, hips and buttocks are pulled in for a wasted corpse, and the mail
skirt is an A-line from a narrow, belted waist; the skirt carries real mail rings (`tailor.mail_texture`,
confined to a cylinder round the skirt so none land on the cloak); the breastplate has a rolled rim round
its lower edge and arm-holes, and a two-lame gorget; the cloak hangs in deep vertical folds (smoothed
lines sampled on its outer face) with rents torn through its lower part. FDM: no teeth or rents, and a
narrower urn mouth.

Base (flagstone): the barrow floor, a cracked burial urn, scattered bones and a toppled grave marker.

Engraved HP 45 (SRD 5.1 Wight).

Conventions: millimetres, Z up, the wight faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Wight", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 124, 116)}
TAGS = {"category": "monster", "race": "wight", "creature_type": "undead", "role": "barrow lord",
        "weapons": ["longsword", "life drain"], "gear": ["circlet", "cloak", "burial urn"], "armor": "mixed",
        "features": ["glowing eyes", "gaunt face", "breastplate", "mail skirt", "tattered cloak", "claws"],
        "pose": "striding, sword raised overhead, hand clawing forward"}
INFO = {}


def build():
    return rustmodel.build("wight", INFO)  # dnd-models/src/models/wight.rs


def measure_height(m):
    """Crown of the head above the base top (circlet peak excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wight.py",
#  "items": [
#   {"id": "detail:wight", "name": "Wight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/wight.jpg", "hp": 45, "armor_class": 14, "challenge": 3.0, "stat_block": "Wight (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic", "piercing", "slashing"],
#     "environment": ["swamp", "underdark", "urban"],
#     "features": ["breastplate", "claws", "gaunt face", "glowing eyes", "mail skirt", "tattered cloak"],
#     "gear": ["burial urn", "circlet", "cloak"],
#     "immunity": ["poison"],
#     "origin": ["norse"],
#     "pose": ["striding, sword raised overhead, hand clawing forward"],
#     "race": ["wight"],
#     "resistance": ["bludgeoning", "necrotic", "piercing", "slashing"],
#     "role": ["barrow lord"],
#     "weapons": ["life drain", "longsword"]}}
#  ]}
# ///
