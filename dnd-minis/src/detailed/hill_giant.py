"""Hill Giant, Huge, on the 50 mm Large base (#1138): a fat, dull-witted glutton lumbering through a farm he has just
flattened, an uprooted tree over his right shoulder and a stolen haunch, already bitten into, in his left fist.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`): short bowed legs, long arms, a round
back and a small head set low between the shoulders, with the fat laid over it.
- Belly, chest, flanks and back in sagging rolls, with creases, a navel, warts, old scars and stretch marks (resin).
- Head: low brow, small eyes, bulb of a nose, jowls and a double chin, an open, slack mouth with a few stub teeth in a
  heavy underjaw, big ears and lank strands of hair.
- Club: a young tree torn out by the roots, bark, lopped branches, a root plate with clods of earth; it lies on a
  folded pelt on his shoulder, and the hands are the Ogre's (`ogre.grip_ops`).
- Dress: a kilt of hide lappets with crude stitches, a rope belt under the belly with a looted cooking pot.

Base (trampled earth): a fence he walked through, one rail under his front foot, pumpkins (one squashed), a cask on its
side, gnawed ribs and a dropped pitchfork, all at human size for scale.

FDM: thicker hems, strands, staves and tines; the finest skin marks left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimeters, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Hill Giant", "diam": 50.0, "size": "L", "height": 40.0, "color": (186, 160, 132)}
TAGS = {"category": "monster", "race": "hill giant", "creature_type": "giant", "role": "brute",
        "weapons": ["tree club"], "gear": ["hide kilt", "rope belt", "cooking pot", "stolen haunch"], "armor": "none",
        "features": ["huge belly", "uprooted tree", "lank hair", "broken fence", "pumpkins", "cask", "pitchfork"],
        "pose": "lumbering forward, tree over his right shoulder, haunch of meat in his left fist"}
INFO = {}


def build():
    return rustmodel.build("hill_giant", INFO)  # dnd-models/src/models/hill_giant.rs


def measure_height(m):
    """Top of the head above the base top (the roots of the tree rise higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hill_giant.py",
#  "items": [
#   {"id": "detail:hill_giant", "name": "Hill Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "hp": 105, "armor_class": 13, "challenge": 5.0, "stat_block": "Hill Giant (SRD 5.1)", "engraved": "HP 105",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "forest", "hills", "mountain", "plane-of-earth", "ruins"],
#     "features": ["broken fence", "cask", "huge belly", "lank hair", "pitchfork", "pumpkins", "uprooted tree"],
#     "gear": ["cooking pot", "hide kilt", "rope belt", "stolen haunch"],
#     "pose": ["lumbering forward, tree over his right shoulder, haunch of meat in his left fist"],
#     "race": ["hill giant"],
#     "role": ["brute"],
#     "weapons": ["tree club"]}}
#  ]}
# ///
