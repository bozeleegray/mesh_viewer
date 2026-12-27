"""Nalfeshnee, Large, 50 mm base: a hulking, obese demon of the Abyss with the head of a great boar,
lumbering forward on hooves with its clawed hands raised to cast, a pair of absurdly small feathered
wings fluttering on its humped back, a halo of unholy light flickering behind its head.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) scaled to Large: an
enormous sagging belly with two soft fat rolls over creases and bristles over belly and chest, an
ape-like hunch, thick short legs on cloven hooves, long arms with clawed hands (`ghoul._hand`). Head: the
Boar's wedge head (`boar.head_ops`, `boar.ear_ops`, `boar.eye_details`) scaled up, snarling: the snout
wrinkled, the lips curled up off two great tusks that curl out, up and back over the snout (growth
rings at their roots), deeper flared nostrils in the snout disc, a bristly mane from the poll down the
nape to the shoulders. Wings: the Griffon's feathered wings (`griffon.feather_wing_ops`), still
comically small, on fleshy roots at the shoulder blades. Halo: a jagged ring of unholy light,
sawtoothed in and out, with flame-like rays of uneven length (some forked), resting on the hunch by a
short thin root. Hide: coarse and pitted, with a ridge of bristles down the spine.

Base (rocky): a broken gibbet cage (fourteen bars curving to a crown, two crossbands, four bars broken
short) with a chained prisoner's bones slumped in it (skull, spine, ribs, pelvis, legs, an arm hanging
from a shackle); a fragment of the judgment seat (a stepped dais, a seat with armrests, a carved back
broken off on a slant, fallen chunks); a boulder and a bone.

Engraved HP 184 (SRD 5.1 Nalfeshnee).

Conventions: millimetres, Z up, the nalfeshnee faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nalfeshnee", "diam": 50.0, "size": "L", "height": 50.0, "color": (120, 96, 80)}
TAGS = {"category": "monster", "race": "nalfeshnee", "creature_type": "fiend", "role": "spellcaster",
        "weapons": ["tusks", "claws", "spells"], "gear": ["broken cage", "judgment seat", "prisoner bones"], "armor": "none",
        "features": ["boar head", "tusks", "mane", "small wings", "obese", "hooves", "halo of light", "bristles"], "pose": "lumbering, claws raised"}
INFO = {}


def build():
    return rustmodel.build("nalfeshnee", INFO)  # dnd-models/src/models/nalfeshnee.rs


def measure_height(m):
    """Top of the head above the base top (halo, ears and raised hands excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nalfeshnee.py",
#  "items": [
#   {"id": "detail:nalfeshnee", "name": "Nalfeshnee", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 184, "armor_class": 18, "challenge": 13.0, "stat_block": "Nalfeshnee (SRD 5.1)", "engraved": "HP 184",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss"],
#     "features": ["boar head", "bristles", "halo of light", "hooves", "mane", "obese", "small wings", "tusks"],
#     "gear": ["broken cage", "judgment seat", "prisoner bones"],
#     "immunity": ["poison"],
#     "pose": ["lumbering, claws raised"],
#     "race": ["nalfeshnee"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "spells", "tusks"]}}
#  ]}
# ///
