"""Banker (#1692), tiefling, Medium NPC, 25 mm base: the scale says the coin is good. She holds it up to her eye all the same,
because somebody has bitten it before her. Her tail lies round the strongbox.

- Pose: upright, the balance held up in the left hand, the coin between thumb and forefinger of the right one, one eyebrow
  raised.
- Clothes: doublet with a high collar, half cape over the left shoulder, long skirt; a purse at the left hip, a ledger on a
  chain at the right one (the raised arm leaves no room to carry it there). Swept-back horns, hair in a knot with a pen through
  it.
- Base: marble tiles; open iron-bound strongbox full of coins, three ledgers with an abacus on top.

Townsfolk NPC of the Counting House (`village:capital_bank`); the SRD has no banker, so the base carries the Commoner stand-in
(HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Banker", "diam": 25.0, "size": "M", "height": 19.3, "color": (112, 56, 72)}
TAGS = {"category": "npc", "race": "tiefling", "creature_type": "humanoid", "role": "banker", "armor": "none",
        "weapons": [],
        "gear": ["hand balance", "coin", "coin purse", "chained ledger", "strongbox", "ledgers", "abacus"],
        "features": ["swept-back horns", "tail round the strongbox", "raised eyebrow", "high collar", "half cape",
                 "bitten coin"],
        "pose": "holding a coin up to her eye beside the balance, unconvinced"}
INFO = {}


def build():
    return rustmodel.build("banker", INFO)  # dnd-models/src/models/banker.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/banker.py",
#  "items": [
#   {"id": "detail:banker", "name": "Banker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.3, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bitten coin", "half cape", "high collar", "raised eyebrow", "swept-back horns", "tail round the strongbox"],
#     "gear": ["abacus", "chained ledger", "coin", "coin purse", "hand balance", "ledgers", "strongbox"],
#     "pose": ["holding a coin up to her eye beside the balance, unconvinced"],
#     "race": ["tiefling"],
#     "role": ["banker"]}}
#  ]}
# ///
