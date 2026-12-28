"""Umbrella Maker (#1816), Medium NPC, 25 mm base: he has just painted an eye on his latest paper umbrella, and the umbrella
has woken up. It licks his face like a puppy. He kneels and leans back, one eye squeezed shut and his teeth clenched, pushes
it away with one hand and holds the wet brush clear with the other. The folded umbrella on the mat, painted earlier, looks on.

Topknot, twisted headband, a spare brush behind the ear, kimono with the sleeves tied back by a crossed cord, bare feet. The
crown of the umbrella is its nose; ribs, runner and spreaders show behind. Base: straw mats, a holder for the shaft, paste
pot, paint dish and a spill, split bamboo.

Townsfolk NPC of the Shop with Curtains (`village:jp_shop`); the SRD has no umbrella maker, so the base carries the Commoner
stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Umbrella Maker", "diam": 25.0, "size": "M", "height": 20.0, "color": (176, 92, 78)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "umbrella maker", "armor": "none",
        "weapons": [], "gear": ["paint brush", "paper umbrella", "paste pot", "paint dish", "bamboo ribs"],
        "features": ["topknot", "twisted headband", "tied-back sleeves", "living umbrella", "long tongue", "straw mat"],
        "pose": "kneeling, pushing off an umbrella that licks his face"}


def build():
    return rustmodel.build("umbrella_maker")  # dnd-models/src/models/umbrella_maker.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/umbrella_maker.py",
#  "items": [
#   {"id": "detail:umbrella_maker", "name": "Umbrella Maker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["living umbrella", "long tongue", "straw mat", "tied-back sleeves", "topknot", "twisted headband"],
#     "gear": ["bamboo ribs", "paint brush", "paint dish", "paper umbrella", "paste pot"],
#     "pose": ["kneeling, pushing off an umbrella that licks his face"],
#     "race": ["human"],
#     "role": ["umbrella maker"]}}
#  ]}
# ///
