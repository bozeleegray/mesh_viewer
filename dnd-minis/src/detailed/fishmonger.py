"""Fishmonger (#1735), Medium NPC, 25 mm base: a broad fishwife bawling the price of the biggest fish of the morning, held
up by the tail over her slab. The cat has already sunk its teeth into the goods, and a crab has the cat's tail.

Headscarf knotted over the forehead, a braid over the shoulder, sleeves rolled above thick arms, oilcloth apron with
scales stuck to it, sea boots; the gutting knife beats time. Base: slab on trestles with crushed ice and three small
fish, a tub whose octopus tugs at her skirt, a crate of oysters behind her.

Townsfolk NPC of the Fish Market (`village:coast_fish_market`); the SRD has no fishmonger, so the base carries the
Commoner stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Fishmonger", "diam": 25.0, "size": "M", "height": 26.0, "color": (104, 142, 150)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "fishmonger", "armor": "none",
        "weapons": ["knife"], "gear": ["large fish", "gutting knife", "rag", "tub", "oyster crate"],
        "features": ["headscarf", "braid", "oilcloth apron", "rolled sleeves", "cat biting the fish",
                     "crab pinching the cat's tail", "octopus in a tub", "fish slab with ice"],
        "pose": "holding a big fish up by the tail and shouting its price, knife raised"}


def build():
    return rustmodel.build("fishmonger")  # dnd-models/src/models/fishmonger.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fishmonger.py",
#  "items": [
#   {"id": "detail:fishmonger", "name": "Fishmonger", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/fishmonger.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban"],
#     "features": ["braid", "cat biting the fish", "crab pinching the cat's tail", "fish slab with ice", "headscarf", "octopus in a tub", "oilcloth apron", "rolled sleeves"],
#     "gear": ["gutting knife", "large fish", "oyster crate", "rag", "tub"],
#     "pose": ["holding a big fish up by the tail and shouting its price, knife raised"],
#     "race": ["human"],
#     "role": ["fishmonger"],
#     "weapons": ["knife"]}}
#  ]}
# ///
