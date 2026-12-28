"""Carpet Seller (#1747), Medium NPC, 25 mm base: a bazaar carpet seller flinging a rug open in mid-air.

He leans back into the throw, both fists on the hem of the rug; it bellies out in front of him, and its fringe lands on the
paving at the customer's feet. The other half of him stays in view: waxed moustache, sales grin, embroidered vest.

`Rug` is a cloth of even thickness round a surface P(u, v); its pattern is relief worked out in the (u, v) of the cloth.
Clothes use `Swept` of the Ferryman (#1703): a long shirt, and a vest over it that is open in front.

Townsfolk NPC; the SRD has no carpet seller, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Carpet Seller", "diam": 25.0, "size": "M", "height": 28.5, "color": (164, 96, 78)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "merchant", "armor": "none",
        "weapons": [], "gear": ["patterned rug", "yardstick", "rolled carpets", "tea glass", "teapot", "tray"],
        "features": ["waxed mustache", "turban", "embroidered vest", "sash", "baggy trousers", "curled slippers", "fringe", "bazaar paving"],
        "pose": "leaning back, flinging a patterned rug open in front of him with both hands"}
INFO = {}


def build():
    return rustmodel.build("carpet_seller", INFO)  # dnd-models/src/models/carpet_seller.rs


def measure_height(m):
    """Top of the turban above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/carpet_seller.py",
#  "items": [
#   {"id": "detail:carpet_seller", "name": "Carpet Seller", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.5, "preview": "dnd-minis/previews/detail/carpet_seller.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["baggy trousers", "bazaar paving", "curled slippers", "embroidered vest", "fringe", "sash", "turban", "waxed mustache"],
#     "gear": ["patterned rug", "rolled carpets", "tea glass", "teapot", "tray", "yardstick"],
#     "pose": ["leaning back, flinging a patterned rug open in front of him with both hands"],
#     "race": ["human"],
#     "role": ["merchant"]}}
#  ]}
# ///
