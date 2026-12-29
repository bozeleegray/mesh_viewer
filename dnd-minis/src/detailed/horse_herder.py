"""Horse Herder (#1708), human, Medium NPC, 25 mm base: she calms a foal that has bitten through its rope. The palm on its
nose does it; the lasso pole has caught only one thing today, and that is her own hat.

- Pose: lasso pole upright in the right hand, the left palm on the bridge of the foal's nose, her head bent to it.
- Clothes: long side-fastened coat with trim and sash, boots with turned-up toes, a tall pointed felt hat whose point the
  noose pulls aside; one thick plait down the back.
- Gear: bridle with its bit over the right shoulder, leather milk flask at the right hip.
- Base: trampled grass with hoof prints; the foal stands against her side, forelegs braced apart, the chewed end of the
  rope at its halter; the rest of the rope hangs from the snubbing post.

Townsfolk NPC of the Horse Corral (`village:steppe_corral`); the SRD has no horse herder, so the base carries the Commoner
stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Horse Herder", "diam": 25.0, "size": "M", "height": 23.6, "color": (134, 92, 58)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "horse herder", "armor": "none",
        "weapons": [], "gear": ["lasso pole", "bridle", "milk flask", "side-fastened coat", "tall boots"],
        "features": ["foal", "pointed felt hat", "hat caught in the noose", "plait", "bitten rope", "snubbing post"],
        "pose": "standing with a lasso pole, one palm on the nose of a foal"}
INFO = {}


def build():
    return rustmodel.build("horse_herder", INFO)  # dnd-models/src/models/horse_herder.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/horse_herder.py",
#  "items": [
#   {"id": "detail:horse_herder", "name": "Horse Herder", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.6, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["bitten rope", "foal", "hat caught in the noose", "plait", "pointed felt hat", "snubbing post"],
#     "gear": ["bridle", "lasso pole", "milk flask", "side-fastened coat", "tall boots"],
#     "pose": ["standing with a lasso pole, one palm on the nose of a foal"],
#     "race": ["human"],
#     "role": ["horse herder"]}}
#  ]}
# ///
