"""Flower Seller (#1730), Medium human on a 25 mm base, a new NPC: she steps forward and holds out a single rose.

The gap the rose left is still open in the tray that hangs from her neck, packed with roses, tulips and daisies. Straw
bonnet with a ribbon and daisies, plait over the left shoulder, fringed and darned shawl, apron, purse on the belt. Behind
her a duck sits on the curb of the fountain with a tulip in its bill, stolen from the bucket. Base: paving in rings round
the fountain, fallen petals, the curb and a strip of water. She belongs to the Fountain Plaza of the Royal Capital.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no flower seller.

Conventions: millimeters, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Flower Seller", "diam": 25.0, "size": "M", "height": 28.2, "color": (196, 120, 128)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "flower seller", "armor": "none",
        "weapons": ["none"],
        "gear": ["flower tray", "rose", "coin pouch", "bucket of tulips"],
        "features": ["straw bonnet", "plait", "darned shawl", "apron", "duck", "fountain curb"],
        "pose": "stepping forward, holding out a rose"}


def build():
    return rustmodel.build("flower_seller")  # dnd-models/src/models/flower_seller.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flower_seller.py",
#  "items": [
#   {"id": "detail:flower_seller", "name": "Flower Seller", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.2, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["apron", "darned shawl", "duck", "fountain curb", "plait", "straw bonnet"],
#     "gear": ["bucket of tulips", "coin pouch", "flower tray", "rose"],
#     "pose": ["stepping forward, holding out a rose"],
#     "race": ["human"],
#     "role": ["flower seller"]}}
#  ]}
# ///
