"""Brown Bear (new monster), Large, 50 mm base: a big brown bear on all fours on a forest floor,
shoulders humped, head low and thrust forward, jaws open in a roar, one forepaw lifted and
swiping.

Body: one seamless form swept along a Catmull-Rom spline with a changing section (as the Giant
Badger and Giant Weasel): a thick neck, the big shoulder hump, a deep barrel body slung low and a
broad rump with a stub tail. Head (realism pass): a domed forehead over a dished face, a long,
squared muzzle, small eyes under a heavy brow, small round ears set wide, a broad nose pad with
nostrils; the jaws open in a roar with a real lower jaw, lips curled back off the canines and a
row of teeth along each jaw, and a tongue. Coat (realism pass): directional lock fur
(`bugbear.LockFur` through `canine.fur_pass`, as the Dire Wolf) that follows the body: long and
shaggy over the hump, the neck ruff and the backs of the legs, short and close on the face and
paws.

Legs (realism pass): short and heavy under a low body. Thick forearms with a rounded elbow; hind
legs with the knee forward, the heel low and a long, flat plantigrade foot. The right forepaw is
raised and swiping, its palm turned to show the pads, with five long, spread claws; the other paws
are flat with long curved claws.

Base (rocky forest floor, realism pass): a rotten log torn open with splinters and grubs spilling
from it, a salmon lying by the edge of a stream of water-smoothed stones, and ferns.

Engraved HP 34 (SRD 5.1 Brown Bear).

Conventions: millimetres, Z up, the bear faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Brown Bear", "diam": 50.0, "size": "L", "height": 20.0, "color": (128, 100, 80)}
TAGS = {"category": "monster", "race": "brown bear", "creature_type": "beast", "role": "brute",
        "weapons": ["bite", "claws"], "gear": ["log", "fish"], "armor": "none",
        "features": ["shoulder hump", "shaggy fur", "claws", "roar"], "pose": "on all fours, swiping"}
INFO = {}


def build():
    return rustmodel.build("brown_bear", INFO)  # dnd-models/src/models/brown_bear.rs


def measure_height(m):
    """Top of the shoulder hump above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/brown_bear.py",
#  "items": [
#   {"id": "detail:brown_bear", "name": "Brown Bear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.0, "hp": 34, "armor_class": 11, "challenge": 1.0, "stat_block": "Brown Bear (SRD 5.1)", "engraved": "HP 34",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "feywild", "forest", "hills", "mountain"],
#     "features": ["claws", "roar", "shaggy fur", "shoulder hump"],
#     "gear": ["fish", "log"],
#     "pose": ["on all fours, swiping"],
#     "race": ["brown bear"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
