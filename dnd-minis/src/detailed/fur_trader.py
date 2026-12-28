"""Fur Trader (#1785), dwarf, Medium NPC, 25 mm base: a pelt over one arm, two fingers up for the price, a gold tooth in the
smile. The top fur on his bale is not for sale: it is a fox, asleep.

- Pose: standing square, the left forearm carries a pelt with the hair outward, the hand spread under it; the right hand holds
  up two fingers. One eyebrow is raised.
- Clothes: coat to the ankles edged with fur, belt with a square buckle, huge fur hat with a turned-up front and ear flaps.
  Beard in locks with a braid in the middle.
- Gear: abacus on the belt, pelts, a balance with a lump of gold in one pan.
- Base: packed snow; a roped bale of furs with a price tally and the fox; a small keg under the balance; a spring trap, set, on
  its chain.

Townsfolk NPC of the Trading Post (`village:arctic_trading_post`); the SRD has no fur trader, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Fur Trader", "diam": 25.0, "size": "M", "height": 22.8, "color": (142, 98, 62)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "fur trader", "armor": "none",
        "weapons": [], "gear": ["pelt", "abacus", "balance", "bale of furs", "keg", "spring trap", "fur hat", "long coat"],
        "features": ["gold tooth", "braided beard", "sleeping fox", "ear flaps", "fur trim", "raised eyebrow"],
        "pose": "standing with a pelt over one arm and two fingers raised for the price"}
INFO = {}


def build():
    return rustmodel.build("fur_trader", INFO)  # dnd-models/src/models/fur_trader.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fur_trader.py",
#  "items": [
#   {"id": "detail:fur_trader", "name": "Fur Trader", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.8, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["arctic"],
#     "features": ["braided beard", "ear flaps", "fur trim", "gold tooth", "raised eyebrow", "sleeping fox"],
#     "gear": ["abacus", "balance", "bale of furs", "fur hat", "keg", "long coat", "pelt", "spring trap"],
#     "pose": ["standing with a pelt over one arm and two fingers raised for the price"],
#     "race": ["dwarf"],
#     "role": ["fur trader"]}}
#  ]}
# ///
