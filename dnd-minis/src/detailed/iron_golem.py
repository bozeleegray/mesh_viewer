"""Iron Golem, Large, 50 mm base: a towering armoured giant of riveted iron plate advancing through a
smoking forge-hall, a long greatsword held point-down across its front in the right fist, the left fist
clenched, poison vapour billowing from the grille in its chest and pouring to the floor.

Body: plate armour laid along the human kit's joints (`human.solve_pose`, scaled to Large): a curved
breastplate with a medial ridge, a plackart with a pointed top edge, a gorget, pauldrons of overlapping lames,
tapered rerebraces and vambraces with flared cuffs, couters and poleyns with side wings, ridged greaves, lamed
sabatons, fauld lames, a culet and tassets, rivet rows along the plate edges (`_row`, `_ridge`). Head: a horned
great helm with a visor slit and a glowing bar in it, breaths and a low comb. Greatsword: a long fullered blade,
a broad crossguard with flared quillons, a wrapped grip and a pommel. Poison: cauliflower billows rolling out of
the grille, pouring down and pooling on the floor, with wisps.

Base (flagstone): a forge hearth heaped with coals, a big anvil on a stump, a quench barrel with tongs, slag.

Engraved HP 210 (SRD 5.1 Iron Golem).

Conventions: millimetres, Z up, the golem faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Iron Golem", "diam": 50.0, "size": "L", "height": 50.0, "color": (96, 98, 104)}
TAGS = {"category": "monster", "race": "iron golem", "creature_type": "construct", "role": "brute",
        "weapons": ["greatsword", "slam", "poison breath"], "gear": ["greatsword", "anvil", "forge", "quench barrel"], "armor": "plate",
        "features": ["iron plates", "rivets", "vent grille", "horned great helm", "glowing visor", "poison vapour"],
        "pose": "advancing, greatsword point down"}
INFO = {}


def build():
    return rustmodel.build("iron_golem", INFO)  # dnd-models/src/models/iron_golem.rs


def measure_height(m):
    """Top of the helm above the base top (crest included)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/iron_golem.py",
#  "items": [
#   {"id": "detail:iron_golem", "name": "Iron Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 210, "armor_class": 20, "challenge": 16.0, "stat_block": "Iron Golem (SRD 5.1)", "engraved": "HP 210",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning", "poison", "slashing"],
#     "environment": ["any"],
#     "features": ["glowing visor", "horned great helm", "iron plates", "poison vapour", "rivets", "vent grille"],
#     "gear": ["anvil", "forge", "greatsword", "quench barrel"],
#     "immunity": ["bludgeoning", "fire", "piercing", "poison", "psychic", "slashing"],
#     "pose": ["advancing, greatsword point down"],
#     "race": ["iron golem"],
#     "role": ["brute"],
#     "weapons": ["greatsword", "poison breath", "slam"]}}
#  ]}
# ///
