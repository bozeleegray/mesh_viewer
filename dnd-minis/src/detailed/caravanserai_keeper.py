"""Caravanserai Keeper (#1753), dwarf, Medium NPC, 25 mm base: the bar is down behind her, her arms are folded over the guest book,
and nobody comes in before the fee is agreed. One guest has not paid: a desert fox in the saddlebag at her feet.

- Pose: standing square on the threshold, forearms crossed over the book on her chest, chin up, one eyebrow raised.
- Clothes: long robe with a braided edge, wide sash with fringed ends, headcloth with coins that falls over the back, heavy
  bracelets, two braids.
- Gear: guest book with a ribbon, key ring over the right forearm at the elbow, oil lamp on the lower jamb.
- Base: paving and the worn step of the gate; two jambs with bare brick under the plaster, the bar in its iron brackets; two
  saddlebags with a rolled rug, the fox in the open one; a bowl for the fee on a block of stone, one coin in it.

Townsfolk NPC of the Caravanserai (`village:desert_caravanserai`); the SRD has no caravanserai keeper, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Caravanserai Keeper", "diam": 25.0, "size": "M", "height": 21.1, "color": (150, 70, 58)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "caravanserai keeper", "armor": "none",
        "weapons": [], "gear": ["guest book", "key ring", "oil lamp", "gate bar", "saddlebags", "rolled rug", "fee bowl"],
        "features": ["folded arms", "raised eyebrow", "coin-edged headcloth", "wide sash", "heavy bracelets", "braids", "desert fox"],
        "pose": "standing before the barred gate, arms folded over the guest book"}
INFO = {}


def build():
    return rustmodel.build("caravanserai_keeper", INFO)  # dnd-models/src/models/caravanserai_keeper.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/caravanserai_keeper.py",
#  "items": [
#   {"id": "detail:caravanserai_keeper", "name": "Caravanserai Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 21.1, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["braids", "coin-edged headcloth", "desert fox", "folded arms", "heavy bracelets", "raised eyebrow", "wide sash"],
#     "gear": ["fee bowl", "gate bar", "guest book", "key ring", "oil lamp", "rolled rug", "saddlebags"],
#     "pose": ["standing before the barred gate, arms folded over the guest book"],
#     "race": ["dwarf"],
#     "role": ["caravanserai keeper"]}}
#  ]}
# ///
