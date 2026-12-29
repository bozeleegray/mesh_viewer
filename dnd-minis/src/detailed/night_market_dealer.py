"""Night Market Dealer (#1836), kobold, Small NPC, 25 mm base: he holds his coat wide open, and everything in it was somebody
else's this morning. One of the purses in the lining has teeth, which he has not noticed yet.

- Pose: both hands spread the edges of the coat; the head is tilted at the customer.
- Clothes: long patched coat with a raised collar, a scarf, three pairs of spectacles (snout, brow, top of the head), one coin
  on a cord at the belt.
- In the lining: pocket watch, dagger, goblet, pearls, lockpicks, a ring of keys, a bottle, the purse with teeth.
- Base: flagstones, a fringed carpet, a scale whose empty pan is the heavier one, a jar of glowing fungus, a single boot, two
  dice, a small idol.

NPC of the Cavern Bazaar (`village:ud_bazaar`); the SRD has no such dealer, so the base carries the Commoner stand-in (HP 4).
Built on the kobold kit (`dnd-models/src/kits/kobold.rs`).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Night Market Dealer", "diam": 25.0, "size": "S", "height": 18.1, "color": (112, 74, 98)}
TAGS = {"category": "npc", "race": "kobold", "creature_type": "humanoid", "role": "merchant", "armor": "none",
        "weapons": ["dagger"], "gear": ["long coat", "scarf", "spectacles", "pocket watch", "goblet", "pearls", "lockpicks", "keys",
                                        "bottle", "scale", "carpet", "fungus jar", "dice", "idol"],
        "features": ["coat held open", "wares in the lining", "purse with teeth", "tail", "flagstones"],
        "pose": "holding the coat wide open to show the wares"}
INFO = {}


def build():
    return rustmodel.build("night_market_dealer", INFO)  # dnd-models/src/models/night_market_dealer.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/night_market_dealer.py",
#  "items": [
#   {"id": "detail:night_market_dealer", "name": "Night Market Dealer", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 18.1, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["underdark", "urban"],
#     "features": ["coat held open", "flagstones", "purse with teeth", "tail", "wares in the lining"],
#     "gear": ["bottle", "carpet", "dice", "fungus jar", "goblet", "idol", "keys", "lockpicks", "long coat", "pearls", "pocket watch", "scale", "scarf", "spectacles"],
#     "pose": ["holding the coat wide open to show the wares"],
#     "race": ["kobold"],
#     "role": ["merchant"],
#     "weapons": ["dagger"]}}
#  ]}
# ///
