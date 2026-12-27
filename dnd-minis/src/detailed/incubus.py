"""Incubus, Medium, 25 mm base: a fiendish tempter in the guise of a handsome noble, strolling across a
ballroom floor in a high-collared frock coat, one clawed hand extending a goblet in invitation and the
other resting on a slender cane, swept-back horns in his slicked hair, leathery bat wings half-open
behind him and a barbed tail coiled round the cane.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), slim and
elegant. Clothes: a frock coat with a standing collar. Lapels fold back from the collar to the waist as
smooth sheets (`membrane.membrane_ops`) along a rolled front edge. The front is cut away to show the
waistcoat's buttons and points, there is a pocket flap on each hip, and long swallowtail coat tails
(membranes) billow behind and end in a hem. Cuffs, fitted breeches and tall boots (`human.boot_ops`).
Head: handsome but sinister, with sharp high cheekbones over lean hollows, arched brows, a smirk lifted at
one corner, a pointed goatee, slicked-back hair, and clearly visible swept-back horns ringed at the base.
Hands: long-nailed claws (`ghoul._hand`). One holds a goblet (spreading foot, knopped stem, rounded
hollow bowl with a lip). The other rests on a cane with a knob, a collar, a finial and a ferrule. Wings:
the Bone Devil's bony wing (`bone_devil._wing`, intact, with finger bones and a thumb claw), kept
and half-folded. Tail: sweeping out from under the coat tails and coiling one and a half times round
the cane, ending in an arrowhead barb. For FDM, the collar stays closed and the finest face details are
dropped.

Base: a flat ballroom floor (`bases.bevel_base`) with an inlaid chequer of tiles set in fine joints,
alternate tiles standing a hair proud, a border band, and a dropped rose.

Engraved HP 66 (SRD 5.1 Incubus).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Incubus", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 60, 70)}
TAGS = {"category": "monster", "race": "incubus", "creature_type": "fiend", "role": "tempter",
        "weapons": ["claws", "charm"], "gear": ["goblet", "cane", "frock coat"], "armor": "none",
        "features": ["bat wings", "small horns", "tail", "noble dress"], "pose": "strolling, goblet offered"}
INFO = {}


def build():
    return rustmodel.build("incubus", INFO)  # dnd-models/src/models/incubus.rs


def measure_height(m):
    """Crown of the head above the base top (horns and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/incubus.py",
#  "items": [
#   {"id": "detail:incubus", "name": "Incubus", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/incubus.jpg", "hp": 66, "armor_class": 15, "challenge": 4.0, "stat_block": "Incubus (SRD 5.2)", "engraved": "HP 66",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["psychic"],
#     "environment": ["any"],
#     "features": ["bat wings", "noble dress", "small horns", "tail"],
#     "gear": ["cane", "frock coat", "goblet"],
#     "origin": ["germanic"],
#     "pose": ["strolling, goblet offered"],
#     "race": ["incubus"],
#     "resistance": ["cold", "fire", "poison", "psychic"],
#     "role": ["tempter"],
#     "weapons": ["charm", "claws"]}}
#  ]}
# ///
