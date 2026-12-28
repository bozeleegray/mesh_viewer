"""Fire Giant, Huge, on the 50 mm Large base (#1126): a smith-warlord striding off his forge floor, burning
greatsword raised in the right fist, a throwing hammer swinging low from the left.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) with a dwarf's proportions at giant
size: short legs, a barrel chest, long arms, a big head. The Frost Giant is its counterpart in fur and hide; this
one is all plate.
- Head: heavy brow, broad nose, cheek guards, an iron crown of points with fire rising inside it, a moustache and
  a beard of tapering flames, and burning hair streaming down the back.
- Armour: keeled breastplate over three overlapping waist hoops (relief in body coordinates), three-lame pauldrons
  with rolled, riveted rims, laminated tassets over a leather skirt, winged knee cops, keeled greaves,
  lamed sabatons, flared gauntlets.
- Greatsword: broad fullered blade with a clipped guard, tongues of fire along both edges. Hammer: square,
  bevelled, banded head on a bound haft.

Base: a floor of basalt columns split by a channel of lava with ropy skin, taller columns behind, the giant's
anvil with a blade left on it, and a knight's helm for scale.

FDM: thicker blade, flame tips and rims; the finest grooves left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Fire Giant", "diam": 50.0, "size": "L", "height": 44.0, "color": (150, 84, 62)}
TAGS = {"category": "monster", "race": "fire giant", "creature_type": "giant", "role": "smith-warlord",
        "weapons": ["greatsword", "throwing hammer"], "gear": ["iron crown", "belt", "gauntlets", "anvil"],
        "armor": "plate",
        "features": ["beard of flames", "burning hair", "burning sword", "layered pauldrons", "tassets",
                     "basalt columns", "lava", "anvil", "knight's helm"],
        "pose": "striding, burning greatsword raised at his right side, throwing hammer low in the left hand"}
INFO = {}


def build():
    return rustmodel.build("fire_giant", INFO)  # dnd-models/src/models/fire_giant.rs


def measure_height(m):
    """Top of the crown's points above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fire_giant.py",
#  "items": [
#   {"id": "detail:fire_giant", "name": "Fire Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/fire_giant.jpg", "hp": 162, "armor_class": 18, "challenge": 9.0, "stat_block": "Fire Giant (SRD 5.1)", "engraved": "HP 162",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning", "slashing"],
#     "environment": ["desert", "mountain", "plane-of-fire", "underdark", "urban"],
#     "features": ["anvil", "basalt columns", "beard of flames", "burning hair", "burning sword", "knight's helm", "lava", "layered pauldrons", "tassets"],
#     "gear": ["anvil", "belt", "gauntlets", "iron crown"],
#     "immunity": ["fire"],
#     "pose": ["striding, burning greatsword raised at his right side, throwing hammer low in the left hand"],
#     "race": ["fire giant"],
#     "role": ["smith-warlord"],
#     "weapons": ["greatsword", "throwing hammer"]}}
#  ]}
# ///
