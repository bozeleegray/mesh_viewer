"""Mud Mephit, Small, 25 mm base: a fat, dripping imp of mud squats on the great helm of a knight who has sunk to the
chest in a bog. It smears the eye slit shut with one hand and holds the next handful up in the other.

Mephit: rump and paunch spread over the helm, slack breast, short thick limbs with three swollen fingers and toes, a
toad's grin with five blunt teeth, the tongue out, bulging eyes half shut, limp ears, stubby horns, a tail down the
knight's back into the mud. The skin is mud running down in overlapping layers with ragged lower lips; gobs hang from
the elbows, knees, ears and wing fingers. Bat wings, the right one lifted with the arm, the left one hanging.
Knight: great helm with a keel, riveted bands, eye slit and breaths, mail collar, breastplate, layered pauldrons under
the mephit's feet. The right gauntlet has the mephit by the shin; the left lies on the mud with the sword.

Base (mud, on earth): slow folds in rings round the knight, bubbles whole and burst, the knight's shield stuck on a
slant, a bank with stones, reed mace and a toad that looks up.

Engraved HP 27 (SRD 5.1 Mud Mephit).

Conventions: millimetres, Z up, the mephit faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mud Mephit", "diam": 25.0, "size": "S", "height": 19.9, "color": (112, 88, 62)}
TAGS = {"category": "monster", "race": "mephit", "creature_type": "elemental", "role": "trickster",
        "weapons": ["fists", "mud breath"], "gear": ["mud ball"], "armor": "none",
        "features": ["wings", "horns", "dripping mud", "tongue out", "paunch", "sunken knight victim", "great helm",
                     "shield", "sword", "reeds", "toad", "mud pool"],
        "pose": "squatting on a sinking knight's helm, a handful of mud raised"}
INFO = {}


def build():
    return rustmodel.build("mud_mephit", INFO)  # dnd-models/src/models/mud_mephit.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mud_mephit.py",
#  "items": [
#   {"id": "detail:mud_mephit", "name": "Mud Mephit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.9, "preview": "dnd-minis/previews/detail/mud_mephit.jpg", "hp": 27, "armor_class": 11, "challenge": 0.25, "stat_block": "Mud Mephit (Monster Manual 2014)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["dripping mud", "great helm", "horns", "mud pool", "paunch", "reeds", "shield", "sunken knight victim", "sword", "toad", "tongue out", "wings"],
#     "gear": ["mud ball"],
#     "immunity": ["poison"],
#     "pose": ["squatting on a sinking knight's helm, a handful of mud raised"],
#     "race": ["mephit"],
#     "role": ["trickster"],
#     "weapons": ["fists", "mud breath"]}}
#  ]}
# ///
