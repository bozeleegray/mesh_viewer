"""Fruit Vendor (#1826), Medium NPC, 25 mm base: she carries the whole stall on her head and holds out half a papaya to the
next customer. A coati sits up there among the fruit and eats a banana. Its ringed tail hangs down her back beside her
braid, and she has not noticed that there are two. Its young one waits on the paving for the papaya.

Wicker basket on a pad of twisted cloth, embroidered blouse, wrapped skirt with a zigzag border. Base: plaza paving, a
reed mat with more fruit and a bowl of cacao beans, a fern in a joint.

Townsfolk NPC of the Plaza Market (`village:jungle_market`); the SRD has no fruit vendor, so the base carries the Commoner
stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Fruit Vendor", "diam": 25.0, "size": "M", "height": 32.6, "color": (214, 128, 70)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "fruit vendor", "armor": "none",
        "weapons": ["knife"], "gear": ["fruit basket", "papaya", "reed mat", "bowl of cacao beans"],
        "features": ["basket on the head", "coati in the basket", "young coati", "braid", "disc earrings",
                     "wrapped skirt", "embroidered blouse", "bare feet", "plaza paving"],
        "pose": "steadying the basket on her head, offering a cut papaya"}


def build():
    return rustmodel.build("fruit_vendor")  # dnd-models/src/models/fruit_vendor.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fruit_vendor.py",
#  "items": [
#   {"id": "detail:fruit_vendor", "name": "Fruit Vendor", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 32.6, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "urban"],
#     "features": ["bare feet", "basket on the head", "braid", "coati in the basket", "disc earrings", "embroidered blouse", "plaza paving", "wrapped skirt", "young coati"],
#     "gear": ["bowl of cacao beans", "fruit basket", "papaya", "reed mat"],
#     "pose": ["steadying the basket on her head, offering a cut papaya"],
#     "race": ["human"],
#     "role": ["fruit vendor"],
#     "weapons": ["knife"]}}
#  ]}
# ///
