"""Silk Merchant (#1817), Medium NPC, 25 mm base: she holds the bolt high and lets the silk run down over the edge of
the shop floor like water. The lucky cat beckons to the customers; the real one beside it wants the silk.

- Pose: the left arm up with the bolt on its core, the right hand showing the abacus: the price is worked out already.
- Clothes: open coat with a crest and blossoms over a robe and an under-robe, wide sash with the ledger on a cord;
  tortoiseshell pins in the hair.
- Base: edge of the raised shop floor on two stones, three stacked bolts, the lucky cat on its cushion, a kitten. The floor adds
  1.5 mm to her height.

Townsfolk NPC of the Merchant Townhouse (`village:jp_townhouse`); the SRD has no silk merchant, so the base carries the Commoner
stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Silk Merchant", "diam": 25.0, "size": "M", "height": 21.3, "color": (172, 120, 58)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "silk merchant", "armor": "none",
        "weapons": [],
        "gear": ["silk bolt", "abacus", "ledger", "stacked bolts", "lucky cat figure"],
        "features": ["stout", "layered robes", "tortoiseshell pins", "falling silk", "kitten"],
        "pose": "holding a bolt high, the silk pouring to the floor"}
INFO = {}


def build():
    return rustmodel.build("silk_merchant", INFO)  # dnd-models/src/models/silk_merchant.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/silk_merchant.py",
#  "items": [
#   {"id": "detail:silk_merchant", "name": "Silk Merchant", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 21.3, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["falling silk", "kitten", "layered robes", "stout", "tortoiseshell pins"],
#     "gear": ["abacus", "ledger", "lucky cat figure", "silk bolt", "stacked bolts"],
#     "pose": ["holding a bolt high, the silk pouring to the floor"],
#     "race": ["human"],
#     "role": ["silk merchant"]}}
#  ]}
# ///
